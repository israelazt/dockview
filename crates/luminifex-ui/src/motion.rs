//! Small pure helpers for motion and colour: smoothing, easing and blending.

use luminifex_domain::theme::Color;

/// Blends two colours; `amount` 0.0 gives `a`, 1.0 gives `b`.
pub fn lerp_color(a: Color, b: Color, amount: f32) -> Color {
    let k = amount.clamp(0.0, 1.0);
    let mix = |x: f32, y: f32| x + (y - x) * k;
    Color {
        r: mix(a.r, b.r),
        g: mix(a.g, b.g),
        b: mix(a.b, b.b),
        a: mix(a.a, b.a),
    }
}

/// Exponential smoothing of `current` towards `target`; snaps when close.
pub fn smooth(current: f32, target: f32, dt: f32, rate: f32) -> f32 {
    let next = current + (target - current) * (1.0 - (-rate * dt).exp());
    if (target - next).abs() < 0.002 {
        target
    } else {
        next
    }
}

/// Moves `current` towards `target` by at most `step`.
pub fn move_toward(current: f32, target: f32, step: f32) -> f32 {
    if current < target {
        (current + step).min(target)
    } else {
        (current - step).max(target)
    }
}

/// Fast start, gentle landing.
pub fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// The CSS curve `cubic-bezier(x1, y1, x2, y2)` at time `t` (0.0 to 1.0): it
/// solves x(s) = t by Newton's method, with bisection when that does not
/// settle, and gives y(s).
pub fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let coordinate = |a: f32, b: f32, s: f32| {
        let u = 1.0 - s;
        3.0 * u * u * s * a + 3.0 * u * s * s * b + s * s * s
    };
    let slope = |a: f32, b: f32, s: f32| {
        let u = 1.0 - s;
        3.0 * u * u * a + 6.0 * u * s * (b - a) + 3.0 * s * s * (1.0 - b)
    };
    let mut s = t;
    for _ in 0..8 {
        let error = coordinate(x1, x2, s) - t;
        if error.abs() < 1e-6 {
            return coordinate(y1, y2, s);
        }
        let d = slope(x1, x2, s);
        if d.abs() < 1e-6 {
            break;
        }
        s -= error / d;
    }
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    s = t;
    for _ in 0..40 {
        let error = coordinate(x1, x2, s) - t;
        if error.abs() < 1e-6 {
            break;
        }
        if error > 0.0 {
            hi = s;
        } else {
            lo = s;
        }
        s = (lo + hi) / 2.0;
    }
    coordinate(y1, y2, s)
}

/// The curve of the design: `cubic-bezier(.2, .9, .2, 1)`.
pub fn arena_curve(t: f32) -> f32 {
    cubic_bezier(0.2, 0.9, 0.2, 1.0, t)
}

/// How far a control is into its hover motion: 0.0 (away) to 1.0 (over). It
/// takes `duration` seconds to go either way. Without animations it jumps.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Hover {
    progress: f32,
}

impl Hover {
    /// Moves `dt` seconds towards over (`hovering`) or away, and returns the
    /// eased amount to draw with.
    pub fn step(&mut self, hovering: bool, dt: f32, duration: f32, animated: bool) -> f32 {
        let target = if hovering { 1.0 } else { 0.0 };
        self.progress = if animated && duration > 0.0 {
            move_toward(self.progress, target, dt / duration)
        } else {
            target
        };
        arena_curve(self.progress)
    }

    /// Whether it is still moving (the interface asks for more frames then).
    pub fn moving(&self, hovering: bool) -> bool {
        self.progress != if hovering { 1.0 } else { 0.0 }
    }
}

#[cfg(test)]
mod arena_tests {
    use super::*;

    #[test]
    fn the_curve_starts_at_zero_and_ends_at_one() {
        assert!(arena_curve(0.0).abs() < 1e-4);
        assert!((arena_curve(1.0) - 1.0).abs() < 1e-4);
    }

    #[test]
    fn the_curve_is_monotonic() {
        let mut last = -1.0;
        for i in 0..=100 {
            let y = arena_curve(i as f32 / 100.0);
            assert!(y >= last - 1e-5, "{i}: {y} < {last}");
            last = y;
        }
    }

    #[test]
    fn the_curve_matches_known_points() {
        // Reference, by plain bisection on x(s) = 0.5 (the plan said 0.9 for
        // this point; the curve gives 0.96).
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        let bez = |a: f64, b: f64, s: f64| {
            3.0 * (1.0 - s).powi(2) * s * a + 3.0 * (1.0 - s) * s * s * b + s.powi(3)
        };
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if bez(0.2, 0.2, mid) < 0.5 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let reference = bez(0.9, 1.0, lo) as f32;
        assert!(
            (arena_curve(0.5) - reference).abs() < 1e-3,
            "{}",
            arena_curve(0.5)
        );
        assert!((reference - 0.9626).abs() < 1e-3, "{reference}");
        // Linear control points give the identity.
        assert!((cubic_bezier(0.0, 0.0, 1.0, 1.0, 0.3) - 0.3).abs() < 1e-3);
    }

    #[test]
    fn a_hover_takes_its_time_and_without_animations_it_jumps() {
        let mut hover = Hover::default();
        let half = hover.step(true, 0.06, 0.12, true);
        assert!(half > 0.0 && half < 1.0);
        assert!(hover.moving(true));
        assert_eq!(hover.step(true, 0.2, 0.12, true), 1.0);
        assert!(!hover.moving(true));
        assert_eq!(hover.step(false, 0.0, 0.12, false), 0.0);
    }
}
