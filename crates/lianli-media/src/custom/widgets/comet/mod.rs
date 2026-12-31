//! Comet gauge: a fading tail that runs along a rounded-rectangle track.

pub(in super::super) mod draw;
pub(in super::super) mod motion;
pub(in super::super) mod track;

use super::super::helpers::unit_interval;
use draw::{CometMap, Style};
use image::RgbaImage;
use lianli_shared::template::WidgetKind;
use motion::Motion;
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};
use track::Track;

/// Smallest change worth a new frame: a quarter pixel of head travel, or two
/// levels of hot-zone brightness.
const QUARTER_PIXEL: f32 = 0.25;
const HEAT_STEP: f32 = 1.0 / 128.0;

/// Per-widget state of a comet: its motion, the drawn position and the pixel
/// map of the track, rebuilt when the canvas size changes.
pub(in super::super) struct CometState {
    motion: Motion,
    map: Option<CometMap>,
    shown: f32,
    heat: f32,
    /// Share of the scale that moves the head a quarter pixel; zero until the
    /// track has been laid out.
    step: f32,
}

impl CometState {
    pub(in super::super) fn for_kind(kind: &WidgetKind) -> Option<Self> {
        let WidgetKind::CometGauge {
            intro_ms,
            smoothing_ms,
            ..
        } = kind
        else {
            return None;
        };
        Some(Self {
            motion: Motion::new(
                Duration::from_millis(u64::from(*smoothing_ms)),
                Duration::from_millis(u64::from(*intro_ms)),
            ),
            map: None,
            shown: 0.0,
            heat: 0.0,
            step: 0.0,
        })
    }

    /// Shows the reading straight away, skipping the opening sweep.
    pub(in super::super) fn settle(&mut self) {
        self.motion.skip_intro();
    }

    /// Moves the head toward `reading`; true when the picture changes visibly.
    /// Smaller changes are held back until they add up.
    pub(in super::super) fn advance(
        &mut self,
        kind: &WidgetKind,
        reading: f32,
        since_start: Duration,
        now: Instant,
    ) -> bool {
        let WidgetKind::CometGauge {
            value_min,
            value_max,
            zone_start,
            ..
        } = kind
        else {
            return false;
        };
        let zone = zone_start.map(|z| unit_interval(z, *value_min, *value_max));
        let shown = self.motion.advance(
            unit_interval(reading, *value_min, *value_max),
            since_start,
            now,
        );
        let heat = motion::heat(shown, zone, since_start);
        let moved = shown != self.shown && (shown - self.shown).abs() >= self.step;
        let heated = (heat - self.heat).abs() >= HEAT_STEP || (heat == 0.0) != (self.heat == 0.0);
        if !moved && !heated {
            return false;
        }
        self.shown = shown;
        self.heat = heat;
        true
    }

    pub(in super::super) fn hash_render(&self, h: &mut impl Hasher) {
        ((self.shown * 20_000.0).round() as i32).hash(h);
        ((self.heat * 255.0).round() as i32).hash(h);
    }
}

/// Draws the comet into the widget canvas.
pub(in super::super) fn paint(
    sub: &mut RgbaImage,
    kind: &WidgetKind,
    state: &mut CometState,
    scale: f32,
) {
    let WidgetKind::CometGauge {
        start_angle,
        sweep_angle,
        inset,
        thickness,
        corner_radius,
        tail_length,
        gradient_stops,
        head_color,
        head_width,
        glow_radius,
        glow_strength,
        zone_start,
        zone_color,
        value_min,
        value_max,
        ..
    } = kind
    else {
        return;
    };
    let (w, h) = (sub.width(), sub.height());
    let style = Style {
        tail_length: *tail_length,
        stops: gradient_stops,
        head_color: *head_color,
        head_width: head_width * scale,
        glow_radius: glow_radius * scale,
        glow_strength: *glow_strength,
        zone_start: zone_start.map(|z| unit_interval(z, *value_min, *value_max)),
        zone_color: *zone_color,
    };
    if !state.map.as_ref().is_some_and(|map| map.fits(w, h)) {
        let track = Track::new(
            w as f32,
            h as f32,
            inset * scale,
            thickness * scale,
            corner_radius * scale,
            *start_angle,
            *sweep_angle,
        );
        let map = CometMap::build(&track, w, h, &style);
        state.step = QUARTER_PIXEL / map.length().max(1.0);
        state.map = Some(map);
    }
    let Some(map) = state.map.as_ref() else {
        return;
    };
    draw::draw(sub, map, state.shown, state.heat, &style);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gauge(zone_start: Option<f32>) -> WidgetKind {
        serde_json::from_value(serde_json::json!({
            "type": "comet_gauge",
            "source": {"type": "constant", "value": 0.0},
            "start_angle": 135.0,
            "sweep_angle": 270.0,
            "zone_start": zone_start
        }))
        .unwrap()
    }

    /// A comet that has been painted once, so it knows its track in pixels.
    fn painted(kind: &WidgetKind, reading: f32, now: Instant) -> CometState {
        let mut state = CometState::for_kind(kind).unwrap();
        state.advance(kind, reading, Duration::ZERO, now);
        paint(&mut RgbaImage::new(200, 200), kind, &mut state, 1.0);
        state
    }

    #[test]
    fn moves_under_a_quarter_pixel_do_not_redraw() {
        let (kind, now) = (gauge(None), Instant::now());
        let mut state = painted(&kind, 50.0, now);
        assert!(!state.advance(&kind, 50.02, Duration::ZERO, now));
        assert!(state.advance(&kind, 51.0, Duration::ZERO, now));
    }

    #[test]
    fn a_slow_drift_redraws_once_it_adds_up_to_a_quarter_pixel() {
        let (kind, now) = (gauge(None), Instant::now());
        let mut state = painted(&kind, 50.0, now);
        let redraws = (1..=20)
            .filter(|&i| state.advance(&kind, 50.0 + i as f32 * 0.01, Duration::ZERO, now))
            .count();
        assert!((1..10).contains(&redraws), "{redraws}");
    }

    #[test]
    fn a_steady_reading_in_the_hot_zone_redraws_only_for_the_pulse() {
        let (kind, now) = (gauge(Some(90.0)), Instant::now());
        let mut state = painted(&kind, 95.0, now);
        let redraws = (1..=1000)
            .filter(|&ms| state.advance(&kind, 95.0, Duration::from_millis(ms), now))
            .count();
        assert!((5..=13).contains(&redraws), "{redraws}");
    }
}
