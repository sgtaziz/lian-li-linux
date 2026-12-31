//! Where the comet's head is shown: an opening sweep, then eased readings.

use crate::sensor::smoothing::ValueSmoother;
use std::f32::consts::TAU;
use std::time::{Duration, Instant};

/// Share of the opening sweep spent rising to the end of the scale, and the
/// point where it starts falling back to the live reading.
const RISE: f32 = 0.55;
const FALL_FROM: f32 = 0.62;
/// How fast the hot zone pulses, in beats per second. Its brightness steps
/// every `PULSE_STEP` seconds, so a lasting hot reading does not redraw the
/// screen on every frame.
const PULSE_HZ: f32 = 1.25;
const PULSE_STEP: f32 = 0.08;

fn unit(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn smoothstep(x: f32) -> f32 {
    let x = unit(x);
    x * x * (3.0 - 2.0 * x)
}

pub(in super::super::super) struct Motion {
    smoother: ValueSmoother,
    intro: Duration,
}

impl Motion {
    pub(in super::super::super) fn new(smoothing: Duration, intro: Duration) -> Self {
        Self {
            smoother: ValueSmoother::new(smoothing),
            intro,
        }
    }

    pub(in super::super::super) fn skip_intro(&mut self) {
        self.intro = Duration::ZERO;
    }

    /// Fraction of the scale to show, given the reading as a fraction of the
    /// scale and the time since the template started.
    pub(in super::super::super) fn advance(
        &mut self,
        reading: f32,
        since_start: Duration,
        now: Instant,
    ) -> f32 {
        let live = unit(self.smoother.advance(unit(reading), now));
        if self.intro.is_zero() || since_start >= self.intro {
            return live;
        }
        let t = since_start.as_secs_f32() / self.intro.as_secs_f32();
        let shown = if t < RISE {
            smoothstep(t / RISE).powf(1.15)
        } else if t < FALL_FROM {
            1.0
        } else {
            1.0 + (live - 1.0) * smoothstep((t - FALL_FROM) / (1.0 - FALL_FROM))
        };
        unit(shown)
    }
}

/// How strongly the hot zone glows (0 to 1) with the head at `shown`.
pub(in super::super::super) fn heat(
    shown: f32,
    zone_start: Option<f32>,
    since_start: Duration,
) -> f32 {
    let Some(zone) = zone_start else {
        return 0.0;
    };
    let depth = unit((shown - zone) / (1.0 - zone).max(f32::EPSILON));
    if depth <= 0.0 {
        return 0.0;
    }
    let beat_time = (since_start.as_secs_f32() / PULSE_STEP).floor() * PULSE_STEP;
    let pulse = 0.8 + 0.2 * (beat_time * TAU * PULSE_HZ).sin();
    depth * pulse
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: fn(u64) -> Duration = Duration::from_millis;

    #[test]
    fn the_opening_sweep_starts_empty_fills_up_then_settles_on_the_reading() {
        let start = Instant::now();
        let mut motion = Motion::new(Duration::ZERO, MS(1000));
        assert!(motion.advance(0.3, MS(0), start) < 0.001);
        assert_eq!(motion.advance(0.3, MS(580), start + MS(580)), 1.0);
        let late = motion.advance(0.3, MS(1000), start + MS(1000));
        assert!((late - 0.3).abs() < 1e-6, "{late}");
        assert_eq!(motion.advance(0.3, MS(5000), start + MS(5000)), 0.3);
    }

    #[test]
    fn without_an_opening_sweep_the_reading_shows_straight_away() {
        let mut motion = Motion::new(Duration::ZERO, Duration::ZERO);
        assert_eq!(motion.advance(0.42, MS(0), Instant::now()), 0.42);
    }

    #[test]
    fn smoothing_eases_toward_a_new_reading() {
        let start = Instant::now();
        let mut motion = Motion::new(MS(1000), Duration::ZERO);
        assert_eq!(motion.advance(0.0, MS(0), start), 0.0);
        let eased = motion.advance(1.0, MS(1000), start + MS(1000));
        assert!((eased - (1.0 - (-1.0f32).exp())).abs() < 1e-4, "{eased}");
    }

    #[test]
    fn readings_outside_the_scale_are_held_at_its_ends() {
        let mut motion = Motion::new(Duration::ZERO, Duration::ZERO);
        assert_eq!(motion.advance(f32::NAN, MS(0), Instant::now()), 0.0);
        assert_eq!(motion.advance(4.0, MS(10), Instant::now()), 1.0);
    }

    #[test]
    fn the_hot_zone_heats_up_only_past_its_start() {
        let warm = heat(0.95, Some(0.9), MS(0));
        assert!((0.4..=0.5).contains(&warm), "{warm}");
        assert_eq!(heat(0.85, Some(0.9), MS(0)), 0.0);
        assert_eq!(heat(1.0, None, MS(0)), 0.0);
    }
}
