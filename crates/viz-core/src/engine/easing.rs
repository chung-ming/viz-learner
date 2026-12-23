use std::f64::consts::PI;

/// Clamps an interpolation parameter to `[0.0, 1.0]`.
#[must_use]
pub fn clamp01(t: f64) -> f64 {
    t.clamp(0.0, 1.0)
}

/// Linearly interpolates between `start` and `end` at `t` in `[0.0, 1.0]`.
#[must_use]
pub fn lerp(start: f64, end: f64, t: f64) -> f64 {
    let clamped = clamp01(t);
    start + (end - start) * clamped
}

/// Smooth cubic ease-in-out curve mapping `[0.0, 1.0]` to `[0.0, 1.0]`.
#[must_use]
pub fn ease_in_out_cubic(t: f64) -> f64 {
    let x = clamp01(t);
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
    }
}

/// Returns a smooth parabolic/sinusoidal vertical lift peaking at `t = 0.5`.
#[must_use]
pub fn arc_lift(t: f64, peak: f64) -> f64 {
    (clamp01(t) * PI).sin() * peak
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_boundaries_and_midpoint() {
        assert!((ease_in_out_cubic(-0.5) - 0.0).abs() < 1e-9);
        assert!((ease_in_out_cubic(0.0) - 0.0).abs() < 1e-9);
        assert!((ease_in_out_cubic(0.5) - 0.5).abs() < 1e-9);
        assert!((ease_in_out_cubic(1.0) - 1.0).abs() < 1e-9);
        assert!((ease_in_out_cubic(1.5) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn lerp_interpolates_accurately() {
        assert!((lerp(10.0, 50.0, 0.0) - 10.0).abs() < 1e-9);
        assert!((lerp(10.0, 50.0, 0.25) - 20.0).abs() < 1e-9);
        assert!((lerp(10.0, 50.0, 1.0) - 50.0).abs() < 1e-9);
    }

    #[test]
    fn arc_lift_peaks_at_half() {
        assert!(arc_lift(0.0, 18.0).abs() < 1e-9);
        assert!((arc_lift(0.5, 18.0) - 18.0).abs() < 1e-9);
        assert!(arc_lift(1.0, 18.0).abs() < 1e-9);
    }
}
