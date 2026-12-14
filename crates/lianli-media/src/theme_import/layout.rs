use super::nrbf;
use anyhow::{ensure, Context, Result};
use image::{ImageFormat, ImageReader};
use lianli_shared::theme3d::{metric_unit, Theme3dBar, Theme3dManifest, Theme3dSlotLayout};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Cursor, ErrorKind};
use std::path::Path;

const UNITS: &[&str] = &[
    "%", "C", "F", "GB", "GHZ", "MHZ", "KB-S", "MB-S", "RPM", "V", "W",
];

pub(super) fn convert(template: &Path, out: &Path, id: &str) -> Result<Theme3dManifest> {
    let (layout, _) = nrbf::read(template)?;
    ensure!(layout.is_object(), "Invalid theme template");
    let fps = match &layout["VideoFrameRate"] {
        Value::Null => 25.0,
        value => value.as_f64().context("Invalid theme frame rate")?,
    };
    let fps = if fps == 0.0 { 25.0 } else { fps };
    ensure!((1.0..=60.0).contains(&fps), "Invalid theme frame rate");
    let mut manifest = Theme3dManifest {
        version: 1,
        id: id.into(),
        name: id.into(),
        fps: fps as f32,
        video: "video.h264".into(),
        video_mp4: "video.mp4".into(),
        preview: "preview.jpg".into(),
        hide_ranges: Vec::new(),
        labels: Vec::new(),
        units: Vec::new(),
        slots: Vec::new(),
    };
    let path = template.with_extension("cache");
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(manifest),
        result => ensure!(result?.is_file(), "Expected a regular theme cache file"),
    }
    let (cache, bitmaps) = nrbf::read(&path)?;
    let heights = write_sprites(out, &cache, &bitmaps, &mut manifest)?;
    manifest.hide_ranges = hide_ranges(&cache["HideFrames"])?;
    let modules = layout["ThemeList"]
        .as_array()
        .context("Missing theme modules")?;
    ensure!(modules.len() <= 64, "Too many theme modules");
    for module in modules {
        if let Some(slot) = module_slot(module, &heights)? {
            ensure!(manifest.slots.len() < 4, "Too many theme slots");
            manifest.slots.push(slot);
        }
    }
    Ok(manifest)
}

fn hide_ranges(frames: &Value) -> Result<Vec<[u32; 2]>> {
    let mut ranges = Vec::new();
    if !frames.is_null() {
        for pair in frames.as_array().context("Invalid hidden frames")? {
            let frame = |v: &Value| -> Result<u32> {
                Ok(v.as_u64().context("Invalid frame number")?.try_into()?)
            };
            let range = [frame(&pair["x"])?, frame(&pair["y"])?];
            ensure!(range[0] <= range[1], "Invalid hidden frame range");
            if !ranges.contains(&range) {
                ensure!(ranges.len() < 4, "Too many hidden frame ranges");
                ranges.push(range);
            }
        }
    }
    ranges.sort_unstable();
    Ok(ranges)
}

fn save_sprite(entry: &Value, bitmaps: &[Vec<u8>], path: &Path) -> Result<i32> {
    let index = entry["$bitmap"].as_u64().context("Missing theme bitmap")?;
    let bytes = bitmaps
        .get(usize::try_from(index)?)
        .context("Invalid bitmap reference")?;
    ensure!(bytes.len() <= 1024 * 1024, "Theme bitmap is too large");
    let mut reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(1024);
    limits.max_image_height = Some(512);
    limits.max_alloc = Some(8 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode()?;
    let height = i32::try_from(image.height())?;
    image
        .rotate90()
        .write_to(&mut File::create_new(path)?, ImageFormat::Png)?;
    Ok(height)
}

fn write_sprites(
    out: &Path,
    cache: &Value,
    bitmaps: &[Vec<u8>],
    manifest: &mut Theme3dManifest,
) -> Result<BTreeMap<String, i32>> {
    let sprites = out.join("sprites");
    fs::create_dir(&sprites)?;
    for dir in ["label", "unit", "digits3", "digits4"] {
        fs::create_dir(sprites.join(dir))?;
    }
    let mut heights = BTreeMap::new();
    let text = cache["D3TextCache"]
        .as_object()
        .context("Missing text sprites")?;
    for (key, entry) in text {
        let (folder, name) = if UNITS.contains(&key.as_str()) {
            let name = if key == "%" { "PERCENT" } else { key.as_str() };
            manifest.units.push(name.to_owned());
            ("unit", name)
        } else {
            ensure!(metric_unit(key).is_some(), "Unsupported theme label");
            manifest.labels.push(key.clone());
            ("label", key.as_str())
        };
        let path = sprites.join(folder).join(format!("{name}.png"));
        heights.insert(key.clone(), save_sprite(entry, bitmaps, &path)?);
    }
    manifest.units.sort_unstable();
    manifest.labels.sort_unstable();
    for label in &manifest.labels {
        let unit = metric_unit(label).context("Unsupported theme label")?;
        for required in crate::theme3d::unit_sprite_keys(unit) {
            ensure!(
                manifest.units.iter().any(|name| name == required),
                "Missing unit sprite for {label}"
            );
        }
    }
    for (table, folder) in [("D3Num3BitCache", "digits3"), ("D3Num4BitCache", "digits4")] {
        for key in ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "."] {
            let name = if key == "." { "dot" } else { key };
            let path = sprites.join(folder).join(format!("{name}.png"));
            let height = save_sprite(&cache[table][key], bitmaps, &path)?;
            if folder == "digits3" && key == "8" {
                heights.insert(key.into(), height);
            }
        }
    }
    Ok(heights)
}

// Widen signed template coordinates before adding module, item and sprite offsets.
fn coord(value: &Value) -> Result<i64> {
    Ok(i32::try_from(value.as_i64().context("Invalid layout coordinate")?)?.into())
}

fn module_slot(
    module: &Value,
    heights: &BTreeMap<String, i32>,
) -> Result<Option<Theme3dSlotLayout>> {
    let items = module["GraphList"]["Collection`1+items"]
        .as_array()
        .context("Missing module items")?;
    ensure!(items.len() <= 64, "Too many module items");
    let Some(data) = items.iter().find(|item| item["TypeName"] == "Data") else {
        return Ok(None);
    };
    let metric = data["m_data"]["DataName"]
        .as_str()
        .context("Missing metric")?;
    ensure!(
        metric_unit(metric).is_some() && heights.contains_key(metric),
        "Missing metric sprite"
    );
    let x = coord(&module["X"])?;
    let y = coord(&module["Y"])?;
    let center = |item: &Value, sprite: &str| -> Result<[i32; 2]> {
        let height = i64::from(*heights.get(sprite).context("Missing layout sprite")?);
        // Landscape positions use the horizontal center and the top edge. The
        // rotated compositor subtracts floor(size / 2), including for odd sizes.
        let u = 1080 - y - coord(&item["posY"])? - (height + 1) / 2;
        let v = x + coord(&item["posX"])?;
        ensure!(
            (0..1080).contains(&u) && (0..2288).contains(&v),
            "Sprite outside panel"
        );
        Ok([u as i32, v as i32])
    };
    let value_center = center(data, "8")?;
    let mut label = None;
    let mut unit = None;
    for item in items.iter().filter(|item| item["TypeName"] == "Text") {
        let text = item["m_data"]["_Value"].as_str().unwrap_or_default();
        let key = text.to_ascii_uppercase().replace(' ', "").replace('/', "-");
        if unit.is_none() && UNITS.contains(&key.as_str()) {
            unit = Some(center(item, &key)?);
        } else if label.is_none() {
            label = Some(center(item, metric)?);
        }
    }
    let bar = items
        .iter()
        .find(|item| item["TypeName"] == "StatuBar")
        .map(|item| bar_layout(item, x, y))
        .transpose()?;
    Ok(Some(Theme3dSlotLayout {
        metric: metric.to_owned(),
        label_center: label.unwrap_or(value_center),
        value_center,
        unit_center: unit.unwrap_or(value_center),
        bar,
    }))
}

fn bar_layout(item: &Value, x: i64, y: i64) -> Result<Theme3dBar> {
    let w = coord(&item["height"])?;
    let h = coord(&item["width"])?;
    let u = 1080 - y - coord(&item["posY"])? - w;
    let v = x + coord(&item["posX"])?;
    ensure!(
        u >= 0 && v >= 0 && w > 0 && h > 0 && u + w <= 1080 && v + h <= 2288,
        "Bar outside panel"
    );
    let rgb = |value: &Value| -> Result<[u8; 3]> {
        ensure!(
            value.get("$unsupportedColor").is_none(),
            "Theme bars require explicit ARGB colors"
        );
        let color = value["argb"].as_u64().context("Invalid bar color")?;
        let [_, r, g, b] = u32::try_from(color)?.to_be_bytes();
        Ok([r, g, b])
    };
    Ok(Theme3dBar {
        rect: [u as i32, v as i32, w as i32, h as i32],
        from: rgb(&item["FrontColor"])?,
        to: rgb(&item["GradientColor"])?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rotates_top_anchored_sprites_and_gradient_bar_into_panel_coordinates() {
        let mut module = json!({
            "X": 44, "Y": 10, "GraphList": {"Collection`1+items": [
                {"TypeName":"Text", "posX":19, "posY":8, "m_data":{"_Value":"Speed"}},
                {"TypeName":"Data", "posX":22, "posY":49, "m_data":{"DataName":"UPSPEED"}},
                {"TypeName":"Text", "posX":30, "posY":91, "m_data":{"_Value":"KB/s"}},
                {"TypeName":"StatuBar", "posX":9, "posY":117, "width":91, "height":11,
                    "FrontColor":{"argb":0xFF0A2040u32}, "GradientColor":{"argb":0xFF103060u32}}
            ]}
        });
        let heights =
            BTreeMap::from([("8".into(), 20), ("UPSPEED".into(), 23), ("KB-S".into(), 9)]);
        let slot = module_slot(&module, &heights).unwrap().unwrap();
        assert_eq!(slot.label_center, [1050, 63]);
        assert_eq!(slot.value_center, [1011, 66]);
        assert_eq!(slot.unit_center, [974, 74]);
        let bar = slot.bar.unwrap();
        assert_eq!(bar.rect, [942, 53, 11, 91]);
        assert_eq!(bar.from, [10, 32, 64]);
        assert_eq!(bar.to, [16, 48, 96]);
        module["X"] = json!(i32::MAX);
        assert!(module_slot(&module, &heights).is_err());
    }

    #[test]
    fn unsupported_colors_only_block_import_when_a_gradient_uses_them() {
        let mut bar = json!({
            "posX":1, "posY":10, "width":99, "height":7,
            "FrontColor":{"argb":0xFF414141u32}, "GradientColor":{"argb":0xFF616161u32},
            "BackColor":{"$unsupportedColor":true}
        });
        assert!(bar_layout(&bar, 0, 0).is_ok());
        for field in ["FrontColor", "GradientColor"] {
            let original = bar[field].take();
            bar[field] = bar["BackColor"].clone();
            assert!(bar_layout(&bar, 0, 0).is_err());
            bar[field] = original;
        }
    }

    #[test]
    fn hidden_frames_are_unique_ordered_and_limited_to_four_pairs() {
        let mut pairs = json!([{"x":9,"y":13}, {"x":2,"y":5}, {"x":9,"y":13}]);
        assert_eq!(hide_ranges(&pairs).unwrap(), [[2, 5], [9, 13]]);
        pairs
            .as_array_mut()
            .unwrap()
            .extend((20..23).map(|n| json!({"x":n,"y":n})));
        assert!(hide_ranges(&pairs).is_err());
        assert!(hide_ranges(&json!([{"x":1,"y":0}])).is_err());
    }

    #[test]
    fn bitmap_is_rotated_clockwise_with_alpha_and_never_overwrites_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sprite.png");
        let mut source = image::RgbaImage::new(2, 3);
        let pixel = image::Rgba([130, 32, 9, 101]);
        source.put_pixel(0, 0, pixel);
        let mut bytes = Cursor::new(Vec::new());
        source.write_to(&mut bytes, ImageFormat::Png).unwrap();
        let bitmaps = [bytes.into_inner()];
        let entry = json!({"$bitmap":0});
        assert_eq!(save_sprite(&entry, &bitmaps, &path).unwrap(), 3);
        let image = image::open(&path).unwrap().into_rgba8();
        assert_eq!(image.dimensions(), (3, 2));
        assert_eq!(*image.get_pixel(2, 0), pixel);
        assert!(save_sprite(&entry, &bitmaps, &path).is_err());
    }
}
