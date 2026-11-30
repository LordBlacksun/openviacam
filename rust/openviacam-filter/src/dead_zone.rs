// Copyright (C) 2026 OpenViacam contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! Tremor dead zone.
//!
//! A hand or head tremor moves the tracked point by a small amount around a
//! fixed place. The dead zone hides this movement.
//!
//! Model: the output point is tied to the input point with a leash of length
//! `radius`.
//!
//! - While the input stays inside the circle (radius `radius`, centre at the
//!   output point), the output does not move. This circle is the anchor area.
//! - When the input leaves the circle, the output moves just enough to keep
//!   the input on the edge of the circle. The output never jumps.
//!
//! This gives hysteresis (also called backlash). The output moves only when
//! the input is outside the circle, and it moves only outward. An input that
//! shakes across the edge cannot make the output flicker: each shake that
//! goes outside moves the output by no more than the shake size, and a shake
//! back inside does not move it at all.
//!
//! A side effect: when the input follows a long path, the output follows with
//! a constant lag of `radius`. When the input stops, the output stops
//! `radius` short of it (or less).
//!
//! The unit of the coordinates is the unit of `radius`. Time is not used.

/// Error for a wrong dead zone parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeadZoneError {
    /// `radius` is not a finite number of zero or more.
    Radius,
}

impl std::fmt::Display for DeadZoneError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Radius => write!(f, "radius must be a finite number of zero or more"),
        }
    }
}

impl std::error::Error for DeadZoneError {}

/// Dead zone for a 2D point.
#[derive(Debug, Clone)]
pub struct DeadZone2D {
    radius: f64,
    /// Output point. `None` until the first sample.
    anchor: Option<(f64, f64)>,
}

impl DeadZone2D {
    /// Make a dead zone. `radius` is the radius of the anchor area, in the
    /// unit of the input. A radius of zero lets every movement pass.
    pub fn new(radius: f64) -> Result<Self, DeadZoneError> {
        if !(radius.is_finite() && radius >= 0.0) {
            return Err(DeadZoneError::Radius);
        }
        Ok(Self {
            radius,
            anchor: None,
        })
    }

    /// Radius of the anchor area.
    pub fn radius(&self) -> f64 {
        self.radius
    }

    /// Change the radius. The output point stays.
    pub fn set_radius(&mut self, radius: f64) -> Result<(), DeadZoneError> {
        if !(radius.is_finite() && radius >= 0.0) {
            return Err(DeadZoneError::Radius);
        }
        self.radius = radius;
        Ok(())
    }

    /// Forget the output point. The next sample passes through unchanged.
    pub fn reset(&mut self) {
        self.anchor = None;
    }

    /// Process one input point. Return the output point.
    ///
    /// The first point passes through unchanged. A point that is not finite
    /// is ignored: the function returns the last output (or `(0.0, 0.0)` if
    /// there is none).
    pub fn filter(&mut self, x: f64, y: f64) -> (f64, f64) {
        if !(x.is_finite() && y.is_finite()) {
            return self.anchor.unwrap_or((0.0, 0.0));
        }
        let Some((ax, ay)) = self.anchor else {
            self.anchor = Some((x, y));
            return (x, y);
        };
        let (dx, dy) = (x - ax, y - ay);
        let dist = dx.hypot(dy);
        if dist <= self.radius {
            return (ax, ay);
        }
        // Move the output towards the input, so that the input is at
        // distance `radius` from the new output. With radius 0 the output
        // is exactly the input.
        let k = self.radius / dist;
        let out = (x - dx * k, y - dy * k);
        self.anchor = Some(out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_radius() {
        assert_eq!(DeadZone2D::new(-1.0).unwrap_err(), DeadZoneError::Radius);
        assert_eq!(
            DeadZone2D::new(f64::NAN).unwrap_err(),
            DeadZoneError::Radius
        );
        let mut d = DeadZone2D::new(1.0).unwrap();
        assert_eq!(d.set_radius(f64::INFINITY), Err(DeadZoneError::Radius));
        assert_eq!(d.radius(), 1.0);
    }

    #[test]
    fn first_point_passes_through() {
        let mut d = DeadZone2D::new(5.0).unwrap();
        assert_eq!(d.filter(10.0, 20.0), (10.0, 20.0));
    }

    #[test]
    fn holds_inside_radius() {
        let mut d = DeadZone2D::new(5.0).unwrap();
        d.filter(100.0, 100.0);
        // Points on a small circle of radius 4.9 around the anchor.
        for i in 0..360 {
            let a = (i as f64).to_radians();
            let out = d.filter(100.0 + 4.9 * a.cos(), 100.0 + 4.9 * a.sin());
            assert_eq!(out, (100.0, 100.0), "step {i}");
        }
    }

    #[test]
    fn edge_is_inside() {
        // Distance equal to the radius is still inside.
        let mut d = DeadZone2D::new(5.0).unwrap();
        d.filter(0.0, 0.0);
        assert_eq!(d.filter(3.0, 4.0), (0.0, 0.0));
    }

    #[test]
    fn follows_outside_radius_without_jump() {
        let mut d = DeadZone2D::new(5.0).unwrap();
        d.filter(0.0, 0.0);
        // Input at (8, 6): distance 10 from the anchor (0, 0).
        // The output keeps the input at distance 5 on the line:
        // output = input - (input - anchor) * 5 / 10 = (4, 3).
        let (x, y) = d.filter(8.0, 6.0);
        assert!((x - 4.0).abs() < 1e-12 && (y - 3.0).abs() < 1e-12);
        // A long straight move on the x axis: output lags by exactly 5.
        let (x, y) = d.filter(100.0, 3.0);
        assert!((x - 95.0).abs() < 1e-9 && (y - 3.0).abs() < 1e-9);
    }

    #[test]
    fn no_flicker_at_the_edge() {
        // The input shakes across the edge. The output must only move in
        // the direction of the push and never move back.
        let mut d = DeadZone2D::new(5.0).unwrap();
        d.filter(0.0, 0.0);
        let mut last_x = 0.0;
        for i in 0..1000 {
            let shake = if i % 2 == 0 { 5.2 } else { 4.8 };
            let (x, y) = d.filter(shake, 0.0);
            assert!(x >= last_x, "output went back at step {i}");
            assert_eq!(y, 0.0);
            last_x = x;
        }
        // The output moved by 0.2 once, not more.
        assert!((last_x - 0.2).abs() < 1e-9, "final {last_x}");
    }

    #[test]
    fn zero_radius_passes_everything() {
        let mut d = DeadZone2D::new(0.0).unwrap();
        for i in 0..20 {
            let p = (i as f64 * 0.37, -(i as f64) * 1.3);
            assert_eq!(d.filter(p.0, p.1), p);
        }
    }

    #[test]
    fn reset_and_bad_input() {
        let mut d = DeadZone2D::new(5.0).unwrap();
        assert_eq!(d.filter(f64::NAN, 1.0), (0.0, 0.0));
        d.filter(1.0, 1.0);
        assert_eq!(d.filter(f64::INFINITY, 1.0), (1.0, 1.0));
        d.reset();
        assert_eq!(d.filter(50.0, 60.0), (50.0, 60.0));
    }
}
