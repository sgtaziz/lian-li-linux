use std::time::{Duration, Instant};

#[derive(Debug)]
pub(super) struct ValueSmoother {
    time_constant: Duration,
    shown: Option<(f64, Instant)>,
}

impl ValueSmoother {
    pub(super) fn new(time_constant: Duration) -> Self {
        Self {
            time_constant,
            shown: None,
        }
    }

    pub(super) fn advance(&mut self, reading: f32, now: Instant) -> f32 {
        let reading = f64::from(reading);
        let shown = match self.shown {
            Some((shown, at)) if reading.is_finite() && !self.time_constant.is_zero() => {
                let elapsed = now.saturating_duration_since(at).as_secs_f64();
                let progress = 1.0 - (-elapsed / self.time_constant.as_secs_f64()).exp();
                shown + (reading - shown) * progress
            }
            _ => reading,
        };
        self.shown = shown.is_finite().then_some((shown, now));
        shown as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ONE_SECOND: Duration = Duration::from_secs(1);

    fn assert_near(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 0.01,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn zero_time_constant_shows_each_reading_immediately() {
        let start = Instant::now();
        let mut smoother = ValueSmoother::new(Duration::ZERO);
        assert_near(smoother.advance(10.0, start), 10.0);
        assert_near(
            smoother.advance(90.0, start + Duration::from_millis(1)),
            90.0,
        );
    }

    #[test]
    fn first_reading_is_shown_without_easing_from_zero() {
        let mut smoother = ValueSmoother::new(ONE_SECOND);
        assert_near(smoother.advance(40.0, Instant::now()), 40.0);
    }

    #[test]
    fn reading_change_covers_63_percent_after_one_time_constant() {
        let start = Instant::now();
        let mut smoother = ValueSmoother::new(ONE_SECOND);
        smoother.advance(40.0, start);
        assert_near(smoother.advance(100.0, start + ONE_SECOND), 77.93);
    }

    #[test]
    fn easing_speed_does_not_depend_on_frame_rate() {
        let start = Instant::now();
        let mut smoother = ValueSmoother::new(ONE_SECOND);
        smoother.advance(40.0, start);
        let mut shown = 0.0;
        for frame in 1..=60 {
            shown = smoother.advance(100.0, start + ONE_SECOND * frame / 60);
        }
        assert_near(shown, 77.93);
    }

    #[test]
    fn eased_value_settles_on_the_reading_without_overshoot() {
        let start = Instant::now();
        let mut smoother = ValueSmoother::new(ONE_SECOND);
        smoother.advance(40.0, start);
        assert_near(smoother.advance(100.0, start + ONE_SECOND * 30), 100.0);
    }

    fn settle_at_60_fps(from: f32, to: f32) -> f32 {
        let start = Instant::now();
        let mut smoother = ValueSmoother::new(Duration::from_secs(10));
        smoother.advance(from, start);
        let mut shown = from;
        for frame in 1..=60 * 600 {
            shown = smoother.advance(to, start + ONE_SECOND * frame / 60);
        }
        shown
    }

    #[test]
    fn repeated_frames_settle_on_the_reading() {
        assert_eq!(settle_at_60_fps(40.0, 100.0), 100.0);
    }

    #[test]
    fn repeated_frames_settle_on_a_small_step() {
        assert_eq!(settle_at_60_fps(40.0, 40.001), 40.001);
    }

    #[test]
    fn reading_after_a_non_finite_one_is_shown_without_easing() {
        let start = Instant::now();
        let mut smoother = ValueSmoother::new(ONE_SECOND);
        smoother.advance(40.0, start);
        assert!(smoother
            .advance(f32::NAN, start + Duration::from_millis(100))
            .is_nan());
        assert_near(
            smoother.advance(70.0, start + Duration::from_millis(200)),
            70.0,
        );
    }
}
