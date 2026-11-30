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

//! The One Euro filter.
//!
//! Source: Casiez, Roussel and Vogel, "1 Euro Filter: A Simple Speed-based
//! Low-pass Filter for Noisy Input in Interactive Systems", CHI 2012.
//!
//! How it works:
//!
//! 1. The filter finds the speed of the signal and smooths that speed.
//! 2. It sets the cutoff frequency: `min_cutoff + beta * |speed|`.
//! 3. It smooths the signal with a low-pass filter at that cutoff.
//!
//! A slow signal gets a low cutoff, so jitter is removed. A fast signal gets a
//! high cutoff, so the lag is small.
//!
//! Time is an input. Each call gets a timestamp in seconds. The filter never
//! reads a clock.

use std::f64::consts::TAU;

/// Error for a wrong filter parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OneEuroError {
    /// `min_cutoff` is not a finite number above zero.
    MinCutoff,
    /// `beta` is not a finite number of zero or more.
    Beta,
    /// `d_cutoff` is not a finite number above zero.
    DCutoff,
}

impl std::fmt::Display for OneEuroError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MinCutoff => write!(f, "min_cutoff must be a finite number above zero"),
            Self::Beta => write!(f, "beta must be a finite number of zero or more"),
            Self::DCutoff => write!(f, "d_cutoff must be a finite number above zero"),
        }
    }
}

impl std::error::Error for OneEuroError {}

/// Parameters of the One Euro filter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OneEuroParams {
    /// Cutoff frequency in hertz when the signal is still. A lower value
    /// removes more jitter but adds more lag. Must be above zero.
    min_cutoff: f64,
    /// Speed coefficient. A higher value opens the filter faster when the
    /// signal moves, so the lag falls. Zero means a fixed cutoff.
    beta: f64,
    /// Cutoff frequency in hertz for the smoothing of the speed. Must be
    /// above zero. The paper uses 1.0.
    d_cutoff: f64,
}

impl OneEuroParams {
    /// Make a parameter set. Return an error if a value is not valid.
    pub fn new(min_cutoff: f64, beta: f64, d_cutoff: f64) -> Result<Self, OneEuroError> {
        if !(min_cutoff.is_finite() && min_cutoff > 0.0) {
            return Err(OneEuroError::MinCutoff);
        }
        if !(beta.is_finite() && beta >= 0.0) {
            return Err(OneEuroError::Beta);
        }
        if !(d_cutoff.is_finite() && d_cutoff > 0.0) {
            return Err(OneEuroError::DCutoff);
        }
        Ok(Self {
            min_cutoff,
            beta,
            d_cutoff,
        })
    }

    /// Cutoff frequency in hertz when the signal is still.
    pub fn min_cutoff(&self) -> f64 {
        self.min_cutoff
    }

    /// Speed coefficient.
    pub fn beta(&self) -> f64 {
        self.beta
    }

    /// Cutoff frequency in hertz for the speed smoothing.
    pub fn d_cutoff(&self) -> f64 {
        self.d_cutoff
    }
}

impl Default for OneEuroParams {
    /// The values of the paper's demo: `min_cutoff` 1.0, `beta` 0.0,
    /// `d_cutoff` 1.0.
    fn default() -> Self {
        Self {
            min_cutoff: 1.0,
            beta: 0.0,
            d_cutoff: 1.0,
        }
    }
}

/// Smoothing factor of a first-order low-pass filter.
///
/// `tau = 1 / (2 * pi * cutoff)` and `alpha = 1 / (1 + tau / dt)`.
fn smoothing_factor(cutoff: f64, dt: f64) -> f64 {
    let tau = 1.0 / (TAU * cutoff);
    1.0 / (1.0 + tau / dt)
}

/// State after the first sample.
#[derive(Debug, Clone, Copy)]
struct State {
    /// Time of the last accepted sample, in seconds.
    t: f64,
    /// Last raw value.
    x_raw: f64,
    /// Last filtered value.
    x_hat: f64,
    /// Last smoothed speed.
    dx_hat: f64,
}

/// One Euro filter for one number.
#[derive(Debug, Clone)]
pub struct OneEuroFilter {
    params: OneEuroParams,
    state: Option<State>,
}

impl OneEuroFilter {
    /// Make a filter. It has no history until the first sample.
    pub fn new(params: OneEuroParams) -> Self {
        Self {
            params,
            state: None,
        }
    }

    /// Parameters in use.
    pub fn params(&self) -> OneEuroParams {
        self.params
    }

    /// Change the parameters. The history stays.
    pub fn set_params(&mut self, params: OneEuroParams) {
        self.params = params;
    }

    /// Forget all history. The next sample passes through unchanged.
    pub fn reset(&mut self) {
        self.state = None;
    }

    /// Filter one sample.
    ///
    /// - `t` is the time of the sample in seconds.
    /// - `x` is the value of the sample.
    ///
    /// The first sample passes through unchanged.
    ///
    /// Two cases do not change the state. The filter returns the last output
    /// (or 0.0 if there is none):
    ///
    /// - the sample or the time is not a finite number;
    /// - the time is not later than the time of the last sample.
    pub fn filter(&mut self, t: f64, x: f64) -> f64 {
        if !(t.is_finite() && x.is_finite()) {
            return self.state.map_or(0.0, |s| s.x_hat);
        }
        let Some(s) = self.state else {
            self.state = Some(State {
                t,
                x_raw: x,
                x_hat: x,
                dx_hat: 0.0,
            });
            return x;
        };
        let dt = t - s.t;
        if dt <= 0.0 {
            return s.x_hat;
        }
        // Speed of the raw signal (as in the paper), then low-pass at d_cutoff.
        let dx = (x - s.x_raw) / dt;
        let a_d = smoothing_factor(self.params.d_cutoff, dt);
        let dx_hat = a_d * dx + (1.0 - a_d) * s.dx_hat;
        // Cutoff grows with the smoothed speed.
        let cutoff = self.params.min_cutoff + self.params.beta * dx_hat.abs();
        let a = smoothing_factor(cutoff, dt);
        let x_hat = a * x + (1.0 - a) * s.x_hat;
        self.state = Some(State {
            t,
            x_raw: x,
            x_hat,
            dx_hat,
        });
        x_hat
    }
}

/// One Euro filter for a 2D point. Each axis has its own filter. Both use the
/// same parameters.
#[derive(Debug, Clone)]
pub struct OneEuroFilter2D {
    x: OneEuroFilter,
    y: OneEuroFilter,
}

impl OneEuroFilter2D {
    /// Make a 2D filter.
    pub fn new(params: OneEuroParams) -> Self {
        Self {
            x: OneEuroFilter::new(params),
            y: OneEuroFilter::new(params),
        }
    }

    /// Change the parameters of both axes.
    pub fn set_params(&mut self, params: OneEuroParams) {
        self.x.set_params(params);
        self.y.set_params(params);
    }

    /// Forget all history.
    pub fn reset(&mut self) {
        self.x.reset();
        self.y.reset();
    }

    /// Filter one point. `t` is in seconds.
    pub fn filter(&mut self, t: f64, x: f64, y: f64) -> (f64, f64) {
        (self.x.filter(t, x), self.y.filter(t, y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Small deterministic random number generator (xorshift64*). Tests
    /// must not use a clock or the system random source.
    struct XorShift(u64);

    impl XorShift {
        fn next_u64(&mut self) -> u64 {
            let mut x = self.0;
            x ^= x >> 12;
            x ^= x << 25;
            x ^= x >> 27;
            self.0 = x;
            x.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }

        /// Uniform number in [-1, 1).
        fn next_signed(&mut self) -> f64 {
            let u = (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64;
            u * 2.0 - 1.0
        }
    }

    fn variance(v: &[f64]) -> f64 {
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        v.iter().map(|a| (a - mean) * (a - mean)).sum::<f64>() / v.len() as f64
    }

    fn params(min_cutoff: f64, beta: f64) -> OneEuroParams {
        OneEuroParams::new(min_cutoff, beta, 1.0).unwrap()
    }

    #[test]
    fn rejects_bad_parameters() {
        assert_eq!(
            OneEuroParams::new(0.0, 0.0, 1.0),
            Err(OneEuroError::MinCutoff)
        );
        assert_eq!(
            OneEuroParams::new(f64::NAN, 0.0, 1.0),
            Err(OneEuroError::MinCutoff)
        );
        assert_eq!(OneEuroParams::new(1.0, -0.1, 1.0), Err(OneEuroError::Beta));
        assert_eq!(
            OneEuroParams::new(1.0, 0.0, 0.0),
            Err(OneEuroError::DCutoff)
        );
        assert!(OneEuroParams::new(1.0, 0.0, 1.0).is_ok());
    }

    #[test]
    fn first_sample_passes_through() {
        let mut f = OneEuroFilter::new(params(1.0, 0.0));
        assert_eq!(f.filter(0.0, 42.5), 42.5);
    }

    #[test]
    fn constant_input_stays_constant() {
        let mut f = OneEuroFilter::new(params(1.0, 0.5));
        for i in 0..200 {
            let y = f.filter(i as f64 / 30.0, 10.0);
            assert!((y - 10.0).abs() < 1e-12, "sample {i}: {y}");
        }
    }

    #[test]
    fn step_settles_to_new_value() {
        let mut f = OneEuroFilter::new(params(1.0, 0.0));
        for i in 0..30 {
            f.filter(i as f64 / 30.0, 0.0);
        }
        let mut y = 0.0;
        // 10 seconds at 30 Hz after the step.
        for i in 30..330 {
            y = f.filter(i as f64 / 30.0, 100.0);
        }
        assert!((y - 100.0).abs() < 0.01, "settled at {y}");
    }

    #[test]
    fn step_moves_up_without_overshoot() {
        let mut f = OneEuroFilter::new(params(1.0, 0.0));
        f.filter(0.0, 0.0);
        let mut last = 0.0;
        for i in 1..200 {
            let y = f.filter(i as f64 / 30.0, 100.0);
            assert!(y >= last && y <= 100.0, "sample {i}: {y}");
            last = y;
        }
    }

    #[test]
    fn noise_is_reduced() {
        // A still signal at 50 with uniform noise of +-2.
        // Input variance is about 4/3. The filter at 30 Hz with a 1 Hz cutoff
        // must give less than one fifth of that.
        let mut rng = XorShift(0x1234_5678_9abc_def1);
        let mut f = OneEuroFilter::new(params(1.0, 0.0));
        let mut input = Vec::new();
        let mut output = Vec::new();
        for i in 0..3000 {
            let x = 50.0 + 2.0 * rng.next_signed();
            let y = f.filter(i as f64 / 30.0, x);
            // Skip the first 100 samples (start-up).
            if i >= 100 {
                input.push(x);
                output.push(y);
            }
        }
        let vi = variance(&input);
        let vo = variance(&output);
        assert!(vo < vi / 5.0, "input {vi}, output {vo}");
    }

    #[test]
    fn slow_movement_has_little_lag() {
        // A ramp of 30 units per second, sampled at 30 Hz. With a high beta
        // the filter follows, and the lag stays below 1 unit at the end.
        let mut f = OneEuroFilter::new(params(1.0, 0.5));
        let mut y = 0.0;
        let mut x = 0.0;
        for i in 0..300 {
            x = 30.0 * (i as f64 / 30.0);
            y = f.filter(i as f64 / 30.0, x);
        }
        assert!(x - y < 1.0, "lag was {}", x - y);
        assert!(y <= x);
    }

    #[test]
    fn beta_reduces_lag() {
        let lag = |beta: f64| {
            let mut f = OneEuroFilter::new(params(1.0, beta));
            let mut last = (0.0, 0.0);
            for i in 0..300 {
                let x = 30.0 * (i as f64 / 30.0);
                last = (x, f.filter(i as f64 / 30.0, x));
            }
            last.0 - last.1
        };
        assert!(lag(0.5) < lag(0.0) / 2.0);
    }

    #[test]
    fn same_or_older_time_does_not_change_state() {
        let mut f = OneEuroFilter::new(params(1.0, 0.0));
        f.filter(1.0, 0.0);
        let a = f.filter(2.0, 10.0);
        assert_eq!(f.filter(2.0, 99.0), a);
        assert_eq!(f.filter(1.5, 99.0), a);
        // The state is the same as before, so the next sample is normal.
        let mut g = OneEuroFilter::new(params(1.0, 0.0));
        g.filter(1.0, 0.0);
        g.filter(2.0, 10.0);
        assert_eq!(f.filter(3.0, 10.0), g.filter(3.0, 10.0));
    }

    #[test]
    fn bad_numbers_are_ignored() {
        let mut f = OneEuroFilter::new(params(1.0, 0.0));
        assert_eq!(f.filter(0.0, f64::NAN), 0.0);
        f.filter(0.0, 5.0);
        assert_eq!(f.filter(1.0, f64::INFINITY), 5.0);
        assert_eq!(f.filter(f64::NAN, 1.0), 5.0);
    }

    #[test]
    fn reset_forgets_history() {
        let mut f = OneEuroFilter::new(params(1.0, 0.0));
        f.filter(0.0, 0.0);
        f.filter(1.0, 10.0);
        f.reset();
        assert_eq!(f.filter(5.0, 77.0), 77.0);
    }

    #[test]
    fn two_axes_are_independent() {
        let mut f2 = OneEuroFilter2D::new(params(1.0, 0.0));
        let mut fx = OneEuroFilter::new(params(1.0, 0.0));
        for i in 0..50 {
            let t = i as f64 / 30.0;
            let (x, _y) = f2.filter(t, (i % 7) as f64, 100.0);
            assert_eq!(x, fx.filter(t, (i % 7) as f64));
        }
    }
}
