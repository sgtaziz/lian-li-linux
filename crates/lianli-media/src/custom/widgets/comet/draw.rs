//! Paints a comet gauge onto its widget canvas.

use super::track::Track;
use image::RgbaImage;
use lianli_shared::template::GradientStop;

/// Looks of a comet, with lengths already scaled to canvas pixels.
pub(in super::super::super) struct Style<'a> {
    pub tail_length: f32,
    pub stops: &'a [GradientStop],
    pub head_color: [u8; 4],
    pub head_width: f32,
    pub glow_radius: f32,
    pub glow_strength: f32,
    /// Fraction of the scale where the hot zone starts.
    pub zone_start: Option<f32>,
    pub zone_color: [u8; 4],
}

/// Gaussian glows fall below one level of 255 past this many radii, so the
/// pixel map reaches that far and they fade out instead of stopping short.
const GLOW_REACH: f32 = 3.0;

/// Upper bound of a pixel map's memory per canvas pixel.
pub(in super::super::super) const MAP_BYTES_PER_PIXEL: usize = std::mem::size_of::<Sample>();

struct Sample {
    index: u32,
    s: f32,
    d: f32,
    /// Glow beside the band and hot-zone glow at this pixel, before the head
    /// position and the heat scale them.
    glow: f32,
    zone: f32,
}

fn falloff(distance: f32, radius: f32) -> f32 {
    (-(distance / radius).powi(2)).exp()
}

/// How far the hot zone glows inward and outward from the band's outer edge.
fn zone_reach(glow_radius: f32, half: f32) -> f32 {
    glow_radius.max(half / 2.0).max(1.0)
}

/// Arc length, inward distance and glow falloff of every canvas pixel the
/// comet can reach, worked out once per canvas size.
pub(in super::super::super) struct CometMap {
    width: u32,
    height: u32,
    length: f32,
    half: f32,
    samples: Vec<Sample>,
}

impl CometMap {
    pub(in super::super::super) fn build(
        track: &Track,
        width: u32,
        height: u32,
        style: &Style,
    ) -> Self {
        let (length, half) = (track.length(), track.half_thickness());
        let glow_radius = style.glow_radius.max(0.0);
        let zone_reach = zone_reach(glow_radius, half);
        let margin = GLOW_REACH * glow_radius.max(zone_reach) + 1.0;
        let mut samples = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let (s, d) = track.locate(x as f32 + 0.5, y as f32 + 0.5);
                if d.abs() <= half + margin && s >= -margin && s <= length + margin {
                    let gap = (d.abs() - half).max(0.0);
                    samples.push(Sample {
                        index: y * width + x,
                        s,
                        d,
                        glow: if glow_radius > 0.0 {
                            falloff(gap, glow_radius)
                        } else {
                            0.0
                        },
                        zone: falloff(d + half, zone_reach),
                    });
                }
            }
        }
        Self {
            width,
            height,
            length,
            half,
            samples,
        }
    }

    pub(in super::super::super) fn fits(&self, width: u32, height: u32) -> bool {
        self.width == width && self.height == height
    }

    /// Length of the track in canvas pixels.
    pub(in super::super::super) fn length(&self) -> f32 {
        self.length
    }
}

fn unit(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

/// Colour and opacity of the tail at `position` (0 = head, 100 = tail end).
fn stop_at(stops: &[GradientStop], position: f32) -> ([f32; 3], f32) {
    let rgb = |stop: &GradientStop| stop.color.map(f32::from);
    let alpha = |stop: &GradientStop| f32::from(stop.alpha) / 255.0;
    let Some(first) = stops.first() else {
        return ([0.0; 3], 0.0);
    };
    if position <= first.position {
        return (rgb(first), alpha(first));
    }
    for pair in stops.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if position <= b.position {
            let t = unit((position - a.position) / (b.position - a.position).max(f32::EPSILON));
            let (ca, cb) = (rgb(a), rgb(b));
            let mix = [0, 1, 2].map(|k| ca[k] + (cb[k] - ca[k]) * t);
            return (mix, alpha(a) + (alpha(b) - alpha(a)) * t);
        }
    }
    let last = &stops[stops.len() - 1];
    (rgb(last), alpha(last))
}

/// Draws the comet with its head at `frac` of the scale. `heat` (0 to 1) is
/// how strongly the hot zone glows.
pub(in super::super::super) fn draw(
    sub: &mut RgbaImage,
    map: &CometMap,
    frac: f32,
    heat: f32,
    style: &Style,
) {
    let frac = if frac.is_finite() { unit(frac) } else { 0.0 };
    let (length, half) = (map.length, map.half);
    let head_at = frac * length;
    let tail = (style.tail_length / 100.0 * length).max(1.0);
    let head_rgb = [0, 1, 2].map(|k| f32::from(style.head_color[k]));
    let head_alpha = f32::from(style.head_color[3]) / 255.0;
    let zone_rgb = [0, 1, 2].map(|k| f32::from(style.zone_color[k]));
    let zone_from = style.zone_start.map(|z| unit(z) * length);
    let lead_reach = GLOW_REACH * style.glow_radius;
    let lead_rgb = stop_at(style.stops, 0.0).0;
    let buf: &mut [u8] = sub.as_mut();

    for sample in &map.samples {
        let (s, d) = (sample.s, sample.d);
        let band = unit(half - d.abs() + 0.5) * unit(s + 0.5) * unit(length - s + 0.5);
        let u = (head_at - s) / tail;
        let mut rgb = [0.0f32; 3];
        let mut alpha = 0.0f32;

        if band > 0.0 {
            if (0.0..=1.0).contains(&u) {
                let (color, a) = stop_at(style.stops, u * 100.0);
                let outer = unit((1.0 - d / half) / 2.0);
                let a = a * (0.8 + 0.2 * outer);
                rgb = color.map(|c| c * a);
                alpha = a;
            }
            if style.head_width > 0.0 {
                let h = unit(style.head_width / 2.0 - (s - head_at).abs() + 0.5) * head_alpha;
                rgb = [0, 1, 2].map(|k| rgb[k] * (1.0 - h) + head_rgb[k] * h);
                alpha = alpha * (1.0 - h) + h;
            }
            rgb = rgb.map(|c| c * band);
            alpha *= band;
        }

        if sample.glow > 0.0 && style.glow_strength > 0.0 {
            let (color, along) = if s <= head_at {
                if u <= 1.0 {
                    stop_at(style.stops, u * 100.0)
                } else {
                    ([0.0; 3], 0.0)
                }
            } else if s - head_at < lead_reach {
                (lead_rgb, falloff(s - head_at, style.glow_radius))
            } else {
                ([0.0; 3], 0.0)
            };
            let g = style.glow_strength * along * sample.glow;
            rgb = [0, 1, 2].map(|k| rgb[k] + color[k] * g);
            alpha += g;
        }

        if let Some(from) = zone_from {
            if heat > 0.0 && s >= from - 0.5 && s <= length + 0.5 {
                let g = unit(heat) * sample.zone;
                rgb = [0, 1, 2].map(|k| rgb[k] + zone_rgb[k] * g);
                alpha += g;
            }
        }

        if alpha <= 0.0 {
            continue;
        }
        let shown = alpha.min(1.0);
        let at = sample.index as usize * 4;
        let px = &mut buf[at..at + 4];
        for k in 0..3 {
            px[k] = (rgb[k] / shown).round().clamp(0.0, 255.0) as u8;
        }
        px[3] = (shown * 255.0).round() as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::custom::widgets::comet::track::Track;
    use lianli_shared::template::default_comet_stops;

    const SIZE: u32 = 480;

    fn track() -> Track {
        Track::new(SIZE as f32, SIZE as f32, 16.0, 46.0, 83.0, 135.0, 225.0)
    }

    fn style(stops: &[GradientStop], glow_radius: f32) -> Style<'_> {
        Style {
            tail_length: 20.0,
            stops,
            head_color: [255, 255, 255, 255],
            head_width: 2.6,
            glow_radius,
            glow_strength: 0.45,
            zone_start: Some(0.9),
            zone_color: [232, 38, 43, 255],
        }
    }

    fn paint(frac: f32, heat: f32, glow_radius: f32) -> (RgbaImage, Track) {
        let track = track();
        let stops = default_comet_stops();
        let style = style(&stops, glow_radius);
        let map = CometMap::build(&track, SIZE, SIZE, &style);
        let mut sub = RgbaImage::new(SIZE, SIZE);
        draw(&mut sub, &map, frac, heat, &style);
        (sub, track)
    }

    fn pixel_at(sub: &RgbaImage, track: &Track, s: f32, inward: f32) -> [u8; 4] {
        let (x, y) = track.point_at(s);
        let (x2, y2) = track.point_at(s + 0.01);
        let (tx, ty) = ((x2 - x) / 0.01, (y2 - y) / 0.01);
        let (nx, ny) = (-ty, tx);
        sub.get_pixel((x + nx * inward) as u32, (y + ny * inward) as u32)
            .0
    }

    #[test]
    fn the_head_is_white_at_the_value() {
        let (sub, track) = paint(0.6, 0.0, 0.0);
        let px = pixel_at(&sub, &track, 0.6 * track.length(), 0.0);
        assert!(px.iter().all(|&c| c > 235), "{px:?}");
    }

    #[test]
    fn the_tail_is_orange_just_behind_the_head() {
        let (sub, track) = paint(0.6, 0.0, 0.0);
        let tail = 0.2 * track.length();
        let [r, g, b, a] = pixel_at(&sub, &track, 0.6 * track.length() - 0.1 * tail, 0.0);
        assert!(r > g && g > b && a > 200, "{:?}", [r, g, b, a]);
    }

    #[test]
    fn nothing_is_drawn_ahead_of_the_head_without_glow() {
        let (sub, track) = paint(0.6, 0.0, 0.0);
        let px = pixel_at(&sub, &track, 0.6 * track.length() + 30.0, 0.0);
        assert_eq!(px[3], 0, "{px:?}");
    }

    #[test]
    fn the_tail_fades_out_at_its_end() {
        let (sub, track) = paint(0.6, 0.0, 0.0);
        let tail = 0.2 * track.length();
        let px = pixel_at(&sub, &track, 0.6 * track.length() - tail + 2.0, 0.0);
        assert!(px[3] < 26, "{px:?}");
    }

    #[test]
    fn glow_spills_just_outside_the_band() {
        let edge = 23.0 + 4.0;
        let (lit, track) = paint(0.6, 0.0, 8.0);
        let s = 0.6 * track.length() - 5.0;
        assert!(pixel_at(&lit, &track, s, -edge)[3] > 0);
        let (dark, _) = paint(0.6, 0.0, 0.0);
        assert_eq!(pixel_at(&dark, &track, s, -edge)[3], 0);
    }

    #[test]
    fn the_red_zone_lights_only_when_hot() {
        let (hot, track) = paint(0.5, 1.0, 6.0);
        let s = 0.95 * track.length();
        let [r, g, b, a] = pixel_at(&hot, &track, s, -22.0);
        assert!(r > 2 * g && r > 2 * b && a > 100, "{:?}", [r, g, b, a]);
        let (cold, _) = paint(0.5, 0.0, 6.0);
        assert_eq!(pixel_at(&cold, &track, s, -22.0)[3], 0);
    }

    #[test]
    fn the_glow_fades_out_before_the_pixel_map_ends() {
        let roomy = Track::new(SIZE as f32, SIZE as f32, 60.0, 46.0, 83.0, 135.0, 225.0);
        let stops = default_comet_stops();
        let style = style(&stops, 6.0);
        let map = CometMap::build(&roomy, SIZE, SIZE, &style);
        let mut sub = RgbaImage::new(SIZE, SIZE);
        draw(&mut sub, &map, 1.0, 1.0, &style);
        let outermost = (0..SIZE)
            .rev()
            .map(|x| sub.get_pixel(x, 200).0[3])
            .find(|&alpha| alpha > 0);
        assert!(outermost.is_some_and(|alpha| alpha <= 3), "{outermost:?}");
    }

    #[test]
    fn values_past_the_scale_stay_on_the_track() {
        let (full, track) = paint(1.7, 0.0, 0.0);
        let end = pixel_at(&full, &track, track.length() - 1.0, 0.0);
        assert!(end.iter().all(|&c| c > 235), "{end:?}");
        let (empty, _) = paint(f32::NAN, 0.0, 0.0);
        assert!(empty.pixels().all(|p| p.0[3] == 0 || p.0[0] > 200));
    }
}
