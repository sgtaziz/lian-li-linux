//! Rounded-rectangle track of a comet gauge, measured by arc length.

use std::f32::consts::{FRAC_PI_2, TAU};

/// The centre line of the track runs around the widget box, inset by half the
/// thickness. Positions are arc lengths from the start, in the sweep's
/// direction; angles follow `RadialGauge` (0° right, positive clockwise).
#[derive(Clone, Debug)]
pub(in super::super::super) struct Track {
    cx: f32,
    cy: f32,
    /// Half extents of the straight parts (centre line minus the corner radius).
    sx: f32,
    sy: f32,
    radius: f32,
    half_thickness: f32,
    perimeter: f32,
    start: f32,
    direction: f32,
    length: f32,
}

impl Track {
    pub(in super::super::super) fn new(
        width: f32,
        height: f32,
        inset: f32,
        thickness: f32,
        corner_radius: f32,
        start_deg: f32,
        sweep_deg: f32,
    ) -> Self {
        let half_thickness = thickness / 2.0;
        let a = (width / 2.0 - inset - half_thickness).max(0.0);
        let b = (height / 2.0 - inset - half_thickness).max(0.0);
        let radius = (corner_radius - half_thickness).clamp(0.0, a.min(b));
        let mut track = Self {
            cx: width / 2.0,
            cy: height / 2.0,
            sx: a - radius,
            sy: b - radius,
            radius,
            half_thickness,
            perimeter: 0.0,
            start: 0.0,
            direction: if sweep_deg < 0.0 { -1.0 } else { 1.0 },
            length: 0.0,
        };
        track.perimeter = 4.0 * (track.sx + track.sy) + TAU * radius;
        track.start = track.perimeter_at_angle(start_deg.to_radians());
        track.length = if sweep_deg.abs() >= 360.0 {
            track.perimeter
        } else {
            let end = track.perimeter_at_angle((start_deg + sweep_deg).to_radians());
            (track.direction * (end - track.start)).rem_euclid(track.perimeter)
        };
        track
    }

    pub(in super::super::super) fn length(&self) -> f32 {
        self.length
    }

    pub(in super::super::super) fn half_thickness(&self) -> f32 {
        self.half_thickness
    }

    /// Widget-local point at arc length `s` from the start.
    #[cfg(test)]
    pub(in super::super::super) fn point_at(&self, s: f32) -> (f32, f32) {
        let u = (self.start + self.direction * s).rem_euclid(self.perimeter.max(f32::EPSILON));
        let (x, y) = self.perimeter_point(u);
        (self.cx + x, self.cy + y)
    }

    /// Arc length from the start of the point on the centre line nearest to
    /// `(x, y)`, and the signed distance to it (positive inside the track).
    /// Points behind the start get negative lengths.
    pub(in super::super::super) fn locate(&self, x: f32, y: f32) -> (f32, f32) {
        let (u, d) = self.nearest(x - self.cx, y - self.cy);
        let raw = (self.direction * (u - self.start)).rem_euclid(self.perimeter.max(f32::EPSILON));
        let gap = self.perimeter - self.length;
        let s = if raw > self.length + gap / 2.0 {
            raw - self.perimeter
        } else {
            raw
        };
        (s, d)
    }

    /// Offsets of the nine pieces of the perimeter, clockwise from the middle
    /// of the right side: right-lower, BR, bottom, BL, left, TL, top, TR, right-upper.
    fn offsets(&self) -> [f32; 9] {
        let (a, b, q) = (self.sx, self.sy, self.radius * FRAC_PI_2);
        [
            0.0,
            b,
            b + q,
            b + q + 2.0 * a,
            b + 2.0 * q + 2.0 * a,
            3.0 * b + 2.0 * q + 2.0 * a,
            3.0 * b + 3.0 * q + 2.0 * a,
            3.0 * b + 3.0 * q + 4.0 * a,
            3.0 * b + 4.0 * q + 4.0 * a,
        ]
    }

    fn perimeter_point(&self, u: f32) -> (f32, f32) {
        let (a, b, r) = (self.sx, self.sy, self.radius);
        let o = self.offsets();
        let corner = |cx: f32, cy: f32, base: f32, t: f32| {
            let angle = base + if r > 0.0 { t / r } else { 0.0 };
            (cx + r * angle.cos(), cy + r * angle.sin())
        };
        if u < o[1] {
            (a + r, u)
        } else if u < o[2] {
            corner(a, b, 0.0, u - o[1])
        } else if u < o[3] {
            (a - (u - o[2]), b + r)
        } else if u < o[4] {
            corner(-a, b, FRAC_PI_2, u - o[3])
        } else if u < o[5] {
            (-a - r, b - (u - o[4]))
        } else if u < o[6] {
            corner(-a, -b, 2.0 * FRAC_PI_2, u - o[5])
        } else if u < o[7] {
            (-a + (u - o[6]), -b - r)
        } else if u < o[8] {
            corner(a, -b, 3.0 * FRAC_PI_2, u - o[7])
        } else {
            (a + r, -b + (u - o[8]))
        }
    }

    /// Perimeter coordinate and signed distance of the nearest centre-line point.
    fn nearest(&self, px: f32, py: f32) -> (f32, f32) {
        let (a, b, r) = (self.sx, self.sy, self.radius);
        let o = self.offsets();
        let (ex, ey) = (a + r, b + r);
        let mut best = (0.0f32, f32::INFINITY);
        let mut consider = |u: f32, distance: f32| {
            if distance < best.1 {
                best = (u, distance);
            }
        };
        if py.abs() <= b {
            if px >= 0.0 {
                consider(
                    if py >= 0.0 { py } else { self.perimeter + py },
                    (ex - px).abs(),
                );
            } else {
                consider(o[4] + (b - py), (ex + px).abs());
            }
        }
        if px.abs() <= a {
            if py >= 0.0 {
                consider(o[2] + (a - px), (ey - py).abs());
            } else {
                consider(o[6] + (px + a), (ey + py).abs());
            }
        }
        let (kx, ky) = (a.copysign(px), b.copysign(py));
        let (vx, vy) = (px - kx, py - ky);
        if vx * px.signum() >= 0.0 && vy * py.signum() >= 0.0 {
            let angle = vy.atan2(vx).rem_euclid(TAU);
            let quadrant = match (px >= 0.0, py >= 0.0) {
                (true, true) => 0,
                (false, true) => 1,
                (false, false) => 2,
                (true, false) => 3,
            };
            let within = (angle - quadrant as f32 * FRAC_PI_2).clamp(0.0, FRAC_PI_2);
            let base = [o[1], o[3], o[5], o[7]][quadrant];
            consider(base + r * within, (vx.hypot(vy) - r).abs());
        }
        let inside = (px.abs() <= ex && py.abs() <= b)
            || (px.abs() <= a && py.abs() <= ey)
            || (px.abs() - a).hypot(py.abs() - b) <= r;
        let (u, distance) = best;
        (u, if inside { distance } else { -distance })
    }

    fn perimeter_at_angle(&self, angle: f32) -> f32 {
        let target = angle.rem_euclid(TAU);
        let (mut lo, mut hi) = (0.0f32, self.perimeter);
        for _ in 0..48 {
            let mid = (lo + hi) / 2.0;
            let (x, y) = self.perimeter_point(mid);
            if y.atan2(x).rem_euclid(TAU) < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32, tolerance: f32) -> bool {
        (a - b).abs() <= tolerance
    }

    fn cpu_track() -> Track {
        Track::new(448.0, 448.0, 0.0, 46.0, 83.0, 135.0, 225.0)
    }

    #[test]
    fn cpu_track_matches_the_prototype_length() {
        assert!(
            close(cpu_track().length(), 940.6, 0.5),
            "{}",
            cpu_track().length()
        );
    }

    #[test]
    fn the_track_starts_at_the_start_angle() {
        let (x, y) = cpu_track().point_at(0.0);
        assert!(close(x, 40.57, 0.1) && close(y, 407.43, 0.1), "({x}, {y})");
    }

    #[test]
    fn sixty_percent_of_the_cpu_track_is_the_top_centre() {
        let track = cpu_track();
        let (x, y) = track.point_at(0.6 * track.length());
        assert!(close(x, 224.0, 0.1) && close(y, 23.0, 0.1), "({x}, {y})");
    }

    #[test]
    fn locating_a_point_returns_its_distance_along_and_inward() {
        let track = cpu_track();
        let (s, d) = track.locate(224.0, 33.0);
        assert!(close(s, 0.6 * track.length(), 0.1), "{s}");
        assert!(close(d, 10.0, 0.01), "{d}");
        let (_, outside) = track.locate(224.0, 13.0);
        assert!(close(outside, -10.0, 0.01), "{outside}");
    }

    #[test]
    fn locate_inverts_point_at_on_sides_and_corners() {
        let track = cpu_track();
        for frac in [0.0, 0.03, 0.2, 0.4, 0.45, 0.8, 0.95, 1.0] {
            let s = frac * track.length();
            let (x, y) = track.point_at(s);
            let (found, d) = track.locate(x, y);
            assert!(
                close(found, s, 0.05) && close(d, 0.0, 0.05),
                "{frac}: {found} {d}"
            );
        }
    }

    #[test]
    fn a_negative_sweep_runs_counter_clockwise() {
        let track = Track::new(448.0, 448.0, 0.0, 24.0, 83.0, 117.85, -102.0);
        let (x0, y0) = track.point_at(0.0);
        let (x1, y1) = track.point_at(10.0);
        assert!(
            x1 > x0 && close(y0, y1, 0.01),
            "({x0}, {y0}) -> ({x1}, {y1})"
        );
        let (behind, _) = track.locate(x0 - 10.0, y0);
        assert!(close(behind, -10.0, 0.05), "{behind}");
    }

    #[test]
    fn a_track_can_cross_zero_degrees() {
        let track = Track::new(448.0, 448.0, 0.0, 24.0, 83.0, 330.0, 60.0);
        let (x, y) = track.point_at(track.length() / 2.0);
        assert!(close(x, 436.0, 0.1) && close(y, 224.0, 0.1), "({x}, {y})");
    }

    #[test]
    fn a_full_sweep_covers_the_whole_perimeter() {
        let track = Track::new(100.0, 60.0, 0.0, 10.0, 0.0, 0.0, 360.0);
        assert!(
            close(track.length(), 2.0 * (90.0 + 50.0), 0.01),
            "{}",
            track.length()
        );
    }
}
