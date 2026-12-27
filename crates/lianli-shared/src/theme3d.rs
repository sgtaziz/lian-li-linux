use crate::media::SensorSourceConfig;
use crate::sensors::SensorCategory;
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const THEME3D_DIR_NAME: &str = "3d-themes";

const PANEL_WIDTH: i32 = 1080;
const PANEL_HEIGHT: i32 = 2288;
const MANIFEST_VERSION: u32 = 1;
const MAX_SLOTS: usize = 4;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Theme3dManifest {
    pub version: u32,
    pub id: String,
    pub name: String,
    pub fps: f32,
    pub video: String,
    pub video_mp4: String,
    pub preview: String,
    #[serde(default)]
    pub hide_ranges: Vec<[u32; 2]>,
    pub labels: Vec<String>,
    pub units: Vec<String>,
    pub slots: Vec<Theme3dSlotLayout>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Theme3dSlotLayout {
    pub metric: String,
    pub label_center: [i32; 2],
    pub value_center: [i32; 2],
    pub unit_center: [i32; 2],
    #[serde(default)]
    pub bar: Option<Theme3dBar>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Theme3dBar {
    pub rect: [i32; 4],
    pub from: [u8; 3],
    pub to: [u8; 3],
    #[serde(default = "default_gradient")]
    pub gradient: bool,
    #[serde(default)]
    pub from_end: bool,
    #[serde(default)]
    pub invert: bool,
}

fn default_gradient() -> bool {
    true
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Theme3dSettings {
    #[serde(default)]
    pub theme: String,
    #[serde(default)]
    pub slots: Vec<Theme3dSlotConfig>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Theme3dSlotConfig {
    pub metric: Option<String>,
    pub source: Option<SensorSourceConfig>,
    pub bar_max: Option<f32>,
    /// Label centre in landscape pixels from the top left. `None` keeps the theme's own position.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<[i32; 2]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum Theme3dUnit {
    Percent,
    Celsius,
    Rpm,
    Watt,
    Volt,
    Ghz,
    Gb,
    Speed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme3dSummary {
    pub theme_json: PathBuf,
    pub id: String,
    pub name: String,
    pub labels: Vec<String>,
    pub slots: Vec<Theme3dSlotSummary>,
    pub video_mp4: PathBuf,
    pub preview_jpeg_base64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme3dSlotSummary {
    pub metric: String,
    pub has_bar: bool,
    /// The theme's own label centre, in the coordinates of `Theme3dSlotConfig::position`.
    #[serde(default)]
    pub position: Option<[i32; 2]>,
}

/// A readout with a sample value, turned upright for placing it on a landscape preview.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme3dReadout {
    pub image_png_base64: String,
    pub size: [u32; 2],
    /// Label centre measured from the image's top left corner.
    pub anchor: [i32; 2],
    /// Positions that keep the whole readout on the panel.
    pub min: [i32; 2],
    pub max: [i32; 2],
}

/// Panel coordinates are the landscape view rotated a quarter turn clockwise.
pub fn landscape_to_panel([x, y]: [i32; 2]) -> [i32; 2] {
    [(PANEL_WIDTH - 1).saturating_sub(y), x]
}

pub fn panel_to_landscape([u, v]: [i32; 2]) -> [i32; 2] {
    [v, (PANEL_WIDTH - 1).saturating_sub(u)]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme3dLibrary {
    #[serde(default)]
    pub can_import: bool,
    pub folder: PathBuf,
    pub themes: Vec<Theme3dSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theme3dImportStatus {
    pub operation_id: String,
    pub finished: bool,
    #[serde(default)]
    pub imported: usize,
    #[serde(default)]
    pub skipped: usize,
    #[serde(default)]
    pub failed: usize,
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_ui: Option<crate::ui_message::UiMessage>,
}

const METRICS: &[(&str, Theme3dUnit, Option<SensorCategory>)] = &[
    (
        "CPULOAD",
        Theme3dUnit::Percent,
        Some(SensorCategory::CpuUsage),
    ),
    (
        "GPULOAD",
        Theme3dUnit::Percent,
        Some(SensorCategory::GpuUsage),
    ),
    (
        "RAMLOAD",
        Theme3dUnit::Percent,
        Some(SensorCategory::MemUsage),
    ),
    ("DRVLOAD", Theme3dUnit::Percent, None),
    (
        "CPUTEMP",
        Theme3dUnit::Celsius,
        Some(SensorCategory::CpuTemp),
    ),
    (
        "GPUTEMP",
        Theme3dUnit::Celsius,
        Some(SensorCategory::GpuTemp),
    ),
    ("HDDTEMP", Theme3dUnit::Celsius, None),
    ("CPUFAN", Theme3dUnit::Rpm, None),
    ("GPUFAN", Theme3dUnit::Rpm, None),
    ("PUMPLIANLI", Theme3dUnit::Rpm, None),
    ("CPUPWR", Theme3dUnit::Watt, None),
    ("GPUPWR", Theme3dUnit::Watt, None),
    ("CPUVOLTAGE", Theme3dUnit::Volt, None),
    ("GPUVOLTAGE", Theme3dUnit::Volt, None),
    ("CPUCLOCK_G", Theme3dUnit::Ghz, None),
    (
        "GPUCLOCK_G",
        Theme3dUnit::Ghz,
        Some(SensorCategory::GpuClockCore),
    ),
    ("RAM_GB", Theme3dUnit::Gb, Some(SensorCategory::MemUsed)),
    (
        "UPSPEED",
        Theme3dUnit::Speed,
        Some(SensorCategory::NetworkTx),
    ),
    (
        "DOWNDSPEED",
        Theme3dUnit::Speed,
        Some(SensorCategory::NetworkRx),
    ),
];

fn metric_entry(
    metric: &str,
) -> Option<&'static (&'static str, Theme3dUnit, Option<SensorCategory>)> {
    METRICS.iter().find(|(name, _, _)| *name == metric)
}

pub fn metric_unit(metric: &str) -> Option<Theme3dUnit> {
    metric_entry(metric).map(|(_, unit, _)| *unit)
}

pub fn metric_category(metric: &str) -> Option<SensorCategory> {
    metric_entry(metric).and_then(|(_, _, category)| *category)
}

fn centre_in_panel(centre: [i32; 2]) -> bool {
    (0..PANEL_WIDTH).contains(&centre[0]) && (0..PANEL_HEIGHT).contains(&centre[1])
}

fn rect_in_panel(rect: [i32; 4]) -> bool {
    let [x, y, w, h] = rect;
    w > 0
        && h > 0
        && x >= 0
        && y >= 0
        && x.checked_add(w).is_some_and(|right| right <= PANEL_WIDTH)
        && y.checked_add(h)
            .is_some_and(|bottom| bottom <= PANEL_HEIGHT)
}

fn is_bare_file_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name.len() <= 128
        && Path::new(name).file_name() == Some(name.as_ref())
}

pub fn read_regular(path: &Path, limit: u64) -> Result<Vec<u8>> {
    use std::io::Read;
    let file = crate::media::open_regular_file(path)?;
    let metadata = file.metadata()?;
    ensure!(metadata.len() <= limit, "Invalid or oversized theme file");
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= limit,
        "Theme file exceeds the size limit"
    );
    Ok(bytes)
}

fn validate_manifest(manifest: &Theme3dManifest) -> Result<()> {
    ensure!(is_bare_file_name(&manifest.id), "Invalid theme id");
    ensure!(
        (1.0..=60.0).contains(&manifest.fps),
        "Invalid theme frame rate"
    );
    ensure!(
        manifest.hide_ranges.len() <= 4,
        "Too many hidden frame ranges"
    );
    ensure!(
        manifest.hide_ranges.iter().all(|[start, end]| start <= end),
        "Invalid hidden frame range"
    );
    ensure!(
        manifest.labels.len() <= 64 && manifest.units.len() <= 64,
        "Too many theme sprites"
    );
    for (field, value) in [
        ("video", &manifest.video),
        ("video_mp4", &manifest.video_mp4),
        ("preview", &manifest.preview),
    ] {
        if !is_bare_file_name(value) {
            bail!("manifest '{field}' must be a bare file name, got '{value}'");
        }
    }
    if manifest.version != MANIFEST_VERSION {
        bail!(
            "unsupported 3D theme manifest version {} (expected {MANIFEST_VERSION})",
            manifest.version
        );
    }
    if manifest.slots.len() > MAX_SLOTS {
        bail!(
            "3D theme has {} slots, at most {MAX_SLOTS} are supported",
            manifest.slots.len()
        );
    }
    for slot in &manifest.slots {
        for (what, centre) in [
            ("label", slot.label_center),
            ("value", slot.value_center),
            ("unit", slot.unit_center),
        ] {
            if !centre_in_panel(centre) {
                bail!(
                    "slot '{}' {what} centre {centre:?} is outside the {PANEL_WIDTH}x{PANEL_HEIGHT} panel",
                    slot.metric
                );
            }
        }
        if let Some(bar) = &slot.bar {
            if !rect_in_panel(bar.rect) {
                bail!(
                    "slot '{}' bar {:?} is outside the panel",
                    slot.metric,
                    bar.rect
                );
            }
        }
    }
    Ok(())
}

pub fn load_manifest(theme_json: &Path) -> Result<Theme3dManifest> {
    let bytes = read_regular(theme_json, 32 * 1024)
        .with_context(|| format!("reading {}", theme_json.display()))?;
    let manifest: Theme3dManifest = serde_json::from_slice(&bytes)
        .with_context(|| format!("parsing {}", theme_json.display()))?;
    validate_manifest(&manifest).with_context(|| format!("validating {}", theme_json.display()))?;
    Ok(manifest)
}

/// The 3D theme library a daemon reads: `3d-themes` beside its config file.
pub fn library_folder(config_path: &Path) -> PathBuf {
    config_path
        .parent()
        .unwrap_or(Path::new("."))
        .join(THEME3D_DIR_NAME)
}

/// The raw stream and sprites always come from the active daemon's library, wherever the video lives.
pub fn resolve_manifest(library: &Path, settings: &Theme3dSettings) -> Result<PathBuf> {
    ensure!(is_bare_file_name(&settings.theme), "Invalid 3D theme id");
    let dir = library.join(&settings.theme);
    ensure!(
        dir.symlink_metadata().is_ok_and(|m| m.is_dir()),
        "3D theme '{}' is missing from {}",
        settings.theme,
        library.display()
    );
    Ok(dir.join("theme.json"))
}

pub fn list_themes(themes_dir: &Path) -> Vec<(PathBuf, Theme3dManifest)> {
    let Ok(entries) = std::fs::read_dir(themes_dir) else {
        return Vec::new();
    };
    let mut themes: Vec<(PathBuf, Theme3dManifest)> = entries
        .take(1024)
        .filter_map(|entry| {
            let entry = entry.ok()?;
            if !entry.file_type().ok()?.is_dir() {
                return None;
            }
            let folder = entry.path();
            let manifest = load_manifest(&folder.join("theme.json")).ok()?;
            (folder.file_name()? == manifest.id.as_str()).then_some((folder, manifest))
        })
        .take(64)
        .collect();
    themes.sort_by(|a, b| a.1.name.cmp(&b.1.name).then_with(|| a.0.cmp(&b.0)));
    themes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::LcdConfig;
    use crate::media::MediaType;

    const MANIFEST: &str = r#"{"version":1,"id":"3D9tech","name":"3D9tech","fps":25.0,"video":"video.h264",
      "video_mp4":"video.mp4","preview":"preview.jpg","hide_ranges":[[150,308]],
      "labels":["CPULOAD","CPUTEMP"],"units":["PERCENT","C"],
      "slots":[{"metric":"CPULOAD","label_center":[940,349],"value_center":[860,349],"unit_center":[770,349]}]}"#;

    fn tempdir_with(file: &str, contents: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(file), contents).unwrap();
        dir
    }

    #[test]
    fn manifest_round_trips_and_rejects_bad_version() {
        let m: Theme3dManifest = serde_json::from_str(MANIFEST).unwrap();
        assert_eq!(m.slots[0].bar, None);
        assert_eq!(m.hide_ranges, vec![[150, 308]]);
        let again: Theme3dManifest =
            serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(again, m);

        let ok = tempdir_with("theme.json", MANIFEST);
        assert_eq!(load_manifest(&ok.path().join("theme.json")).unwrap(), m);
        let bad = tempdir_with(
            "theme.json",
            &MANIFEST.replace("\"version\":1", "\"version\":2"),
        );
        assert!(load_manifest(&bad.path().join("theme.json")).is_err());
    }

    #[test]
    fn manifest_checks_hidden_frame_ranges() {
        for (ranges, valid) in [
            ("[0,0],[2,2],[3,4],[5,6]", true),
            ("[1,2],[3,4],[5,6],[7,8],[9,10]", false),
            ("[2,1]", false),
        ] {
            let dir = tempdir_with("theme.json", &MANIFEST.replace("[150,308]", ranges));
            assert_eq!(load_manifest(&dir.path().join("theme.json")).is_ok(), valid);
        }
    }

    #[test]
    fn manifest_rejects_centres_off_the_panel() {
        let bad = tempdir_with(
            "theme.json",
            &MANIFEST.replace("\"value_center\":[860,349]", "\"value_center\":[1200,10]"),
        );
        assert!(load_manifest(&bad.path().join("theme.json")).is_err());
    }

    #[test]
    fn manifest_validates_bar_rect_and_slot_count() {
        let with_bar = |rect: &str| {
            MANIFEST.replace(
                "\"unit_center\":[770,349]}",
                &format!("\"unit_center\":[770,349],\"bar\":{{\"rect\":{rect},\"from\":[0,0,0],\"to\":[255,255,255]}}}}"),
            )
        };
        let ok = tempdir_with("theme.json", &with_bar("[100,100,50,400]"));
        assert!(
            load_manifest(&ok.path().join("theme.json")).unwrap().slots[0]
                .bar
                .is_some()
        );
        let off = tempdir_with("theme.json", &with_bar("[1060,100,50,400]"));
        assert!(load_manifest(&off.path().join("theme.json")).is_err());

        let slot =
            r#"{"metric":"CPULOAD","label_center":[1,1],"value_center":[1,1],"unit_center":[1,1]}"#;
        for (count, valid) in [(0, true), (4, true), (5, false)] {
            let slots = vec![slot; count].join(",");
            let json = format!(
                r#"{{"version":1,"id":"x","name":"x","fps":25.0,"video":"v","video_mp4":"m","preview":"p","labels":[],"units":[],"slots":[{slots}]}}"#
            );
            let dir = tempdir_with("theme.json", &json);
            assert_eq!(
                load_manifest(&dir.path().join("theme.json")).is_ok(),
                valid,
                "{count} slots"
            );
        }
    }

    #[test]
    fn manifest_rejects_file_names_that_leave_the_theme_folder() {
        for field in ["video", "video_mp4", "preview"] {
            for bad in ["/etc/x", "../x", "sub/x", "", "."] {
                let json = serde_json::from_str::<serde_json::Value>(MANIFEST)
                    .map(|mut value| {
                        value[field] = bad.into();
                        value.to_string()
                    })
                    .unwrap();
                let dir = tempdir_with("theme.json", &json);
                assert!(
                    load_manifest(&dir.path().join("theme.json")).is_err(),
                    "{field}={bad:?}"
                );
            }
        }
    }

    #[test]
    fn metric_table_maps_units_and_categories() {
        assert_eq!(metric_unit("UPSPEED"), Some(Theme3dUnit::Speed));
        assert_eq!(metric_unit("CPUCLOCK_G"), Some(Theme3dUnit::Ghz));
        assert_eq!(metric_category("CPUTEMP"), Some(SensorCategory::CpuTemp));
        assert_eq!(metric_category("CPUFAN"), None);
        assert_eq!(metric_unit("NOPE"), None);
    }

    #[test]
    fn slot_position_is_optional_and_unset_ones_are_not_written() {
        let old = serde_json::json!({"metric": null, "source": null, "bar_max": null});
        let slot: Theme3dSlotConfig = serde_json::from_value(old.clone()).unwrap();
        assert_eq!(slot.position, None);
        assert_eq!(serde_json::to_value(&slot).unwrap(), old);

        let mut placed = old;
        placed["position"] = serde_json::json!([1946, 88]);
        let slot: Theme3dSlotConfig = serde_json::from_value(placed.clone()).unwrap();
        assert_eq!(slot.position, Some([1946, 88]));
        assert_eq!(serde_json::to_value(&slot).unwrap(), placed);
    }

    #[test]
    fn landscape_corners_map_to_the_rotated_panel_and_back() {
        for (landscape, panel) in [
            ([0, 0], [1079, 0]),
            ([2287, 0], [1079, 2287]),
            ([0, 1079], [0, 0]),
            ([2287, 1079], [0, 2287]),
        ] {
            assert_eq!(landscape_to_panel(landscape), panel);
            assert_eq!(panel_to_landscape(panel), landscape);
        }
    }

    #[test]
    fn theme3d_entries_round_trip_and_only_video_entries_play_them() {
        let old: LcdConfig =
            serde_json::from_str(r#"{"index":0,"type":"color","rgb":[1,2,3]}"#).unwrap();
        assert!(old.theme3d.is_none());
        assert!(serde_json::to_value(&old).unwrap().get("theme3d").is_none());

        let json = serde_json::json!({
            "index": 0,
            "type": "video",
            "path": "/x/3D9tech/video.mp4",
            "theme3d": {"theme": "3D9tech", "slots": [{"metric": "CPUTEMP", "source": null, "bar_max": null}]}
        });
        let mut cfg: LcdConfig = serde_json::from_value(json).unwrap();
        let settings = cfg.theme3d_settings().unwrap();
        assert_eq!(settings.theme, "3D9tech");
        assert_eq!(settings.slots[0].metric.as_deref(), Some("CPUTEMP"));
        assert!(settings.slots[0].source.is_none() && settings.slots[0].bar_max.is_none());
        let reparsed: LcdConfig =
            serde_json::from_value(serde_json::to_value(&cfg).unwrap()).unwrap();
        assert_eq!(
            serde_json::to_value(&reparsed).unwrap(),
            serde_json::to_value(&cfg).unwrap()
        );
        assert!(cfg.validate_settings().is_ok());

        cfg.media_type = MediaType::Image;
        assert!(cfg.theme3d_settings().is_none());
    }

    #[test]
    fn library_rejects_traversal_symlinks_mismatched_ids_and_oversized_files() {
        let root = tempfile::tempdir().unwrap();
        let other = tempdir_with("theme.json", MANIFEST);
        std::os::unix::fs::symlink(other.path(), root.path().join("3D9tech")).unwrap();
        for theme in ["../other", "/tmp", ".", "3D9tech", ""] {
            let settings = Theme3dSettings {
                theme: theme.into(),
                slots: vec![],
            };
            assert!(resolve_manifest(root.path(), &settings).is_err());
        }
        let folder = root.path().join("other");
        std::fs::create_dir(&folder).unwrap();
        let path = folder.join("theme.json");
        std::fs::write(&path, MANIFEST).unwrap();
        assert!(list_themes(root.path()).is_empty());
        std::fs::write(&path, format!("{MANIFEST}{}", " ".repeat(32768))).unwrap();
        assert!(load_manifest(&path).is_err());
        std::fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(other.path().join("theme.json"), &path).unwrap();
        assert!(load_manifest(&path).is_err());
    }

    #[test]
    fn list_themes_skips_broken_and_sorts_by_name() {
        let root = tempfile::tempdir().unwrap();
        for (folder, contents) in [
            (
                "b",
                MANIFEST.replace("\"name\":\"3D9tech\"", "\"name\":\"B\""),
            ),
            (
                "a",
                MANIFEST.replace("\"name\":\"3D9tech\"", "\"name\":\"A\""),
            ),
            ("c", "garbage".to_string()),
        ] {
            std::fs::create_dir(root.path().join(folder)).unwrap();
            std::fs::write(
                root.path().join(folder).join("theme.json"),
                contents.replace("3D9tech", folder),
            )
            .unwrap();
        }
        let themes = list_themes(root.path());
        let listed: Vec<_> = themes
            .iter()
            .map(|(dir, m)| (dir.clone(), m.name.as_str()))
            .collect();
        assert_eq!(
            listed,
            vec![(root.path().join("a"), "A"), (root.path().join("b"), "B")]
        );
        assert!(list_themes(&root.path().join("missing")).is_empty());
    }
}
