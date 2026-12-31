mod bitmap_glyphs;
mod gauge;
pub(crate) mod smoothing;
mod text;

use crate::common::{
    apply_orientation, encode_jpeg, encode_jpeg_with, render_dimensions, JpegQualityMemo,
    MediaError,
};
use ab_glyph::FontVec;
use gauge::{draw_gauge, GaugeParams};
use image::{ImageBuffer, Rgb, RgbImage, RgbaImage};
use lianli_shared::media::{SensorDescriptor, SensorRange, SensorSourceConfig};
use lianli_shared::screen::ScreenInfo;
use lianli_shared::sensors::SensorInfo;
use parking_lot::Mutex;
use smoothing::ValueSmoother;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use text::{draw_sensor_text_fallback, draw_sensor_text_ttf, TextRenderParams};
use tracing::warn;

pub struct FrameInfo {
    pub data: Vec<u8>,
    pub frame_index: usize,
}

#[derive(Debug)]
pub struct SensorAsset {
    label: String,
    unit: String,
    orientation: f32,
    text_color: [u8; 3],
    background_color: [u8; 3],
    gauge_background_color: [u8; 3],
    ranges: Vec<(Option<f32>, [u8; 3])>,
    source: SensorSource,
    update_interval: Duration,
    gauge_start_angle: f32,
    gauge_sweep_angle: f32,
    gauge_outer_radius: f32,
    gauge_thickness: f32,
    bar_corner_radius: f32,
    value_font_size: f32,
    unit_font_size: f32,
    label_font_size: f32,
    font: Option<FontVec>,
    template_image: Option<Arc<RgbImage>>,
    decimal_places: u8,
    value_offset: i32,
    unit_offset: i32,
    label_offset: i32,
    screen: ScreenInfo,
    render_width: u32,
    render_height: u32,
    previous_frame: Mutex<FrameKey>,
    held_reading: Mutex<HeldReading>,
    smoother: Mutex<ValueSmoother>,
    frame_index: AtomicUsize,
    quality_memo: JpegQualityMemo,
    _retained_budget: crate::resource_budget::RetainedBudget,
}

impl SensorAsset {
    pub fn new(
        descriptor: &SensorDescriptor,
        orientation: f32,
        screen: &ScreenInfo,
        sensors: &[SensorInfo],
        background_image: Option<&Path>,
        update_interval_ms: u64,
    ) -> Result<Arc<Self>, MediaError> {
        for (field, text, size) in [
            (
                "label",
                descriptor.label.as_str(),
                descriptor.label_font_size,
            ),
            ("unit", descriptor.unit.as_str(), descriptor.unit_font_size),
            ("value", "", descriptor.value_font_size),
        ] {
            crate::text_validation::validate(text, size)
                .map_err(|error| MediaError::InvalidConfig(format!("Sensor {field}: {error}")))?;
        }
        let mut ranges = descriptor.gauge_ranges.clone();
        if ranges.is_empty() {
            ranges = vec![
                SensorRange {
                    max: Some(50.0),
                    color: [0, 200, 0],
                    alpha: 255,
                },
                SensorRange {
                    max: Some(80.0),
                    color: [220, 140, 0],
                    alpha: 255,
                },
                SensorRange {
                    max: None,
                    color: [220, 0, 0],
                    alpha: 255,
                },
            ];
        }
        ranges.sort_by(|a, b| match (a.max, b.max) {
            (Some(a_val), Some(b_val)) => a_val
                .partial_cmp(&b_val)
                .unwrap_or(std::cmp::Ordering::Equal),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        });

        let (rw, rh) = render_dimensions(screen, orientation);
        let mut retained_budget = crate::resource_budget::RetainedBudget::default();
        let mut limits = crate::image::decode_limits();
        limits.check_dimensions(rw, rh)?;
        limits.reserve_buffer(rw, rh, image::ColorType::Rgba8)?;

        let template_image: Option<Arc<RgbImage>> = background_image
            .filter(|path| !path.as_os_str().is_empty())
            .map(|path| {
                retained_budget.reserve(rw as usize * rh as usize * 3)?;
                let img = crate::image::open_image(path).map_err(|error| {
                    MediaError::InvalidConfig(format!(
                        "Sensor background image '{}': {error}",
                        path.display()
                    ))
                })?;
                let resized = img
                    .resize_exact(rw, rh, ::image::imageops::FilterType::Lanczos3)
                    .to_rgb8();
                Ok::<_, MediaError>(Arc::new(resized))
            })
            .transpose()?;

        if ranges.last().and_then(|r| r.max).is_some() {
            if let Some(last) = ranges.last().cloned() {
                ranges.push(SensorRange {
                    max: None,
                    color: last.color,
                    alpha: last.alpha,
                });
            }
        }

        let ranges = ranges.into_iter().map(|r| (r.max, r.color)).collect();

        let source = match &descriptor.source {
            SensorSourceConfig::Constant { value } => SensorSource::Constant(*value),
            SensorSourceConfig::Command { .. }
            | SensorSourceConfig::Hwmon { .. }
            | SensorSourceConfig::NvidiaGpu { .. }
            | SensorSourceConfig::AmdGpuUsage { .. }
            | SensorSourceConfig::WirelessCoolant { .. }
            | SensorSourceConfig::AioPump { .. }
            | SensorSourceConfig::CpuUsage
            | SensorSourceConfig::CpuBusyCores
            | SensorSourceConfig::MemUsage
            | SensorSourceConfig::MemUsed
            | SensorSourceConfig::MemFree
            | SensorSourceConfig::MemTotal
            | SensorSourceConfig::NetworkRx { .. }
            | SensorSourceConfig::NetworkTx { .. }
            | SensorSourceConfig::DiskRead { .. }
            | SensorSourceConfig::DiskWrite { .. }
            | SensorSourceConfig::DiskFree { .. } => {
                let sensor_source = descriptor.source.to_sensor_source();
                let sensor_info = sensors.iter().find(|s| s.source == sensor_source);
                let divider = sensor_info.map_or(1, |s| s.divider);
                match lianli_shared::sensors::resolve_sensor(&sensor_source, divider) {
                    Some(resolved) => SensorSource::Resolved(resolved),
                    None => return Err(MediaError::Sensor("sensor not found on system".into())),
                }
            }
        };

        let font_path = descriptor
            .font_path
            .clone()
            .or_else(lianli_shared::fonts::default_font_path);
        let font = if let Some(path) = font_path {
            let font = crate::fonts::load(&path)?;
            for (field, text, size) in [
                (
                    "label",
                    descriptor.label.as_str(),
                    descriptor.label_font_size,
                ),
                ("unit", descriptor.unit.as_str(), descriptor.unit_font_size),
                ("value", "0123456789.-", descriptor.value_font_size),
            ] {
                crate::text_validation::validate_font(&font, text, size).map_err(|error| {
                    MediaError::InvalidConfig(format!("Sensor {field}: {error}"))
                })?;
            }
            retained_budget.reserve(font.as_slice().len())?;
            Some(font)
        } else {
            None
        };

        let update_interval = Duration::from_millis(update_interval_ms.clamp(100, 10_000));
        let smoothing = Duration::from_millis(u64::from(descriptor.smoothing_ms.min(10_000)));
        let max_radius = ((rw.min(rh) as f32 / 2.0) - 6.0).max(20.0);
        let gauge_outer_radius = descriptor.gauge_outer_radius.clamp(20.0, max_radius);
        let gauge_thickness = descriptor
            .gauge_thickness
            .clamp(5.0, gauge_outer_radius - 5.0);
        let gauge_start_angle = (descriptor.gauge_start_angle % 360.0 + 360.0) % 360.0;
        let gauge_sweep_angle = descriptor.gauge_sweep_angle.clamp(10.0, 360.0);
        let bar_corner_radius = descriptor.bar_corner_radius.max(0.0);

        Ok(Arc::new(Self {
            label: descriptor.label.clone(),
            unit: descriptor.unit.clone(),
            orientation,
            text_color: descriptor.text_color,
            background_color: descriptor.background_color,
            gauge_background_color: descriptor.gauge_background_color,
            ranges,
            source,
            update_interval,
            gauge_start_angle,
            gauge_sweep_angle,
            gauge_outer_radius,
            gauge_thickness,
            bar_corner_radius,
            value_font_size: descriptor.value_font_size,
            unit_font_size: descriptor.unit_font_size,
            label_font_size: descriptor.label_font_size,
            font,
            template_image,
            decimal_places: descriptor.decimal_places,
            value_offset: descriptor.value_offset,
            unit_offset: descriptor.unit_offset,
            label_offset: descriptor.label_offset,
            screen: *screen,
            render_width: rw,
            render_height: rh,
            previous_frame: Mutex::default(),
            held_reading: Mutex::default(),
            smoother: Mutex::new(ValueSmoother::new(smoothing)),
            frame_index: 1.into(),
            quality_memo: JpegQualityMemo::default(),
            _retained_budget: retained_budget,
        }))
    }

    pub fn update_interval(&self) -> Duration {
        self.update_interval
    }

    /// Render the next frame. Skips encoding when the value text matches the
    /// previous frame and `force` is false. Returns `Ok(None)` when skipped.
    pub fn render_frame(&self, force: bool) -> Result<Option<FrameInfo>, MediaError> {
        let text_work = crate::text_work::FrameTextWork::begin();
        let reading = self.displayed_value();
        let value_text = self.format_value(reading);
        let value = if reading.is_finite() {
            reading.clamp(0.0, 100.0)
        } else {
            0.0
        };

        let gauge_color = self.color_for_value(if reading.is_finite() { reading } else { value });
        let key = FrameKey {
            text: value_text,
            color: gauge_color,
        };
        let mut prev = self.previous_frame.lock();
        if key == *prev && !force {
            return Ok(None);
        }

        let w = self.render_width;
        let h = self.render_height;

        let mut image = match &self.template_image {
            Some(tpl) => (**tpl).clone(),
            None => ImageBuffer::from_pixel(w, h, Rgb(self.background_color)),
        };

        draw_gauge(
            &mut image,
            w,
            h,
            GaugeParams {
                value,
                gauge_color,
                ring_color: self.gauge_background_color,
                outer_radius: self.gauge_outer_radius,
                thickness: self.gauge_thickness,
                start_angle: self.gauge_start_angle,
                sweep_angle: self.gauge_sweep_angle,
                corner_radius: self.bar_corner_radius,
            },
        );

        let text_params = TextRenderParams {
            label: &self.label,
            unit: &self.unit,
            color: self.text_color,
            value_size: self.value_font_size,
            unit_size: self.unit_font_size,
            label_size: self.label_font_size,
            value_offset: self.value_offset,
            unit_offset: self.unit_offset,
            label_offset: self.label_offset,
            value_text: &key.text,
        };

        if let Some(font) = &self.font {
            draw_sensor_text_ttf(&mut image, w, h, text_params, font);
        } else {
            draw_sensor_text_fallback(&mut image, w, h, text_params);
        }

        text_work.check()?;
        *prev = key;

        let oriented = apply_orientation(image, self.orientation);
        let data = encode_jpeg_with(oriented, &self.screen, &self.quality_memo)?;
        Ok(Some(FrameInfo {
            data,
            frame_index: self.frame_index.fetch_add(1, Ordering::SeqCst),
        }))
    }

    pub fn render_frame_rgba(&self, force: bool) -> Result<Option<RgbaImage>, MediaError> {
        let text_work = crate::text_work::FrameTextWork::begin();
        let reading = self.displayed_value();
        let value_text = self.format_value(reading);
        let value = if reading.is_finite() {
            reading.clamp(0.0, 100.0)
        } else {
            0.0
        };

        let gauge_color = self.color_for_value(if reading.is_finite() { reading } else { value });
        let key = FrameKey {
            text: value_text,
            color: gauge_color,
        };
        let mut prev = self.previous_frame.lock();
        if key == *prev && !force {
            return Ok(None);
        }

        let w = self.render_width;
        let h = self.render_height;

        let mut image = match &self.template_image {
            Some(tpl) => (**tpl).clone(),
            None => ImageBuffer::from_pixel(w, h, Rgb(self.background_color)),
        };

        draw_gauge(
            &mut image,
            w,
            h,
            GaugeParams {
                value,
                gauge_color,
                ring_color: self.gauge_background_color,
                outer_radius: self.gauge_outer_radius,
                thickness: self.gauge_thickness,
                start_angle: self.gauge_start_angle,
                sweep_angle: self.gauge_sweep_angle,
                corner_radius: self.bar_corner_radius,
            },
        );

        let text_params = TextRenderParams {
            label: &self.label,
            unit: &self.unit,
            color: self.text_color,
            value_size: self.value_font_size,
            unit_size: self.unit_font_size,
            label_size: self.label_font_size,
            value_offset: self.value_offset,
            unit_offset: self.unit_offset,
            label_offset: self.label_offset,
            value_text: &key.text,
        };

        if let Some(font) = &self.font {
            draw_sensor_text_ttf(&mut image, w, h, text_params, font);
        } else {
            draw_sensor_text_fallback(&mut image, w, h, text_params);
        }

        text_work.check()?;
        *prev = key;

        let oriented = apply_orientation(image, self.orientation);
        let (ow, oh) = oriented.dimensions();
        let mut rgba = RgbaImage::new(ow, oh);
        for (src, dst) in oriented.pixels().zip(rgba.pixels_mut()) {
            *dst = image::Rgba([src[0], src[1], src[2], 255]);
        }
        self.frame_index.fetch_add(1, Ordering::SeqCst);
        Ok(Some(rgba))
    }

    pub fn blank_frame(&self) -> FrameInfo {
        let image = match &self.template_image {
            Some(tpl) => (**tpl).clone(),
            None => ImageBuffer::from_pixel(
                self.render_width,
                self.render_height,
                Rgb(self.background_color),
            ),
        };
        let oriented = apply_orientation(image, self.orientation);
        FrameInfo {
            data: encode_jpeg(oriented, &self.screen).unwrap_or_default(),
            frame_index: self.frame_index.fetch_add(1, Ordering::SeqCst),
        }
    }

    fn format_value(&self, value: f32) -> String {
        if !value.is_finite() {
            return "-".into();
        }
        if self.decimal_places > 0 {
            format!("{:.prec$}", value, prec = self.decimal_places as usize)
        } else {
            format!("{:.0}", value.round())
        }
    }

    fn color_for_value(&self, value: f32) -> [u8; 3] {
        for (max, color) in &self.ranges {
            if max.map(|m| value <= m).unwrap_or(true) {
                return *color;
            }
        }
        self.ranges.last().map(|(_, c)| *c).unwrap_or([0, 200, 0])
    }

    fn displayed_value(&self) -> f32 {
        self.displayed_value_at(Instant::now())
    }

    fn displayed_value_at(&self, now: Instant) -> f32 {
        match self.read_value() {
            Some(reading) => self.smoother.lock().advance(reading, now),
            None => 0.0,
        }
    }

    fn read_value(&self) -> Option<f32> {
        match &self.source {
            SensorSource::Constant(value) => Some(*value),
            SensorSource::Resolved(resolved) => self.held_reading.lock().update(
                lianli_shared::sensors::read_sensor_value(resolved),
                &self.label,
            ),
        }
    }
}

/// A failed read keeps the gauge on its last value, since readings expire
/// across a suspend and return on their own.
#[derive(Debug, Default)]
struct HeldReading {
    value: Option<f32>,
    failed: bool,
}

impl HeldReading {
    fn update(&mut self, reading: anyhow::Result<f32>, label: &str) -> Option<f32> {
        match reading {
            Ok(value) => {
                self.value = Some(value);
                self.failed = false;
            }
            Err(error) => {
                if !std::mem::replace(&mut self.failed, true) {
                    warn!("sensor gauge '{label}' read failed: {error:#}");
                }
            }
        }
        self.value
    }
}

#[derive(Debug, Default, PartialEq)]
struct FrameKey {
    text: String,
    color: [u8; 3],
}

#[derive(Debug)]
enum SensorSource {
    Constant(f32),
    Resolved(lianli_shared::sensors::ResolvedSensor),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset_reading(value: f32) -> SensorAsset {
        let configured = if value.is_finite() { value } else { 0.0 };
        let descriptor = serde_json::from_value(serde_json::json!({
            "label": "RAM Used", "unit": "GB", "source": {"type": "constant", "value": configured}
        }))
        .unwrap();
        let asset =
            SensorAsset::new(&descriptor, 0.0, &ScreenInfo::TLLCD, &[], None, 1000).unwrap();
        let mut asset = Arc::try_unwrap(asset).unwrap();
        if !value.is_finite() {
            asset.source = SensorSource::Constant(value);
        }
        asset
    }

    #[test]
    fn displayed_value_is_not_limited_to_gauge_range() {
        let asset = asset_reading(512.4);
        assert!(asset.render_frame(true).unwrap().is_some());
        assert_eq!(asset.previous_frame.lock().text, "512");
    }

    #[test]
    fn failed_read_holds_the_gauge_until_the_sensor_recovers() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("sensor");
        let mut asset = asset_reading(0.0);
        asset.source = SensorSource::Resolved(lianli_shared::sensors::ResolvedSensor::SysfsFile {
            path: path.clone(),
            divider: 1,
        });

        assert!(asset.render_frame(true).unwrap().is_some());
        assert_eq!(asset.previous_frame.lock().text, "0");
        std::fs::write(&path, "42").unwrap();
        assert!(asset.render_frame(false).unwrap().is_some());
        assert_eq!(asset.previous_frame.lock().text, "42");
        std::fs::remove_file(&path).unwrap();
        assert!(asset.render_frame(false).unwrap().is_none());
        assert!(asset.render_frame_rgba(true).unwrap().is_some());
        assert_eq!(asset.previous_frame.lock().text, "42");
        std::fs::write(&path, "55").unwrap();
        assert!(asset.render_frame(false).unwrap().is_some());
        assert_eq!(asset.previous_frame.lock().text, "55");
    }

    #[test]
    fn range_color_change_renders_a_frame_even_when_the_text_is_unchanged() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("sensor");
        let mut asset = asset_reading(0.0);
        asset.source = SensorSource::Resolved(lianli_shared::sensors::ResolvedSensor::SysfsFile {
            path: path.clone(),
            divider: 10,
        });

        std::fs::write(&path, "796").unwrap();
        assert!(asset.render_frame(true).unwrap().is_some());
        std::fs::write(&path, "801").unwrap();
        assert!(asset.render_frame(false).unwrap().is_some());
        assert!(asset.render_frame(false).unwrap().is_none());
    }

    fn smoothed_sysfs_asset(path: &Path, smoothing_ms: u32) -> SensorAsset {
        let descriptor = serde_json::from_value(serde_json::json!({
            "label": "CPU", "unit": "°C", "source": {"type": "constant", "value": 0.0},
            "smoothing_ms": smoothing_ms
        }))
        .unwrap();
        let asset =
            SensorAsset::new(&descriptor, 0.0, &ScreenInfo::TLLCD, &[], None, 1000).unwrap();
        let mut asset = Arc::try_unwrap(asset).unwrap();
        asset.source = SensorSource::Resolved(lianli_shared::sensors::ResolvedSensor::SysfsFile {
            path: path.to_path_buf(),
            divider: 1,
        });
        asset
    }

    fn assert_near(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 0.01,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn smoothed_gauge_eases_toward_a_new_reading_instead_of_jumping() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("sensor");
        std::fs::write(&path, "20").unwrap();
        let asset = smoothed_sysfs_asset(&path, 10_000);
        let start = Instant::now();

        assert_near(asset.displayed_value_at(start), 20.0);
        std::fs::write(&path, "90").unwrap();
        assert_near(
            asset.displayed_value_at(start + Duration::from_secs(1)),
            26.66,
        );
    }

    #[test]
    fn first_successful_reading_after_failed_reads_is_shown_without_easing() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("sensor");
        let asset = smoothed_sysfs_asset(&path, 10_000);
        let start = Instant::now();

        assert_near(asset.displayed_value_at(start), 0.0);
        std::fs::write(&path, "55").unwrap();
        assert_near(
            asset.displayed_value_at(start + Duration::from_secs(1)),
            55.0,
        );
    }

    #[test]
    fn non_finite_reading_renders_placeholder() {
        let asset = asset_reading(f32::NAN);
        assert!(asset.render_frame_rgba(true).unwrap().is_some());
        assert_eq!(asset.previous_frame.lock().text, "-");
    }
}
