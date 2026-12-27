use crate::common::MediaError;
use crate::custom::helpers::{fast_overlay, resolve_sensor_source};
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder, Rgba, RgbaImage};
use lianli_shared::media::SensorSourceConfig;
use lianli_shared::sensors::enumerate::{gpu, hwmon, net_disk};
use lianli_shared::sensors::{
    pick_source_for_category, read_sensor_value, ResolvedSensor, SensorCategory, SensorInfo,
    SensorSource,
};
use lianli_shared::theme3d::{
    landscape_to_panel, load_manifest, metric_category, metric_unit, panel_to_landscape,
    Theme3dBar, Theme3dManifest, Theme3dSettings, Theme3dSlotConfig, Theme3dSlotLayout,
    Theme3dUnit,
};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tracing::{debug, warn};

const SENSOR_RETRY: Duration = Duration::from_secs(2);
const NVIDIA_LIST_MAX_WAIT: Duration = Duration::from_secs(64);
const CANVAS_WIDTH: u32 = 1080;
const CANVAS_HEIGHT: u32 = 2288;
const DIGIT_OVERLAP: i32 = 6;
const DIGIT_GLYPHS: [&str; 11] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "dot"];
const DEFAULT_BAR_MAX: f32 = 100.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigitSet {
    Three,
    Four,
}

pub(crate) fn unit_key(unit: Theme3dUnit) -> &'static str {
    match unit {
        Theme3dUnit::Percent => "PERCENT",
        Theme3dUnit::Celsius => "C",
        Theme3dUnit::Rpm => "RPM",
        Theme3dUnit::Watt => "W",
        Theme3dUnit::Volt => "V",
        Theme3dUnit::Ghz => "GHZ",
        Theme3dUnit::Gb => "GB",
        Theme3dUnit::Speed => "KB-S",
    }
}

// Sensors report clocks in MHz, voltages in mV and rates in decimal MB/s; themes show GHz, V and KiB/s.
fn display_value(unit: Theme3dUnit, value: f32) -> f32 {
    match unit {
        Theme3dUnit::Ghz | Theme3dUnit::Volt => value / 1000.0,
        Theme3dUnit::Speed => value * 1_000_000.0 / 1024.0,
        _ => value,
    }
}

pub fn format_value(unit: Theme3dUnit, value: f32) -> Option<String> {
    if !value.is_finite() {
        return None;
    }
    let value = display_value(unit, value.max(0.0));
    Some(match unit {
        Theme3dUnit::Volt => format!("{:.1}", (value * 10.0).round() / 10.0),
        _ => format!("{:.0}", value.round()),
    })
}

pub fn digit_set_for(text: &str) -> DigitSet {
    if text.len() < 4 {
        DigitSet::Three
    } else {
        DigitSet::Four
    }
}

fn default_bar_max(metric: &str) -> f32 {
    match metric {
        "CPUTEMP" | "HDDTEMP" => Some(110.0),
        "RAM_GB" => total_memory_gib(),
        "CPUCLOCK_G" => cpu_max_clock_ghz(),
        _ => None,
    }
    .filter(|max| max.is_finite() && *max > 0.0)
    .unwrap_or(DEFAULT_BAR_MAX)
}

fn total_memory_gib() -> Option<f32> {
    let meminfo = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = meminfo.lines().find(|line| line.starts_with("MemTotal:"))?;
    let kib: f32 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib / (1024.0 * 1024.0))
}

fn cpu_max_clock_ghz() -> Option<f32> {
    let khz = std::fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq")
        .ok()?
        .trim()
        .parse::<f32>()
        .ok()?;
    Some(khz / 1_000_000.0)
}

fn bar_fraction(shown: &str, max: f32) -> f32 {
    let value: f32 = shown.parse().unwrap_or(0.0);
    (value / max).clamp(0.0, 1.0)
}

fn load_sprite(path: &Path) -> Result<RgbaImage, MediaError> {
    let bytes = lianli_shared::theme3d::read_regular(path, 2 * 1024 * 1024).map_err(|e| {
        MediaError::InvalidConfig(format!("Reading theme sprite {}: {e}", path.display()))
    })?;
    let mut reader =
        image::ImageReader::with_format(std::io::Cursor::new(bytes), image::ImageFormat::Png);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(512);
    limits.max_image_height = Some(1024);
    limits.max_alloc = Some(8 * 1024 * 1024);
    reader.limits(limits);
    reader
        .decode()
        .map(|image| image.into_rgba8())
        .map_err(|error| {
            MediaError::InvalidConfig(format!("3D theme sprite {}: {error}", path.display()))
        })
}

fn draw_centred(canvas: &mut RgbaImage, sprite: &RgbaImage, centre: [i32; 2]) {
    fast_overlay(
        canvas,
        sprite,
        i64::from(centre[0]) - i64::from(sprite.width() / 2),
        i64::from(centre[1]) - i64::from(sprite.height() / 2),
    );
}

struct DigitSprites {
    three: Vec<RgbaImage>,
    four: Vec<RgbaImage>,
}

impl DigitSprites {
    fn load(sprites: &Path) -> Result<Self, MediaError> {
        let load_set = |folder: &str| {
            DIGIT_GLYPHS
                .iter()
                .map(|glyph| load_sprite(&sprites.join(folder).join(format!("{glyph}.png"))))
                .collect::<Result<Vec<_>, _>>()
        };
        Ok(Self {
            three: load_set("digits3")?,
            four: load_set("digits4")?,
        })
    }

    /// Room for short and long values, which are drawn with different digit sets.
    fn widest_value_size(&self, unit: Theme3dUnit) -> (u32, u32) {
        let longest = match unit {
            Theme3dUnit::Volt => 4,
            Theme3dUnit::Rpm => 5,
            Theme3dUnit::Speed => 6,
            _ => 3,
        };
        let room = |glyphs: &[RgbaImage], count: u32| {
            let width = glyphs.iter().map(|glyph| glyph.width()).max().unwrap_or(0);
            let height = glyphs.iter().map(|glyph| glyph.height()).max().unwrap_or(0);
            // Digits align to the right edge of a centred "9", so wider ones reach further left.
            let nine = glyphs.get(9).map_or(width, |glyph| glyph.width());
            (2 * width - nine, height * count)
        };
        let short = room(&self.three, 3);
        if longest == 3 {
            return short;
        }
        let long = room(&self.four, longest);
        (short.0.max(long.0), short.1.max(long.1))
    }

    fn glyph(&self, set: DigitSet, ch: char) -> Option<&RgbaImage> {
        let index = match ch {
            '0'..='9' => ch as usize - '0' as usize,
            '.' => 10,
            _ => return None,
        };
        match set {
            DigitSet::Three => self.three.get(index),
            DigitSet::Four => self.four.get(index),
        }
    }

    fn draw(&self, canvas: &mut RgbaImage, text: &str, centre: [i32; 2]) {
        let set = digit_set_for(text);
        let Some(nine) = self.glyph(set, '9') else {
            return;
        };
        let advance = |glyph: &RgbaImage| glyph.height() as i32 - DIGIT_OVERLAP;
        let run: i32 = text
            .chars()
            .filter_map(|ch| self.glyph(set, ch))
            .map(advance)
            .sum();
        // Digits share the top edge of the upright "9" and the point sits on its baseline.
        let left = centre[0] - nine.width() as i32 / 2;
        let right = left + nine.width() as i32;
        let mut y = centre[1] - run / 2;
        for ch in text.chars() {
            let Some(glyph) = self.glyph(set, ch) else {
                continue;
            };
            let x = if ch == '.' {
                left
            } else {
                right - glyph.width() as i32
            };
            fast_overlay(canvas, glyph, i64::from(x), i64::from(y));
            y += advance(glyph);
        }
    }
}

fn fill_bar(canvas: &mut RgbaImage, bar: &Theme3dBar, fraction: f32) {
    let [x, y, w, h] = bar.rect;
    let fraction = fraction.clamp(0.0, 1.0);
    let fraction = if bar.invert { 1.0 - fraction } else { fraction };
    let filled = (fraction * h as f32) as i32;
    let start = if bar.from_end { y + h - filled } else { y };
    let lerp =
        |from: u8, to: u8, t: f32| (from as f32 + (to as f32 - from as f32) * t).round() as u8;
    for row in 0..filled {
        let t = if bar.gradient && filled > 1 {
            row as f32 / (filled - 1) as f32
        } else {
            0.0
        };
        let colour = Rgba([
            lerp(bar.from[0], bar.to[0], t),
            lerp(bar.from[1], bar.to[1], t),
            lerp(bar.from[2], bar.to[2], t),
            255,
        ]);
        for col in x..x + w {
            if let Some(pixel) = canvas.get_pixel_mut_checked(col as u32, (start + row) as u32) {
                *pixel = colour;
            }
        }
    }
}

/// What a slot reads: the sensor picked for it, or the category Automatic picks from.
enum SensorLookup {
    Source(SensorSourceConfig),
    Category(SensorCategory),
}

impl SensorLookup {
    fn for_slot(config: Option<&Theme3dSlotConfig>, metric: &str) -> Option<Self> {
        match config.and_then(|config| config.source.clone()) {
            Some(source) => Some(Self::Source(source)),
            None => metric_category(metric).map(Self::Category),
        }
    }

    fn resolve(&self, sensors: &[SensorInfo]) -> Option<ResolvedSensor> {
        match self {
            Self::Source(source) => resolve_listed(source, sensors),
            Self::Category(category) => {
                resolve_listed(&pick_source_for_category(*category, sensors)?, sensors)
            }
        }
    }

    /// Automatic picks from the sensor list, and a rate sensor takes its divider from it.
    fn reads_list(&self) -> bool {
        match self {
            Self::Source(source) => is_rate(source),
            Self::Category(_) => true,
        }
    }
}

fn is_rate(source: &SensorSourceConfig) -> bool {
    matches!(
        source,
        SensorSourceConfig::NetworkRx { .. }
            | SensorSourceConfig::NetworkTx { .. }
            | SensorSourceConfig::DiskRead { .. }
            | SensorSourceConfig::DiskWrite { .. }
    )
}

// A rate sensor waits until listed, since its divider comes from the list.
fn resolve_listed(source: &SensorSourceConfig, sensors: &[SensorInfo]) -> Option<ResolvedSensor> {
    if is_rate(source) {
        let target = source.to_sensor_source();
        if !sensors.iter().any(|sensor| sensor.source == target) {
            return None;
        }
    }
    resolve_sensor_source(source, sensors)
}

struct SlotSensor {
    lookup: Option<SensorLookup>,
    resolved: Option<ResolvedSensor>,
    retry_at: Option<Instant>,
}

impl SlotSensor {
    fn new(lookup: Option<SensorLookup>, sensors: &[SensorInfo], now: Instant) -> Self {
        let resolved = lookup.as_ref().and_then(|lookup| lookup.resolve(sensors));
        let retry_at = (lookup.is_some() && resolved.is_none()).then(|| now + SENSOR_RETRY);
        Self {
            lookup,
            resolved,
            retry_at,
        }
    }

    fn current(
        &mut self,
        now: Instant,
        resolve: impl FnOnce(&SensorLookup) -> Option<ResolvedSensor>,
    ) -> Option<ResolvedSensor> {
        if let (Some(lookup), Some(retry_at)) = (&self.lookup, self.retry_at) {
            if now >= retry_at {
                self.resolved = resolve(lookup);
                self.retry_at = self.resolved.is_none().then(|| now + SENSOR_RETRY);
            }
        }
        self.resolved.clone()
    }
}

// Only Automatic lists NVIDIA GPUs, because that runs nvidia-smi.
struct SensorList {
    sensors: Vec<SensorInfo>,
    devices: Option<Vec<Vec<OsString>>>,
    nvidia: NvidiaListing,
}

/// A slow NVIDIA probe must not delay already resolved overlay slots.
struct NvidiaListing {
    running: Option<Receiver<Vec<SensorInfo>>>,
    next: Option<Instant>,
    wait: Duration,
}

impl SensorList {
    fn new(sensors: &[SensorInfo]) -> Self {
        Self {
            sensors: sensors.to_vec(),
            devices: None,
            nvidia: NvidiaListing {
                running: None,
                next: None,
                wait: SENSOR_RETRY,
            },
        }
    }

    fn resolve_with(
        &mut self,
        lookup: &SensorLookup,
        now: Instant,
        stop: &Arc<AtomicBool>,
        devices: impl FnOnce() -> Vec<Vec<OsString>>,
        relist: impl FnOnce(&[SensorInfo]) -> Vec<SensorInfo>,
    ) -> Option<ResolvedSensor> {
        if lookup.reads_list() {
            self.refresh_with(devices(), relist);
        }
        if let SensorLookup::Category(category) = lookup {
            // Waiting for the listing keeps the pick preparation makes, which prefers NVIDIA.
            if may_pick_nvidia(*category)
                && self.refresh_nvidia(now, nvidia_driver_lists_gpus, || {
                    list_nvidia_gpus(Arc::clone(stop))
                })
            {
                return None;
            }
        }
        lookup.resolve(&self.sensors)
    }

    // Relisting only on device changes keeps a missing sensor from rereading every hwmon input.
    fn refresh_with(
        &mut self,
        devices: Vec<Vec<OsString>>,
        relist: impl FnOnce(&[SensorInfo]) -> Vec<SensorInfo>,
    ) {
        if self.devices.as_ref() != Some(&devices) {
            self.sensors = relist(&self.sensors);
            self.devices = Some(devices);
        }
    }

    /// Returns whether a listing is still running.
    fn refresh_nvidia(
        &mut self,
        now: Instant,
        driver_lists_gpus: impl FnOnce() -> bool,
        start: impl FnOnce() -> Option<Receiver<Vec<SensorInfo>>>,
    ) -> bool {
        if let Some(running) = &self.nvidia.running {
            match running.try_recv() {
                Ok(listed) => {
                    // Automatic picks the first GPU listed, and preparation lists NVIDIA before AMD.
                    let at = self
                        .sensors
                        .iter()
                        .position(|sensor| {
                            matches!(sensor.source, SensorSource::AmdGpuUsage { .. })
                        })
                        .unwrap_or(self.sensors.len());
                    let amd_and_after = self.sensors.split_off(at);
                    self.sensors.extend(listed);
                    self.sensors.extend(amd_and_after);
                }
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => {}
            }
            self.nvidia.running = None;
            // Give the current list a chance even when a retry is already due.
            return false;
        }
        let listed = self
            .sensors
            .iter()
            .any(|sensor| matches!(sensor.source, SensorSource::NvidiaGpu { .. }));
        if listed || self.nvidia.next.is_some_and(|next| now < next) || !driver_lists_gpus() {
            return false;
        }
        self.nvidia.next = Some(now + self.nvidia.wait);
        self.nvidia.wait = (self.nvidia.wait * 2).min(NVIDIA_LIST_MAX_WAIT);
        self.nvidia.running = start();
        self.nvidia.running.is_some()
    }
}

fn may_pick_nvidia(category: SensorCategory) -> bool {
    matches!(
        category,
        SensorCategory::GpuTemp
            | SensorCategory::GpuUsage
            | SensorCategory::GpuMemUsage
            | SensorCategory::GpuMemFree
            | SensorCategory::GpuMemTotal
            | SensorCategory::GpuClockCore
            | SensorCategory::GpuClockMemory
    )
}

/// The NVIDIA driver adds a folder here for each GPU it drives.
fn nvidia_driver_lists_gpus() -> bool {
    std::fs::read_dir("/proc/driver/nvidia/gpus").is_ok_and(|mut gpus| gpus.next().is_some())
}

fn list_nvidia_gpus(stop: Arc<AtomicBool>) -> Option<Receiver<Vec<SensorInfo>>> {
    let (sender, receiver) = mpsc::sync_channel(1);
    // Detached; the helper kills its process group on stop or after one second.
    let spawned = std::thread::Builder::new()
        .name("lcd-3d-nvidia".into())
        .spawn(move || {
            let mut sensors = Vec::new();
            gpu::enumerate_nvidia_cancellable(&mut sensors, &stop);
            let _ = sender.send(sensors);
        });
    match spawned {
        Ok(_) => Some(receiver),
        Err(error) => {
            warn!("Cannot list NVIDIA GPUs for a 3D theme: {error}");
            None
        }
    }
}

fn sensor_devices() -> Vec<Vec<OsString>> {
    ["/sys/class/hwmon", "/sys/class/net", "/sys/block"]
        .into_iter()
        .map(|dir| {
            let mut names: Vec<OsString> = std::fs::read_dir(dir)
                .into_iter()
                .flatten()
                .flatten()
                .map(|entry| entry.file_name())
                .collect();
            names.sort_unstable();
            names
        })
        .collect()
}

// NVIDIA GPUs are relisted separately, and AMD GPU names only label sensors.
fn relist(previous: &[SensorInfo]) -> Vec<SensorInfo> {
    relist_with(previous, || {
        let gpu_names = HashMap::new();
        let mut sensors = hwmon::walk_hwmon(&gpu_names);
        gpu::enumerate_amd(&gpu_names, &mut sensors);
        net_disk::enumerate_network(&mut sensors);
        net_disk::enumerate_disk(&mut sensors);
        sensors
    })
}

fn relist_with(
    previous: &[SensorInfo],
    list_devices: impl FnOnce() -> Vec<SensorInfo>,
) -> Vec<SensorInfo> {
    let mut sensors: Vec<SensorInfo> = previous
        .iter()
        .filter(|sensor| {
            !matches!(
                sensor.source,
                SensorSource::Hwmon { .. }
                    | SensorSource::AmdGpuUsage { .. }
                    | SensorSource::NetworkRate { .. }
                    | SensorSource::DiskRate { .. }
            )
        })
        .cloned()
        .collect();
    sensors.extend(list_devices());
    sensors
}

/// How far a readout can shift on each axis before any part of it would leave the panel.
fn shift_range(
    layout: &Theme3dSlotLayout,
    label: (u32, u32),
    unit: (u32, u32),
    value: (u32, u32),
) -> [(i32, i32); 2] {
    let parts = [
        (layout.label_center, label),
        (layout.unit_center, unit),
        (layout.value_center, value),
    ];
    [(0, CANVAS_WIDTH), (1, CANVAS_HEIGHT)].map(|(axis, limit)| {
        let mut spans: Vec<(i32, i32)> = parts
            .iter()
            .map(|(centre, size)| {
                let length = [size.0, size.1][axis] as i32;
                let start = centre[axis] - length / 2;
                (start, start + length)
            })
            .collect();
        if let Some(bar) = &layout.bar {
            spans.push((bar.rect[axis], bar.rect[axis] + bar.rect[axis + 2]));
        }
        let first = spans.iter().map(|span| span.0).min().unwrap_or(0);
        let last = spans.iter().map(|span| span.1).max().unwrap_or(0);
        // Zero stays allowed for themes that already touch an edge.
        ((-first).min(0), (limit as i32 - last).max(0))
    })
}

/// Moves a readout as one piece, stopping at the ends of its range.
fn move_layout(
    layout: &Theme3dSlotLayout,
    position: [i32; 2],
    range: [(i32, i32); 2],
) -> Theme3dSlotLayout {
    let target = landscape_to_panel(position);
    let shift = [0, 1].map(|axis| {
        target[axis]
            .saturating_sub(layout.label_center[axis])
            .clamp(range[axis].0, range[axis].1)
    });
    let moved = |[u, v]: [i32; 2]| [u + shift[0], v + shift[1]];
    let mut layout = layout.clone();
    layout.label_center = moved(layout.label_center);
    layout.unit_center = moved(layout.unit_center);
    layout.value_center = moved(layout.value_center);
    if let Some(bar) = &mut layout.bar {
        let [u, v] = moved([bar.rect[0], bar.rect[1]]);
        bar.rect[0] = u;
        bar.rect[1] = v;
    }
    layout
}

fn sample_value(unit: Theme3dUnit) -> f32 {
    match unit {
        Theme3dUnit::Percent | Theme3dUnit::Celsius => 88.0,
        Theme3dUnit::Rpm => 1500.0,
        Theme3dUnit::Watt => 120.0,
        Theme3dUnit::Volt => 1200.0,
        Theme3dUnit::Ghz => 5000.0,
        Theme3dUnit::Gb => 16.0,
        Theme3dUnit::Speed => 0.5,
    }
}

/// Draws each readout with a sample value, turned upright for the landscape view.
/// They are drawn mid-panel, where no edge can cut them off.
pub fn render_readouts(
    theme_json: &Path,
    settings: &Theme3dSettings,
) -> Result<Vec<ReadoutImage>, MediaError> {
    let manifest = load_manifest(theme_json)
        .map_err(|error| MediaError::InvalidConfig(format!("{error:#}")))?;
    if manifest.slots.is_empty() {
        return Ok(Vec::new());
    }
    let sprites = theme_json
        .parent()
        .unwrap_or_else(|| Path::new(""))
        .join("sprites");
    let digits = DigitSprites::load(&sprites)?;
    let mut canvas = RgbaImage::new(CANVAS_WIDTH, CANVAS_HEIGHT);
    manifest
        .slots
        .iter()
        .enumerate()
        .map(|(index, layout)| {
            let config = settings.slots.get(index);
            let mut slot = Slot::load(&manifest, layout, config, &sprites, Some(&digits))?;
            let middle = slot.label_range.map(|(first, last)| (first + last) / 2);
            slot.layout = move_layout(
                &slot.layout,
                panel_to_landscape(middle),
                [(i32::MIN, i32::MAX); 2],
            );
            canvas.fill(0);
            slot.draw(&mut canvas, Some(sample_value(slot.unit)), &digits);
            slot.readout_image(&canvas)
        })
        .collect()
}

pub struct ReadoutImage {
    pub png: Vec<u8>,
    pub size: [u32; 2],
    /// Label centre measured from the image's top left corner.
    pub anchor: [i32; 2],
    /// Landscape label positions that keep the whole readout on the panel.
    pub min: [i32; 2],
    pub max: [i32; 2],
}

struct Slot {
    metric: String,
    unit: Theme3dUnit,
    layout: Theme3dSlotLayout,
    label_range: [(i32, i32); 2],
    bar_max: f32,
    label: RgbaImage,
    unit_sprite: RgbaImage,
}

impl Slot {
    fn load(
        manifest: &Theme3dManifest,
        layout: &Theme3dSlotLayout,
        config: Option<&Theme3dSlotConfig>,
        sprites: &Path,
        digits: Option<&DigitSprites>,
    ) -> Result<Self, MediaError> {
        let metric = config
            .and_then(|config| config.metric.as_deref())
            .filter(|metric| manifest.labels.iter().any(|label| label == metric))
            .unwrap_or(&layout.metric)
            .to_string();
        // Checked before the metric names a sprite file, so only known names reach the path.
        let unit = metric_unit(&metric).ok_or_else(|| {
            MediaError::InvalidConfig(format!("3D theme metric '{metric}' is not supported"))
        })?;
        let label = load_sprite(&sprites.join("label").join(format!("{metric}.png")))?;
        let unit_sprite =
            load_sprite(&sprites.join("unit").join(format!("{}.png", unit_key(unit))))?;
        let bar_max = match unit {
            Theme3dUnit::Percent | Theme3dUnit::Celsius => None,
            _ => config.and_then(|config| config.bar_max),
        }
        .filter(|max| max.is_finite() && *max > 0.0)
        .unwrap_or_else(|| {
            if layout.bar.is_some() {
                default_bar_max(&metric)
            } else {
                DEFAULT_BAR_MAX
            }
        });
        let range = shift_range(
            layout,
            label.dimensions(),
            unit_sprite.dimensions(),
            digits.map_or((0, 0), |digits| digits.widest_value_size(unit)),
        );
        let label_range = [0, 1].map(|axis| {
            let centre = layout.label_center[axis];
            (centre + range[axis].0, centre + range[axis].1)
        });
        let layout = match config.and_then(|config| config.position) {
            Some(position) => move_layout(layout, position, range),
            None => layout.clone(),
        };
        Ok(Self {
            metric,
            unit,
            layout,
            label_range,
            bar_max,
            label,
            unit_sprite,
        })
    }

    fn draw(&self, canvas: &mut RgbaImage, value: Option<f32>, digits: &DigitSprites) {
        let shown = value.and_then(|value| format_value(self.unit, value));
        if let (Some(bar), Some(shown)) = (&self.layout.bar, &shown) {
            fill_bar(canvas, bar, bar_fraction(shown, self.bar_max));
        }
        draw_centred(canvas, &self.label, self.layout.label_center);
        draw_centred(canvas, &self.unit_sprite, self.layout.unit_center);
        if let Some(shown) = shown {
            digits.draw(canvas, &shown, self.layout.value_center);
        }
    }

    fn readout_image(&self, canvas: &RgbaImage) -> Result<ReadoutImage, MediaError> {
        let mut drawn = canvas
            .enumerate_pixels()
            .filter(|(_, _, pixel)| pixel[3] > 0)
            .map(|(u, v, _)| (u, v));
        let first = drawn.next().ok_or_else(|| {
            MediaError::InvalidConfig(format!("3D theme readout {} is empty", self.metric))
        })?;
        let (left, top, right, bottom) =
            drawn.fold((first.0, first.1, first.0, first.1), |edges, (u, v)| {
                (
                    edges.0.min(u),
                    edges.1.min(v),
                    edges.2.max(u),
                    edges.3.max(v),
                )
            });
        let image = image::imageops::rotate270(
            &image::imageops::crop_imm(canvas, left, top, right - left + 1, bottom - top + 1)
                .to_image(),
        );
        let mut png = Vec::new();
        PngEncoder::new_with_quality(&mut png, CompressionType::Fast, FilterType::Adaptive)
            .write_image(
                image.as_raw(),
                image.width(),
                image.height(),
                ExtendedColorType::Rgba8,
            )?;
        let origin = panel_to_landscape([right as i32, top as i32]);
        let centre = panel_to_landscape(self.layout.label_center);
        let [across, along] = self.label_range;
        Ok(ReadoutImage {
            png,
            size: [image.width(), image.height()],
            anchor: [centre[0] - origin[0], centre[1] - origin[1]],
            min: panel_to_landscape([across.1, along.0]),
            max: panel_to_landscape([across.0, along.1]),
        })
    }
}

pub struct Theme3dAsset {
    id: String,
    video: PathBuf,
    fps: f32,
    hide_ranges: Vec<[u32; 2]>,
    transcode: Option<(
        crate::TemporaryMedia,
        lianli_shared::ipc::MediaEncoderStatus,
    )>,
    slots: Vec<Slot>,
    digits: Option<DigitSprites>,
    sensors: Mutex<Sensors>,
}

struct Sensors {
    list: SensorList,
    slots: Vec<SlotSensor>,
}

impl std::fmt::Debug for Theme3dAsset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Theme3dAsset")
            .field("id", &self.id)
            .field("video", &self.video)
            .field("fps", &self.fps)
            .field(
                "metrics",
                &self
                    .slots
                    .iter()
                    .map(|slot| &slot.metric)
                    .collect::<Vec<_>>(),
            )
            .finish()
    }
}

fn retime_hide_range([start, end]: [u32; 2], source_fps: f32, fps: f32) -> Option<[u32; 2]> {
    use ffmpeg_next::{Rational, Rescale};

    // Parse the decimal -r passed to FFmpeg; widening the f32 breaks half-frame ties differently.
    crate::video::ensure_ffmpeg_initialized();
    let source = Rational::from(source_fps.to_string().parse::<f64>().ok()?).invert();
    let output = Rational(1, fps as i32);
    // The fps filter rounds to the nearest output frame, so map the exclusive end.
    let first = u32::try_from(start.rescale(source, output)).ok()?;
    let after = (i64::from(end) + 1).rescale(source, output);
    let last = u32::try_from(after.checked_sub(1)?).ok()?;
    (first <= last && last != 0).then_some([first, last])
}

impl Theme3dAsset {
    pub fn load(
        theme_json: &Path,
        settings: Option<&Theme3dSettings>,
        all_sensors: &[SensorInfo],
    ) -> Result<Theme3dAsset, MediaError> {
        Self::load_with_sensors(theme_json, settings, || all_sensors)
    }

    pub(crate) fn load_with_sensors<'a>(
        theme_json: &Path,
        settings: Option<&Theme3dSettings>,
        sensors: impl FnOnce() -> &'a [SensorInfo],
    ) -> Result<Theme3dAsset, MediaError> {
        let manifest = load_manifest(theme_json)
            .map_err(|error| MediaError::InvalidConfig(format!("{error:#}")))?;
        if settings.is_some_and(|s| s.theme != manifest.id) {
            return Err(MediaError::InvalidConfig("3D theme id mismatch".into()));
        }
        let dir = theme_json.parent().unwrap_or_else(|| Path::new(""));
        let video = dir.join(&manifest.video);
        if !video.symlink_metadata().is_ok_and(|meta| meta.is_file()) {
            return Err(MediaError::InvalidConfig(format!(
                "3D theme video {} is missing",
                video.display()
            )));
        }
        let sprites = dir.join("sprites");
        let all_sensors = if manifest.slots.is_empty() {
            &[][..]
        } else {
            sensors()
        };
        let now = Instant::now();
        let digits = if manifest.slots.is_empty() {
            None
        } else {
            Some(DigitSprites::load(&sprites)?)
        };
        let (slots, slot_sensors): (Vec<Slot>, Vec<SlotSensor>) = manifest
            .slots
            .iter()
            .enumerate()
            .map(|(index, layout)| {
                let config = settings.and_then(|settings| settings.slots.get(index));
                let slot = Slot::load(&manifest, layout, config, &sprites, digits.as_ref())?;
                let lookup = SensorLookup::for_slot(config, &slot.metric);
                Ok((slot, SlotSensor::new(lookup, all_sensors, now)))
            })
            .collect::<Result<Vec<_>, MediaError>>()?
            .into_iter()
            .unzip();
        let mut hide_ranges = manifest.hide_ranges;
        // The all-zero pair is padding and cannot select the first frame alone.
        hide_ranges.retain(|pair| !slots.is_empty() && *pair != [0, 0]);
        Ok(Self {
            id: manifest.id,
            video,
            fps: manifest.fps,
            hide_ranges,
            transcode: None,
            slots,
            digits,
            sensors: Mutex::new(Sensors {
                list: SensorList::new(all_sensors),
                slots: slot_sensors,
            }),
        })
    }

    pub fn video_path(&self) -> &Path {
        &self.video
    }

    pub(crate) fn limit_fps(
        &mut self,
        max_fps: f32,
        screen: &lianli_shared::screen::ScreenInfo,
        control: &crate::PreparationControl,
    ) -> Result<(), MediaError> {
        if max_fps.min(screen.max_fps as f32) >= self.fps {
            return Ok(());
        }
        let target = crate::video::h264::frame_rate(max_fps, screen) as f32;
        if target >= self.fps {
            return Ok(());
        }
        // Lowering only the panel rate would slow the clip, so re-encode the raw stream.
        let (path, temp, fps, encoder) = crate::video::h264::encode_file(
            &self.video,
            target,
            0.0,
            &Default::default(),
            screen,
            control,
            Some(self.fps),
        )?;
        self.transcode = Some((temp, encoder));
        self.video = path;
        self.hide_ranges = self
            .hide_ranges
            .iter()
            .filter_map(|&range| retime_hide_range(range, self.fps, fps))
            .collect();
        self.fps = fps;
        Ok(())
    }

    pub fn encoder_status(&self) -> Option<lianli_shared::ipc::MediaEncoderStatus> {
        self.transcode.as_ref().map(|(_, encoder)| encoder.clone())
    }

    pub fn fps(&self) -> f32 {
        self.fps
    }

    pub fn hide_ranges(&self) -> &[[u32; 2]] {
        &self.hide_ranges
    }

    pub fn has_overlay(&self) -> bool {
        !self.slots.is_empty()
    }

    pub fn read_values(&self) -> Vec<Option<f32>> {
        self.read_values_cancellable(&Arc::default())
    }

    pub fn read_values_cancellable(&self, stop: &Arc<AtomicBool>) -> Vec<Option<f32>> {
        let now = Instant::now();
        self.read_values_at(now, |list, lookup| {
            list.resolve_with(lookup, now, stop, sensor_devices, relist)
        })
    }

    fn read_values_at(
        &self,
        now: Instant,
        mut resolve: impl FnMut(&mut SensorList, &SensorLookup) -> Option<ResolvedSensor>,
    ) -> Vec<Option<f32>> {
        // Released before reading, because a command sensor runs a process.
        let resolved: Vec<Option<ResolvedSensor>> = {
            let mut sensors = self.sensors.lock();
            let Sensors { list, slots } = &mut *sensors;
            self.slots
                .iter()
                .zip(slots.iter_mut())
                .map(|(slot, sensor)| {
                    let retrying = sensor.retry_at.is_some();
                    let current = sensor.current(now, |lookup| resolve(list, lookup));
                    if retrying && current.is_some() {
                        debug!(
                            "3D theme '{}' found the sensor for {}",
                            self.id, slot.metric
                        );
                    }
                    current
                })
                .collect()
        };
        resolved
            .iter()
            .enumerate()
            .map(|(index, sensor)| {
                let sensor = sensor.as_ref()?;
                let reading = read_sensor_value(sensor);
                if let (Err(_), ResolvedSensor::SysfsFile { path, .. }) = (&reading, sensor) {
                    if matches!(path.try_exists(), Ok(false)) {
                        let mut sensors = self.sensors.lock();
                        let slot = &mut sensors.slots[index];
                        if matches!(&slot.resolved, Some(ResolvedSensor::SysfsFile { path: current, .. }) if path == current) {
                            slot.resolved = None;
                            slot.retry_at = Some(now + SENSOR_RETRY);
                            sensors.list.devices = None;
                        }
                    }
                }
                reading.ok().filter(|value| value.is_finite())
            })
            .collect()
    }

    pub fn render_overlay(&self, values: &[Option<f32>]) -> Result<Vec<u8>, MediaError> {
        let mut png = Vec::new();
        self.render_overlay_into(values, &mut OverlayCanvas::default(), &mut png)?;
        Ok(png)
    }

    pub fn render_overlay_into(
        &self,
        values: &[Option<f32>],
        canvas: &mut OverlayCanvas,
        png: &mut Vec<u8>,
    ) -> Result<(), MediaError> {
        let canvas = &mut canvas.0;
        canvas.fill(0);
        if let Some(digits) = &self.digits {
            for (index, slot) in self.slots.iter().enumerate() {
                slot.draw(canvas, values.get(index).copied().flatten(), digits);
            }
        }
        png.clear();
        PngEncoder::new_with_quality(&mut *png, CompressionType::Fast, FilterType::Adaptive)
            .write_image(
                canvas.as_raw(),
                CANVAS_WIDTH,
                CANVAS_HEIGHT,
                ExtendedColorType::Rgba8,
            )?;
        Ok(())
    }
}

pub struct OverlayCanvas(RgbaImage);

impl Default for OverlayCanvas {
    fn default() -> Self {
        Self(RgbaImage::new(CANVAS_WIDTH, CANVAS_HEIGHT))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lianli_shared::config::LcdConfig;
    use lianli_shared::screen::ScreenInfo;

    // (capture-relative layer file, theme id, value read in the image)
    const GOLDENS: &[(&str, &str, f32)] = &[
        (
            "hs2-lcd-20261208-150442.decoded/layers/0001_png_d7a0ae2542.png",
            "3D9tech",
            58.0,
        ),
        (
            "hs2-lcd-20261208-152211.decoded/layers/0047_png_adc506f108.png",
            "3D7case",
            71.0,
        ),
        (
            "hs2-lcd-20261208-152211.decoded/layers/0053_png_72025c5ccc.png",
            "3D8space",
            71.0,
        ),
    ];

    const MANIFEST: &str = r#"{"version":1,"id":"t","name":"t","fps":25.0,"video":"video.h264",
      "video_mp4":"video.mp4","preview":"preview.jpg","labels":[],"units":[],"slots":[]}"#;

    fn data_dir(var: &str) -> PathBuf {
        let dir = std::env::var_os(var)
            .map(PathBuf::from)
            .unwrap_or_else(|| panic!("set {var}"));
        assert!(dir.is_dir(), "{} is missing (set {var})", dir.display());
        dir
    }

    fn themes_dir() -> PathBuf {
        data_dir("HS2_3D_THEMES_DIR")
    }

    fn captures_dir() -> PathBuf {
        data_dir("HS2_REFERENCE_CAPTURES_DIR")
    }

    fn render(asset: &Theme3dAsset, values: &[Option<f32>]) -> image::RgbaImage {
        let png = asset.render_overlay(values).unwrap();
        let image = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(image.dimensions(), (1080, 2288));
        image
    }

    fn opaque_in(image: &image::RgbaImage, x: (i32, i32), y: (i32, i32)) -> usize {
        let mut count = 0;
        for py in y.0.max(0)..y.1.min(image.height() as i32) {
            for px in x.0.max(0)..x.1.min(image.width() as i32) {
                if image.get_pixel(px as u32, py as u32)[3] > 16 {
                    count += 1;
                }
            }
        }
        count
    }

    fn sprite_box(theme: &Path, sprite: &str, centre: [i32; 2]) -> ((i32, i32), (i32, i32)) {
        let (w, h) = image::image_dimensions(theme.join("sprites").join(sprite)).unwrap();
        let (w, h) = (w as i32, h as i32);
        (
            (centre[0] - w / 2, centre[0] - w / 2 + w),
            (centre[1] - h / 2, centre[1] - h / 2 + h),
        )
    }

    fn pixels_differ(a: &image::Rgba<u8>, b: &image::Rgba<u8>) -> bool {
        if a[3].abs_diff(b[3]) > 16 {
            return true;
        }
        a[3] > 64 && b[3] > 64 && (0..3).any(|c| a[c].abs_diff(b[c]) > 24)
    }

    #[test]
    fn values_are_formatted_like_the_theme_firmware_expects() {
        let f = |unit, value| format_value(unit, value);
        let cases = [
            (Theme3dUnit::Percent, 57.6, "58"),
            (Theme3dUnit::Celsius, 64.5, "65"),
            (Theme3dUnit::Celsius, -3.0, "0"),
            (Theme3dUnit::Rpm, 1234.4, "1234"),
            (Theme3dUnit::Watt, 87.2, "87"),
            (Theme3dUnit::Ghz, 4850.0, "5"),
            (Theme3dUnit::Ghz, 4400.0, "4"),
            (Theme3dUnit::Gb, 12.6, "13"),
            (Theme3dUnit::Volt, 1240.0, "1.2"),
            (Theme3dUnit::Volt, 1250.0, "1.3"),
            (Theme3dUnit::Volt, -5.0, "0.0"),
            (Theme3dUnit::Speed, 0.001024, "1"),
            (Theme3dUnit::Speed, 0.4567, "446"),
            (Theme3dUnit::Speed, 12.34, "12051"),
        ];
        for (unit, value, text) in cases {
            assert_eq!(f(unit, value).as_deref(), Some(text), "{unit:?} {value}");
        }
        assert_eq!(f(Theme3dUnit::Rpm, f32::NAN), None);
        assert_eq!(unit_key(Theme3dUnit::Speed), "KB-S");
    }

    #[test]
    fn digit_sprites_are_chosen_by_text_length_including_the_point() {
        for (text, set) in [
            ("0", DigitSet::Three),
            ("100", DigitSet::Three),
            ("1.2", DigitSet::Three),
            ("12.3", DigitSet::Four),
            ("1200", DigitSet::Four),
            ("12051", DigitSet::Four),
        ] {
            assert_eq!(digit_set_for(text), set, "{text}");
        }
    }

    #[test]
    fn bar_fraction_reads_the_shown_value_against_its_maximum() {
        assert_eq!(bar_fraction("55", 110.0), 0.5);
        assert_eq!(bar_fraction("5", 5.0), 1.0);
        assert_eq!(bar_fraction("12051", 100.0), 1.0);
        assert_eq!(bar_fraction("1.2", 2.4), 0.5);
        assert_eq!(default_bar_max("CPUTEMP"), 110.0);
        assert_eq!(default_bar_max("GPUTEMP"), 100.0);
        assert_eq!(default_bar_max("CPUFAN"), 100.0);
        assert!(default_bar_max("RAM_GB") > 0.0);
    }

    fn bar(from_end: bool, invert: bool, gradient: bool) -> Theme3dBar {
        Theme3dBar {
            rect: [0, 0, 1, 10],
            from: [0, 0, 0],
            to: [90, 90, 90],
            gradient,
            from_end,
            invert,
        }
    }

    fn filled_rows(canvas: &RgbaImage) -> Vec<u32> {
        (0..10)
            .filter(|&row| canvas.get_pixel(0, row)[3] == 255)
            .collect()
    }

    #[test]
    fn bars_fill_from_their_start_with_a_gradient_over_the_filled_part() {
        let mut canvas = RgbaImage::new(1, 10);
        fill_bar(&mut canvas, &bar(false, false, true), 0.39);
        assert_eq!(filled_rows(&canvas), [0, 1, 2]);
        assert_eq!(canvas.get_pixel(0, 0)[0], 0);
        assert_eq!(canvas.get_pixel(0, 2)[0], 90);

        let mut canvas = RgbaImage::new(1, 10);
        fill_bar(&mut canvas, &bar(true, false, false), 0.3);
        assert_eq!(filled_rows(&canvas), [7, 8, 9]);
        assert_eq!(canvas.get_pixel(0, 9)[0], 0);

        let mut canvas = RgbaImage::new(1, 10);
        fill_bar(&mut canvas, &bar(false, true, true), 0.75);
        assert_eq!(filled_rows(&canvas), [0, 1]);
    }

    #[test]
    fn the_decimal_point_sits_on_the_baseline_of_the_nine() {
        let glyph = |width, height| RgbaImage::from_pixel(width, height, Rgba([255; 4]));
        let mut three: Vec<RgbaImage> = (0..10).map(|_| glyph(20, 16)).collect();
        three[1] = glyph(10, 16);
        three.push(glyph(6, 8));
        let digits = DigitSprites {
            four: three.clone(),
            three,
        };
        let columns = |text: &str| -> Vec<u32> {
            let mut canvas = RgbaImage::new(100, 100);
            digits.draw(&mut canvas, text, [50, 50]);
            (0..100)
                .filter(|&x| canvas.get_pixel(x, 50)[3] == 255)
                .collect()
        };
        assert_eq!(columns("9"), (40..60).collect::<Vec<_>>());
        assert_eq!(columns("1"), (50..60).collect::<Vec<_>>());
        assert_eq!(columns("."), (40..46).collect::<Vec<_>>());
    }

    #[test]
    fn a_fractional_native_rate_under_the_cap_plays_without_transcoding() {
        let mut asset = asset_with_lookups(Vec::new(), Instant::now());
        asset.fps = 25.6;
        let curve = ScreenInfo::HYDROSHIFT2_OLED_CURVE;
        asset
            .limit_fps(30.0, &curve, &crate::PreparationControl::new(false))
            .unwrap();
        assert!(asset.encoder_status().is_none());
        assert_eq!(asset.fps(), 25.6);
        assert_eq!(asset.video_path(), Path::new(""));
    }

    #[test]
    #[ignore = "set HS2_3D_THEMES_DIR to an imported theme library and HS2_REFERENCE_CAPTURES_DIR to reference overlay captures"]
    fn overlay_matches_reference_captures() {
        let (themes, captures) = (themes_dir(), captures_dir());
        for (file, theme, value) in GOLDENS {
            let golden_path = captures.join(file);
            assert!(
                golden_path.is_file(),
                "{} is missing",
                golden_path.display()
            );
            let asset =
                Theme3dAsset::load(&themes.join(theme).join("theme.json"), None, &[]).unwrap();
            let rendered = render(&asset, &[Some(*value)]);
            let golden = image::open(&golden_path).unwrap().to_rgba8();
            assert_eq!(golden.dimensions(), rendered.dimensions(), "{theme}");
            let differing = rendered
                .pixels()
                .zip(golden.pixels())
                .filter(|(a, b)| pixels_differ(a, b))
                .count();
            let percent = differing as f64 * 100.0 / (rendered.width() * rendered.height()) as f64;
            eprintln!("{theme} {value}: {differing} pixels differ ({percent:.4}%)");
            assert!(
                percent <= 0.5,
                "{theme}: {percent:.3}% of pixels differ from {}",
                golden_path.display()
            );
        }
    }

    #[test]
    #[ignore = "set HS2_3D_THEMES_DIR to an imported theme library"]
    fn missing_value_draws_label_and_unit_only() {
        let theme = themes_dir().join("3D9tech");
        let manifest = lianli_shared::theme3d::load_manifest(&theme.join("theme.json")).unwrap();
        let slot = &manifest.slots[0];
        let asset = Theme3dAsset::load(&theme.join("theme.json"), None, &[]).unwrap();

        let (dw, dh) = image::image_dimensions(theme.join("sprites/digits3/8.png")).unwrap();
        let digit_x = (
            slot.value_center[0] - dw as i32 / 2,
            slot.value_center[0] + dw as i32 / 2,
        );
        let digit_y = (
            slot.value_center[1] - dh as i32,
            slot.value_center[1] + dh as i32,
        );
        let (label_x, label_y) = sprite_box(&theme, "label/CPULOAD.png", slot.label_center);
        let (unit_x, unit_y) = sprite_box(&theme, "unit/PERCENT.png", slot.unit_center);

        let empty = render(&asset, &[None]);
        assert!(opaque_in(&empty, label_x, label_y) > 0);
        assert!(opaque_in(&empty, unit_x, unit_y) > 0);
        assert_eq!(opaque_in(&empty, digit_x, digit_y), 0);

        let with_value = render(&asset, &[Some(58.0)]);
        assert!(opaque_in(&with_value, digit_x, digit_y) > 0);
    }

    #[test]
    #[ignore = "set HS2_3D_THEMES_DIR to an imported theme library"]
    fn long_values_stay_on_canvas() {
        let theme = themes_dir().join("3D9tech");
        let settings = Theme3dSettings {
            theme: "3D9tech".into(),
            slots: vec![Theme3dSlotConfig {
                metric: Some("CPUFAN".into()),
                source: None,
                bar_max: None,
                position: None,
            }],
        };
        let asset = Theme3dAsset::load(&theme.join("theme.json"), Some(&settings), &[]).unwrap();
        let manifest = lianli_shared::theme3d::load_manifest(&theme.join("theme.json")).unwrap();
        let slot = &manifest.slots[0];
        let (unit_x, unit_y) = sprite_box(&theme, "unit/RPM.png", slot.unit_center);

        let fan = render(&asset, &[Some(12000.0)]);
        assert!(opaque_in(&fan, unit_x, unit_y) > 0);
        let row = slot.value_center[0];
        assert!(opaque_in(&fan, (row - 20, row + 20), (0, 2288)) > 0);

        // Wider than the panel: the run starts at a negative y and must be clipped.
        let huge = render(&asset, &[Some(1.0e11)]);
        assert!(opaque_in(&huge, (row - 20, row + 20), (0, 40)) > 0);
    }

    #[test]
    fn load_reports_missing_video() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("theme.json"), MANIFEST).unwrap();
        let error = Theme3dAsset::load(&dir.path().join("theme.json"), None, &[]).unwrap_err();
        assert!(error.to_string().contains("video.h264"), "{error}");
    }

    fn theme_entry(theme: &str, video: &Path) -> LcdConfig {
        serde_json::from_value(serde_json::json!({
            "index": 0, "type": "video", "path": video, "theme3d": {"theme": theme, "slots": []}
        }))
        .unwrap()
    }

    #[test]
    fn preparation_plays_the_library_theme_wherever_the_video_lives() {
        let library = tempfile::tempdir().unwrap();
        let theme = library.path().join("3D9tech");
        std::fs::create_dir(&theme).unwrap();
        std::fs::write(
            theme.join("theme.json"),
            MANIFEST.replace("\"id\":\"t\"", "\"id\":\"3D9tech\""),
        )
        .unwrap();
        std::fs::write(theme.join("video.h264"), b"").unwrap();
        let copies = tempfile::tempdir().unwrap();
        let copy = copies.path().join("managed-copy.mp4");
        std::fs::write(&copy, b"").unwrap();
        let curve = ScreenInfo::HYDROSHIFT2_OLED_CURVE;
        let prepare = |cfg: &LcdConfig, screen: &ScreenInfo| {
            crate::prepare_theme3d_asset(
                cfg,
                library.path(),
                screen,
                30.0,
                || panic!("slotless theme probed sensors"),
                false,
            )
        };

        match prepare(&theme_entry("3D9tech", &copy), &curve).unwrap() {
            crate::MediaAssetKind::Theme3d { asset } => {
                assert_eq!(asset.video_path(), theme.join("video.h264"))
            }
            other => panic!("{other:?}"),
        }

        let missing = prepare(&theme_entry("3D1Wave", &copy), &curve)
            .unwrap_err()
            .to_string();
        assert!(missing.contains("3D1Wave"), "{missing}");
        assert!(
            missing.contains(&library.path().display().to_string()),
            "{missing}"
        );

        let jpeg = ScreenInfo {
            h264: false,
            ..curve
        };
        let error = prepare(&theme_entry("3D9tech", &copy), &jpeg)
            .unwrap_err()
            .to_string();
        assert!(error.contains("need H.264 streaming"), "{error}");

        let error = prepare(&theme_entry("3D9tech", &copy), &ScreenInfo::WIRELESS_LCD)
            .unwrap_err()
            .to_string();
        assert!(error.contains("HydroShift II OLED Curve"), "{error}");
    }

    #[test]
    fn retiming_skips_dropped_frames_and_handles_the_last_possible_index() {
        let at_15 = |range| retime_hide_range(range, 25.0, 15.0);
        assert_eq!(at_15([150, 308]), Some([90, 184]));
        assert_eq!(at_15([455, 569]), Some([273, 341]));
        assert_eq!(at_15([1, 1]), None);
        assert_eq!(at_15([2, 2]), Some([1, 1]));
        assert_eq!(at_15([0, 1]), None);
        assert_eq!(retime_hide_range([63, 63], 25.6, 15.0), Some([37, 37]));
        assert_eq!(retime_hide_range([0, 0], 25.0, 1.0), None);
        assert_eq!(
            retime_hide_range([3, u32::MAX], 30.0, 15.0),
            Some([2, u32::MAX / 2])
        );
    }

    #[test]
    fn lower_fps_caps_retime_the_stream_and_retain_it_until_the_asset_is_dropped() {
        let library = tempfile::tempdir().unwrap();
        let theme = library.path().join("t");
        std::fs::create_dir(&theme).unwrap();
        let path = theme.join("theme.json");
        let mut manifest: Theme3dManifest = serde_json::from_str(MANIFEST).unwrap();
        manifest.hide_ranges = vec![[0, 0], [1, 1], [2, 4], [150, 308]];
        std::fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        let raw = theme.join("video.h264");
        let managed = theme.join("video.mp4");
        std::fs::write(&managed, b"unused managed copy").unwrap();
        let status = std::process::Command::new("ffmpeg")
            .args([
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc2=size=64x96:rate=25",
                "-frames:v",
                "5",
                "-c:v",
                "libx264",
                "-threads",
                "1",
                "-bf",
                "0",
            ])
            .arg(&raw)
            .status()
            .unwrap();
        assert!(status.success());
        let slotless = Theme3dAsset::load_with_sensors(&path, None, || {
            panic!("slotless theme probed sensors")
        })
        .unwrap();
        assert!(slotless.hide_ranges().is_empty());

        let sprites = theme.join("sprites");
        let sprite = RgbaImage::new(1, 1);
        for folder in ["label", "unit", "digits3", "digits4"] {
            std::fs::create_dir_all(sprites.join(folder)).unwrap();
        }
        sprite.save(sprites.join("label/CPULOAD.png")).unwrap();
        sprite.save(sprites.join("unit/PERCENT.png")).unwrap();
        for folder in ["digits3", "digits4"] {
            for glyph in DIGIT_GLYPHS {
                sprite
                    .save(sprites.join(folder).join(format!("{glyph}.png")))
                    .unwrap();
            }
        }
        manifest.slots.push(Theme3dSlotLayout {
            metric: "CPULOAD".into(),
            label_center: [0, 0],
            value_center: [0, 0],
            unit_center: [0, 0],
            bar: None,
        });
        std::fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        let native = Theme3dAsset::load(&path, None, &[]).unwrap();
        assert_eq!(native.hide_ranges(), &[[1, 1], [2, 4], [150, 308]]);
        let cfg = theme_entry("t", &managed);
        let curve = lianli_shared::screen::ScreenInfo::HYDROSHIFT2_OLED_CURVE;
        let crate::MediaAssetKind::Theme3d { asset } =
            crate::prepare_theme3d_asset(&cfg, library.path(), &curve, 15.0, || &[], false)
                .unwrap()
        else {
            panic!("lost native theme")
        };
        assert_eq!(asset.fps(), 15.0);
        assert_eq!(asset.hide_ranges(), &[[1, 2], [90, 184]]);
        assert!(asset.encoder_status().is_some());
        let encoded = asset.video_path().to_owned();
        assert_ne!(encoded, raw);
        let probe = std::process::Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-count_frames",
                "-show_entries",
                "stream=width,height,nb_read_frames",
                "-of",
                "csv=p=0",
            ])
            .arg(&encoded)
            .output()
            .unwrap();
        assert!(probe.status.success());
        assert_eq!(String::from_utf8_lossy(&probe.stdout).trim(), "1080,2288,3");
        drop(asset);
        assert!(raw.exists());
        assert!(!encoded.exists());
    }

    #[test]
    fn plain_media_preparation_refuses_3d_theme_entries() {
        let dir = tempfile::tempdir().unwrap();
        let video = dir.path().join("video.mp4");
        std::fs::write(&video, b"").unwrap();
        let curve = ScreenInfo::HYDROSHIFT2_OLED_CURVE;
        let cfg = theme_entry("3D9tech", &video);
        let result = crate::prepare_media_asset(&cfg, 30.0, &curve, true, &[], &[], false);
        assert!(
            matches!(result, Err(MediaError::InvalidConfig(_))),
            "{result:?}"
        );
    }

    #[test]
    #[ignore = "set HS2_3D_THEMES_DIR to an imported theme library"]
    fn non_finite_readings_count_as_missing() {
        let theme_json = themes_dir().join("3D9tech/theme.json");
        let reading = |value: f32| {
            let settings = Theme3dSettings {
                theme: "3D9tech".into(),
                slots: vec![Theme3dSlotConfig {
                    metric: None,
                    source: Some(lianli_shared::media::SensorSourceConfig::Constant { value }),
                    bar_max: None,
                    position: None,
                }],
            };
            Theme3dAsset::load(&theme_json, Some(&settings), &[])
                .unwrap()
                .read_values()
        };
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(reading(value), vec![None], "{value}");
        }
        assert_eq!(reading(58.0), vec![Some(58.0)]);
    }

    #[test]
    #[ignore = "set HS2_3D_THEMES_DIR to an imported theme library"]
    fn only_themes_with_slots_have_an_overlay() {
        let themes = themes_dir();
        let load =
            |id: &str| Theme3dAsset::load(&themes.join(id).join("theme.json"), None, &[]).unwrap();
        assert!(!load("3D13").has_overlay());
        assert!(load("3D9tech").has_overlay());
    }

    #[test]
    #[ignore = "set HS2_3D_THEMES_DIR to an imported theme library"]
    fn bar_fill_tracks_value() {
        let theme = themes_dir().join("3D12robotic");
        let manifest = lianli_shared::theme3d::load_manifest(&theme.join("theme.json")).unwrap();
        let bar = manifest.slots[0].bar.clone().unwrap();
        let [x, y, w, h] = bar.rect;
        let asset = Theme3dAsset::load(&theme.join("theme.json"), None, &[]).unwrap();
        let overlay = render(&asset, &[Some(50.0)]);

        let row_filled =
            |row: i32| (x..x + w).all(|col| overlay.get_pixel(col as u32, row as u32)[3] == 255);
        let half = y + h / 2;
        assert!((y..half - 2).all(row_filled), "bar must fill from rect.y");
        assert_eq!(opaque_in(&overlay, (x, x + w), (half + 2, y + h)), 0);
        let top = overlay.get_pixel(x as u32, y as u32);
        assert_eq!([top[0], top[1], top[2]], bar.from);

        let full = render(&asset, &[Some(100.0)]);
        let bottom = full.get_pixel(x as u32, (y + h - 1) as u32);
        assert_eq!(
            [bottom[0], bottom[1], bottom[2], bottom[3]],
            [bar.to[0], bar.to[1], bar.to[2], 255]
        );
    }

    fn asset_with_lookups(lookups: Vec<Option<SensorLookup>>, prepared: Instant) -> Theme3dAsset {
        let layout: Theme3dSlotLayout = serde_json::from_value(serde_json::json!({
            "metric": "CPUTEMP", "label_center": [0, 0], "value_center": [0, 0], "unit_center": [0, 0]
        }))
        .unwrap();
        let slots = lookups
            .iter()
            .map(|_| Slot {
                metric: layout.metric.clone(),
                unit: Theme3dUnit::Celsius,
                layout: layout.clone(),
                label_range: [(0, 0); 2],
                bar_max: DEFAULT_BAR_MAX,
                label: RgbaImage::new(1, 1),
                unit_sprite: RgbaImage::new(1, 1),
            })
            .collect();
        let slot_sensors = lookups
            .into_iter()
            .map(|lookup| SlotSensor::new(lookup, &[], prepared))
            .collect();
        Theme3dAsset {
            id: "t".into(),
            video: PathBuf::new(),
            fps: 25.0,
            hide_ranges: Vec::new(),
            transcode: None,
            slots,
            digits: None,
            sensors: Mutex::new(Sensors {
                list: SensorList::new(&[]),
                slots: slot_sensors,
            }),
        }
    }

    #[test]
    fn a_sensor_missing_at_preparation_is_looked_up_again_every_two_seconds() {
        let prepared = Instant::now();
        // An empty sensor list has no CPU temperature; the second slot has nothing to look up.
        let asset = asset_with_lookups(
            vec![Some(SensorLookup::Category(SensorCategory::CpuTemp)), None],
            prepared,
        );
        let attempts = std::cell::Cell::new(0);
        let read = |millis: u64, available: bool| {
            asset.read_values_at(prepared + Duration::from_millis(millis), |_, lookup| {
                assert!(matches!(
                    lookup,
                    SensorLookup::Category(SensorCategory::CpuTemp)
                ));
                attempts.set(attempts.get() + 1);
                available.then_some(ResolvedSensor::Constant(42.0))
            })
        };

        assert_eq!(read(1_000, false), vec![None, None]);
        assert_eq!(attempts.get(), 0);
        assert_eq!(read(2_000, false), vec![None, None]);
        assert_eq!(attempts.get(), 1);
        assert_eq!(read(3_000, true), vec![None, None]);
        assert_eq!(read(3_900, true), vec![None, None]);
        assert_eq!(attempts.get(), 1);
        assert_eq!(read(4_000, true), vec![Some(42.0), None]);
        assert_eq!(read(10_000, true), vec![Some(42.0), None]);
        assert_eq!(attempts.get(), 2);
    }

    #[test]
    fn a_removed_hwmon_path_is_resolved_again_after_retry() {
        let prepared = Instant::now();
        let asset = asset_with_lookups(
            vec![Some(SensorLookup::Category(SensorCategory::GpuTemp))],
            prepared,
        );
        let root = tempfile::tempdir().unwrap();
        let old = root.path().join("hwmon4");
        let new = root.path().join("hwmon7");
        std::fs::write(&old, "40000").unwrap();
        let read = |secs, sensor: &Path| {
            asset.read_values_at(prepared + Duration::from_secs(secs), |_, _| {
                Some(ResolvedSensor::SysfsFile {
                    path: sensor.to_owned(),
                    divider: 1000,
                })
            })
        };
        assert_eq!(read(2, &old), [Some(40.0)]);
        std::fs::remove_file(old).unwrap();
        std::fs::write(&new, "42000").unwrap();
        assert_eq!(read(3, &new), [None]);
        assert_eq!(read(4, &new), [None]);
        assert_eq!(read(5, &new), [Some(42.0)]);
        std::fs::write(&new, "temporary read error").unwrap();
        assert_eq!(read(6, &new), [None]);
        std::fs::write(&new, "43000").unwrap();
        assert_eq!(read(7, &new), [Some(43.0)]);
    }

    fn movable_layout() -> Theme3dSlotLayout {
        serde_json::from_value(serde_json::json!({
            "metric": "CPUTEMP",
            "label_center": [991, 342], "value_center": [916, 339], "unit_center": [824, 337],
            "bar": {"rect": [780, 300, 10, 90], "from": [0, 0, 0], "to": [1, 1, 1]}
        }))
        .unwrap()
    }

    fn moved_to(layout: &Theme3dSlotLayout, position: [i32; 2]) -> Theme3dSlotLayout {
        let range = shift_range(layout, (30, 140), (24, 20), (60, 120));
        move_layout(layout, position, range)
    }

    #[test]
    fn a_position_moves_every_part_of_a_readout_together() {
        let layout = movable_layout();
        assert_eq!(moved_to(&layout, [342, 88]), layout);

        let moved = moved_to(&layout, [1942, 188]);
        assert_eq!(moved.label_center, [891, 1942]);
        assert_eq!(moved.value_center, [816, 1939]);
        assert_eq!(moved.unit_center, [724, 1937]);
        assert_eq!(moved.bar.unwrap().rect, [680, 1900, 10, 90]);
    }

    #[test]
    fn a_position_never_pushes_a_readout_off_the_panel() {
        let layout = movable_layout();
        let top_left = moved_to(&layout, [i32::MIN, i32::MIN]);
        assert_eq!(top_left.label_center, [1065, 70]);
        let bottom_right = moved_to(&layout, [i32::MAX, i32::MAX]);
        assert_eq!(bottom_right.bar.unwrap().rect[0], 0);
        assert_eq!(bottom_right.label_center[1], 2288 - 70);

        let long_value = move_layout(
            &layout,
            [i32::MIN, i32::MIN],
            shift_range(&layout, (30, 140), (24, 20), (60, 200)),
        );
        assert_eq!(long_value.value_center[1], 100);
        let mut barless = layout.clone();
        barless.bar = None;
        let lowest = moved_to(&barless, [i32::MAX, i32::MAX]);
        assert_eq!(lowest.unit_center[0], 12);

        let mut overhanging = layout;
        overhanging.label_center = [1079, 5];
        let kept = moved_to(&overhanging, [0, 0]);
        assert_eq!(kept, overhanging);
    }

    #[test]
    fn short_and_long_values_stay_on_the_panel() {
        let glyphs = |eight: (u32, u32), nine: (u32, u32), zero: (u32, u32)| {
            let mut sizes = [eight; DIGIT_GLYPHS.len()];
            sizes[9] = nine;
            sizes[0] = zero;
            sizes
                .map(|(width, height)| RgbaImage::from_pixel(width, height, Rgba([255; 4])))
                .to_vec()
        };
        let digits = DigitSprites {
            three: glyphs((20, 40), (200, 70), (260, 90)),
            four: glyphs((50, 60), (50, 60), (50, 70)),
        };
        for (unit, value, text) in [
            (Theme3dUnit::Celsius, 100.0, "100"),
            (Theme3dUnit::Celsius, 99.0, "99"),
            (Theme3dUnit::Volt, 12000.0, "12.0"),
            (Theme3dUnit::Volt, 10000.0, "10.0"),
            (Theme3dUnit::Rpm, 950.0, "950"),
            (Theme3dUnit::Rpm, 12000.0, "12000"),
            (Theme3dUnit::Speed, 200.0, "195313"),
        ] {
            let shown = format_value(unit, value).unwrap();
            assert_eq!(shown, text);
            let range = shift_range(
                &movable_layout(),
                (30, 140),
                (24, 20),
                digits.widest_value_size(unit),
            );
            let drawn_at = |position| {
                let layout = move_layout(&movable_layout(), position, range);
                let mut canvas = RgbaImage::new(CANVAS_WIDTH, CANVAS_HEIGHT);
                digits.draw(&mut canvas, &shown, layout.value_center);
                canvas.pixels().filter(|pixel| pixel[3] > 0).count()
            };
            for corner in [[i32::MIN; 2], [i32::MAX; 2]] {
                assert_eq!(
                    drawn_at(corner),
                    drawn_at([1144, 500]),
                    "{shown} at {corner:?}"
                );
            }
        }
    }

    #[test]
    fn a_readout_image_matches_what_the_panel_draws_at_every_limit() {
        let dir = tempfile::tempdir().unwrap();
        let sprites = dir.path().join("sprites");
        let save = |name: &str, width: u32, height: u32| {
            let path = sprites.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            RgbaImage::from_fn(width, height, |x, y| Rgba([x as u8, y as u8, 9, 255]))
                .save(path)
                .unwrap();
        };
        save("label/CPUTEMP.png", 30, 140);
        save("unit/C.png", 24, 20);
        for set in ["digits3", "digits4"] {
            for glyph in DIGIT_GLYPHS {
                save(&format!("{set}/{glyph}.png"), 60, 40);
            }
        }
        std::fs::write(dir.path().join("video.h264"), "x").unwrap();
        let theme_json = dir.path().join("theme.json");
        let mut manifest: serde_json::Value = serde_json::from_str(MANIFEST).unwrap();
        manifest["labels"] = serde_json::json!(["CPUTEMP"]);
        manifest["slots"] = serde_json::json!([movable_layout()]);
        std::fs::write(&theme_json, manifest.to_string()).unwrap();

        let settings = |position: Option<[i32; 2]>| Theme3dSettings {
            theme: "t".into(),
            slots: vec![Theme3dSlotConfig {
                metric: None,
                source: None,
                bar_max: None,
                position,
            }],
        };
        let readouts = render_readouts(&theme_json, &settings(Some([700, 700]))).unwrap();
        let [readout] = readouts.as_slice() else {
            panic!("expected one readout");
        };
        let shown = image::load_from_memory(&readout.png).unwrap().to_rgba8();
        assert_eq!([shown.width(), shown.height()], readout.size);

        let mut preview_at = |label: i32, value: i32, unit: i32, bar: i32| {
            let slot = &mut manifest["slots"][0];
            slot["label_center"][0] = label.into();
            slot["value_center"][0] = value.into();
            slot["unit_center"][0] = unit.into();
            slot["bar"]["rect"][0] = bar.into();
            let path = dir.path().join("moved.json");
            std::fs::write(&path, manifest.to_string()).unwrap();
            render_readouts(&path, &settings(None)).unwrap().remove(0)
        };
        assert!(
            preview_at(1071, 996, 904, 860).png == readout.png,
            "label cut off"
        );
        // From the value's outer edge at -20 to the label's at 815.
        assert_eq!(preview_at(800, 10, 500, 480).size[1], 835, "value cut off");

        for position in [readout.min, readout.max, [342, 88]] {
            let asset =
                Theme3dAsset::load(&theme_json, Some(&settings(Some(position))), &[]).unwrap();
            let panel = render(&asset, &[Some(sample_value(Theme3dUnit::Celsius))]);
            let landscape = image::imageops::rotate270(&panel);
            let origin = [
                position[0] - readout.anchor[0],
                position[1] - readout.anchor[1],
            ];
            let mut expected = RgbaImage::new(landscape.width(), landscape.height());
            image::imageops::replace(&mut expected, &shown, origin[0].into(), origin[1].into());
            assert!(landscape == expected, "differs at {position:?}");
        }
    }

    #[test]
    fn a_picked_sensor_is_looked_up_as_picked_and_automatic_by_category() {
        let picked = Theme3dSlotConfig {
            metric: None,
            source: Some(SensorSourceConfig::Constant { value: 1.0 }),
            bar_max: None,
            position: None,
        };
        assert!(matches!(
            SensorLookup::for_slot(Some(&picked), "CPUTEMP"),
            Some(SensorLookup::Source(SensorSourceConfig::Constant { .. }))
        ));
        let automatic = Theme3dSlotConfig {
            source: None,
            ..picked
        };
        assert!(matches!(
            SensorLookup::for_slot(Some(&automatic), "DOWNDSPEED"),
            Some(SensorLookup::Category(SensorCategory::NetworkRx))
        ));
        assert!(matches!(
            SensorLookup::for_slot(None, "CPUTEMP"),
            Some(SensorLookup::Category(SensorCategory::CpuTemp))
        ));
        assert!(SensorLookup::for_slot(Some(&automatic), "CPUFAN").is_none());
    }

    #[test]
    fn sensors_are_listed_again_only_when_devices_change() {
        let mut list = SensorList::new(&[]);
        let relists = std::cell::Cell::new(0);
        let devices = |names: &[&str]| vec![names.iter().map(OsString::from).collect::<Vec<_>>()];
        let relist = |_: &[SensorInfo]| {
            relists.set(relists.get() + 1);
            Vec::new()
        };
        list.refresh_with(devices(&["hwmon0"]), relist);
        list.refresh_with(devices(&["hwmon0"]), relist);
        assert_eq!(relists.get(), 1);
        list.refresh_with(devices(&["hwmon0", "hwmon1"]), relist);
        assert_eq!(relists.get(), 2);
    }

    fn gpu_sensor(source: SensorSource) -> SensorInfo {
        SensorInfo {
            source,
            sensor_name: None,
            display_name: None,
            divider: 1,
            unit: lianli_shared::sensors::Unit::PERCENT,
            current_value: Some(50.0),
        }
    }

    #[test]
    fn an_nvidia_gpu_added_after_preparation_is_listed_off_the_worker_and_picked_first() {
        use lianli_shared::sensors::NvidiaMetric;
        let nvidia = |metric| {
            gpu_sensor(SensorSource::NvidiaGpu {
                gpu_index: 0,
                metric,
            })
        };
        // The AMD GPU stands for a sensor found by listing hwmon and DRM again.
        let mut list = SensorList::new(&[gpu_sensor(SensorSource::AmdGpuUsage { card_index: 1 })]);
        let (sender, receiver) = mpsc::sync_channel(1);
        let mut receiver = Some(receiver);
        let starts = std::cell::Cell::new(0);
        let mut start = || {
            starts.set(starts.get() + 1);
            receiver.take()
        };
        let prepared = Instant::now();
        let at = |seconds| prepared + Duration::from_secs(seconds);

        assert!(!list.refresh_nvidia(at(2), || false, &mut start));
        assert_eq!(starts.get(), 0);
        assert!(list.refresh_nvidia(at(4), || true, &mut start));
        assert!(list.refresh_nvidia(at(6), || true, &mut start));
        assert_eq!(starts.get(), 1);

        sender
            .send(vec![
                nvidia(NvidiaMetric::Usage),
                nvidia(NvidiaMetric::ClockCore),
            ])
            .unwrap();
        assert!(!list.refresh_nvidia(at(8), || true, &mut start));
        let pick = |category| SensorLookup::Category(category).resolve(&list.sensors);
        let usage = pick(SensorCategory::GpuUsage);
        assert!(
            matches!(
                usage,
                Some(ResolvedSensor::NvidiaGpu {
                    index: 0,
                    metric: NvidiaMetric::Usage
                })
            ),
            "{usage:?}"
        );
        assert!(matches!(
            pick(SensorCategory::GpuClockCore),
            Some(ResolvedSensor::NvidiaGpu {
                metric: NvidiaMetric::ClockCore,
                ..
            })
        ));
        assert!(!list.refresh_nvidia(at(100), || true, &mut start));
        assert_eq!(starts.get(), 1);
    }

    #[test]
    fn failed_gpu_probe_yields_to_current_list_even_when_retry_is_due() {
        let mut list = SensorList::new(&[]);
        let at = Instant::now();
        let (sender, receiver) = mpsc::sync_channel(1);
        assert!(list.refresh_nvidia(at, || true, || Some(receiver)));
        sender.send(Vec::new()).unwrap();
        assert!(!list.refresh_nvidia(at + SENSOR_RETRY, || true, || panic!("blocked retry")));
    }

    #[test]
    fn nvidia_listings_that_find_no_gpu_wait_twice_as_long_each_time() {
        let mut list = SensorList::new(&[]);
        let starts = std::cell::Cell::new(0);
        let start = || {
            starts.set(starts.get() + 1);
            let (sender, receiver) = mpsc::sync_channel(1);
            sender.send(Vec::new()).unwrap();
            Some(receiver)
        };
        let prepared = Instant::now();
        let mut started_at = Vec::new();
        for second in 0..=200 {
            let before = starts.get();
            list.refresh_nvidia(prepared + Duration::from_secs(second), || true, start);
            if starts.get() > before {
                started_at.push(second);
            }
        }
        assert_eq!(started_at, [0, 2, 6, 14, 30, 62, 126, 190]);
    }

    fn rate_sensor(source: SensorSource) -> SensorInfo {
        SensorInfo {
            source,
            sensor_name: None,
            display_name: None,
            divider: 1_000_000,
            unit: lianli_shared::sensors::Unit::MBps,
            current_value: Some(0.0),
        }
    }

    fn device_names(names: &[&str]) -> Vec<Vec<OsString>> {
        vec![names.iter().map(OsString::from).collect()]
    }

    #[test]
    fn a_picked_rate_sensor_on_an_interface_added_later_reads_with_its_listed_divider() {
        let wlan1 = rate_sensor(SensorSource::NetworkRate {
            iface: "wlan1".into(),
            direction: lianli_shared::sensors::NetDirection::Rx,
        });
        let picked = SensorSourceConfig::NetworkRx {
            iface: "wlan1".into(),
        };
        let prepared = Instant::now();
        let at = |seconds| prepared + Duration::from_secs(seconds);
        // Preparation listed no wlan1, so the divider is not known yet.
        let mut slot = SlotSensor::new(Some(SensorLookup::Source(picked)), &[], prepared);
        let mut list = SensorList::new(&[]);
        let mut retry = |seconds, devices: Vec<Vec<OsString>>, listed: Vec<SensorInfo>| {
            slot.current(at(seconds), |lookup| {
                list.resolve_with(lookup, at(seconds), &Arc::default(), || devices, |_| listed)
            })
        };

        let before = retry(2, device_names(&["lo"]), Vec::new());
        assert!(before.is_none(), "{before:?}");
        let found = retry(4, device_names(&["lo", "wlan1"]), vec![wlan1]);
        assert!(
            matches!(
                found,
                Some(ResolvedSensor::NetworkRate {
                    divider: 1_000_000,
                    ..
                })
            ),
            "{found:?}"
        );
    }

    #[test]
    fn a_picked_rate_sensor_lists_sensors_again_only_when_devices_change() {
        let picked = SensorLookup::Source(SensorSourceConfig::DiskRead {
            device: "sdz".into(),
        });
        let mut list = SensorList::new(&[]);
        let relists = std::cell::Cell::new(0);
        let now = Instant::now();
        let mut resolve = |names: &[&str]| {
            let devices = device_names(names);
            list.resolve_with(
                &picked,
                now,
                &Arc::default(),
                || devices,
                |_| {
                    relists.set(relists.get() + 1);
                    Vec::new()
                },
            )
        };

        resolve(&["sda"]);
        resolve(&["sda"]);
        assert_eq!(relists.get(), 1);
        resolve(&["sda", "sdb"]);
        assert_eq!(relists.get(), 2);
    }

    #[test]
    fn relisting_replaces_the_disks_from_preparation() {
        use lianli_shared::sensors::{DiskDirection, NvidiaMetric};
        let disk = |device: &str| SensorSource::DiskRate {
            device: device.into(),
            direction: DiskDirection::Read,
        };
        // NVIDIA GPUs are not listed again, so their entries stay.
        let nvidia = SensorSource::NvidiaGpu {
            gpu_index: 0,
            metric: NvidiaMetric::Usage,
        };
        let prepared = [
            gpu_sensor(nvidia.clone()),
            rate_sensor(disk("sda")),
            rate_sensor(disk("sdb")),
        ];
        let relisted = relist_with(&prepared, || {
            vec![rate_sensor(disk("sda")), rate_sensor(disk("sdc"))]
        });
        let sources: Vec<SensorSource> = relisted.into_iter().map(|sensor| sensor.source).collect();
        assert_eq!(sources, [nvidia, disk("sda"), disk("sdc")]);
    }

    #[test]
    fn the_device_fingerprint_watches_every_listed_disk() {
        let mut disks = Vec::new();
        net_disk::enumerate_disk(&mut disks);
        let fingerprint = sensor_devices();
        for disk in disks {
            let SensorSource::DiskRate { device, .. } = disk.source else {
                panic!("{:?}", disk.source);
            };
            let device = OsString::from(device);
            assert!(
                fingerprint.iter().any(|names| names.contains(&device)),
                "{device:?} is not watched"
            );
        }
    }
}
