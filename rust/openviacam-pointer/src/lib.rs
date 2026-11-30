// Copyright (C) 2026 OpenViacam contributors
//
// Based on pointeraction.cpp and pointeraction.h from Enable Viacam,
// Copyright (C) 2008-2012 and 2008-2011 Cesar Mauri Loba (CREA Software
// Systems), and on mousecontrol.cpp and mousecontrol.h from Enable Viacam,
// Copyright (C) 2008-2014 Cesar Mauri Loba (CREA Software Systems).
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

//! Pointer feel of Enable Viacam, ported to Rust.
//!
//! This crate turns the movement that the tracker reports for one frame into
//! a movement of the pointer in pixels. It has the speed, the acceleration,
//! the smoothness, the easy stop, the working area and the wrap of the
//! original program.
//!
//! The rule for this crate: it must give the same numbers as the C++ code.
//! The C++ behaviour is the reference, also where it looks wrong. Each such
//! place has a comment that starts with `ODD:`.
//!
//! This crate makes no system calls. The caller gives the screen size and the
//! pointer position. The crate returns the movement, and the position jumps
//! (warps) that the caller must send before the movement.
//!
//! Source map (C++ to Rust):
//!
//! | C++ | Rust |
//! |---|---|
//! | `eviacam_roundf` | [`eviacam_roundf`] |
//! | `CPointerAction::GetSpeedFactor` | [`speed_factor`] |
//! | `CPointerAction::SetXSpeed`, `SetYSpeed` | [`PointerFeel::set_x_speed`], [`PointerFeel::set_y_speed`] |
//! | `CPointerAction::SetAcceleration` | [`PointerFeel::set_acceleration`] |
//! | `CPointerAction::SetSmoothness`, `GetSmoothness` | [`PointerFeel::set_smoothness`], [`PointerFeel::smoothness`] |
//! | `CPointerAction::SetEasyStopValue`, `GetEasyStopValue` | [`PointerFeel::set_easy_stop`], [`PointerFeel::easy_stop`] |
//! | `CPointerAction::Set/Get{Top,Left,Right,Bottom}Workspace` | [`workspace_to_percent`], [`percent_to_workspace`], [`PointerFeel::set_workspace`] |
//! | `CPointerAction::InitDefaults` | [`PointerFeel::new`] |
//! | `CPointerAction::ProcessMotion` | [`PointerFeel::process_motion`] |
//! | `CMouseControl::SetRelAcceleration2` | [`PointerFeel::set_rel_acceleration2`] |
//! | `CMouseControl::RecomputeWorkingArea` | [`PointerFeel::working_area`] |
//! | `CMouseControl::MovePointerRel` | [`PointerFeel::move_pointer_rel`] |
//!
//! Not ported here: absolute mode (`MovePointerAbs`), the mouse button
//! commands, the click sounds and the settings file. Dwell click is in the
//! crate `openviacam-dwell`.

/// Size of the acceleration table (`ACCEL_ARRAY_SIZE` in the C++ code).
pub const ACCEL_ARRAY_SIZE: usize = 30;

/// Round a number as the Windows build of Enable Viacam does
/// (`eviacam_roundf` in `mousecontrol.cpp`).
///
/// ODD: an exact `.5` rounds down (towards minus infinity), for both signs.
/// So 0.5 gives 0, 1.5 gives 1, 2.5 gives 2, but -0.5 gives -1, -1.5 gives
/// -2 and -2.5 gives -3. The function is not symmetric around zero.
///
/// ODD: the Linux build of the C++ code uses `roundf` from the C library
/// instead. That function rounds a `.5` away from zero. The two builds
/// differ. This port follows the Windows build.
pub fn eviacam_roundf(x: f32) -> f32 {
    if (x - x.floor()) > 0.5 {
        x.ceil()
    } else {
        x.floor()
    }
}

/// Speed setting (0 to 30) to speed factor (`GetSpeedFactor`).
///
/// The factor is e to the power of `speed / 6`. The C++ code computes it in
/// double precision and then converts the result to float.
pub fn speed_factor(speed: u32) -> f32 {
    std::f64::consts::E.powf(f64::from(speed) / 6.0) as f32
}

/// Smoothness setting (0 to 8) to low-pass filter weight (`SetSmoothness`).
///
/// A setting above 8 is set to 8. The weight is `log10(smoothness + 1)`.
pub fn smoothness_to_weight(smoothness: u32) -> f32 {
    let s = smoothness.min(8);
    ((s as f32) + 1.0).log10()
}

/// Low-pass filter weight to smoothness setting (`GetSmoothness`).
pub fn weight_to_smoothness(weight: f32) -> u32 {
    // C++: (unsigned int) (powf (10.0f, w) + 0.5f) - 1
    // The C++ subtraction is on an unsigned number. A weight below zero
    // cannot happen because the setter keeps the weight in 0..=1.
    ((10.0_f32.powf(weight) + 0.5) as u32).wrapping_sub(1)
}

/// Workspace setting (0 to 50, percent of the half screen that is cut off) to
/// working area fraction (`SetTopWorkspace` and the other three).
///
/// A setting above 50 is set to 50.
pub fn workspace_to_percent(value: u32) -> f32 {
    let v = value.min(50);
    (50 - v) as f32 / 50.0
}

/// Working area fraction to workspace setting (`GetTopWorkspace` and the
/// other three).
pub fn percent_to_workspace(percent: f32) -> u32 {
    ((1.0 - percent) * 50.0 + 0.5) as u32
}

/// Working area of the pointer, in screen pixels (inclusive limits).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkingArea {
    pub min_x: i32,
    pub min_y: i32,
    pub max_x: i32,
    pub max_y: i32,
}

/// Result of one call of [`PointerFeel::move_pointer_rel`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    /// Pointer movement in pixels, horizontal. Positive is right.
    pub dx: i32,
    /// Pointer movement in pixels, vertical. Positive is down.
    pub dy: i32,
    /// Length of the movement: `sqrt(dx * dx + dy * dy)`.
    pub distance: f32,
    warps: [(i32, i32); 4],
    warp_count: usize,
}

impl Motion {
    /// Absolute pointer jumps that the caller must make, in this order,
    /// before it applies the relative movement `dx`, `dy`. Only wrap mode
    /// makes jumps. There are at most four.
    pub fn warps(&self) -> &[(i32, i32)] {
        &self.warps[..self.warp_count]
    }

    fn push_warp(&mut self, x: i32, y: i32) {
        self.warps[self.warp_count] = (x, y);
        self.warp_count += 1;
    }
}

/// State and settings of the pointer feel. This is `CPointerAction` and the
/// relative-motion part of `CMouseControl` in one struct.
#[derive(Debug, Clone)]
pub struct PointerFeel {
    enabled: bool,
    x_speed: u32,
    y_speed: u32,
    acceleration: u32,
    // Settings of the mouse control part.
    screen_width: i32,
    screen_height: i32,
    left_percent: f32,
    right_percent: f32,
    top_percent: f32,
    bottom_percent: f32,
    restricted_working_area: bool,
    wrap_pointer: bool,
    f_dx: f32,
    f_dy: f32,
    min_delta_threshold: f32,
    /// Weight of the old motion in the low-pass filter.
    actual_motion_weight: f32,
    // Filter memory.
    dx_ant: f32,
    dy_ant: f32,
    accel_array: [f32; ACCEL_ARRAY_SIZE],
}

impl PointerFeel {
    /// Make a pointer feel with the default settings of the C++ program
    /// (`CPointerAction::InitDefaults`): speed 10 and 10, acceleration 2,
    /// smoothness 2, easy stop 1, no wrap, no restricted area, workspace 1 on
    /// each side. It starts disabled.
    pub fn new(screen_width: i32, screen_height: i32) -> Self {
        // The C++ constructor of CMouseControl sets these first:
        let mut s = Self {
            enabled: false,
            x_speed: 0,
            y_speed: 0,
            acceleration: 0,
            screen_width,
            screen_height,
            left_percent: 1.0,
            right_percent: 1.0,
            top_percent: 1.0,
            bottom_percent: 1.0,
            restricted_working_area: false,
            wrap_pointer: false,
            f_dx: 1.0,
            f_dy: 1.0,
            min_delta_threshold: 0.0,
            actual_motion_weight: 1.0,
            dx_ant: 0.0,
            dy_ant: 0.0,
            accel_array: [1.0; ACCEL_ARRAY_SIZE],
        };
        // Then CPointerAction::InitDefaults runs:
        s.set_x_speed(10);
        s.set_y_speed(10);
        s.set_acceleration(2);
        s.set_smoothness(2);
        s.set_easy_stop(1);
        s.wrap_pointer = false;
        s.restricted_working_area = false;
        s.set_workspace(1, 1, 1, 1);
        s
    }

    /// True if the pointer feel processes motion.
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Enable or disable motion processing. The filter memory stays.
    pub fn set_enabled(&mut self, value: bool) {
        self.enabled = value;
    }

    /// Tell the new screen size (`OnDisplayChanged`).
    pub fn set_screen_size(&mut self, width: i32, height: i32) {
        self.screen_width = width;
        self.screen_height = height;
    }

    /// Horizontal speed setting.
    pub fn x_speed(&self) -> u32 {
        self.x_speed
    }

    /// Set the horizontal speed. Return false if `value` is above 30.
    ///
    /// ODD: the C++ code does not clamp the value. It ignores a value above
    /// 30 and keeps the old speed. (The test `value >= 0` in the C++ code is
    /// always true for an unsigned number.)
    pub fn set_x_speed(&mut self, value: u32) -> bool {
        if value <= 30 {
            self.x_speed = value;
            self.f_dx = speed_factor(value);
            true
        } else {
            false
        }
    }

    /// Vertical speed setting.
    pub fn y_speed(&self) -> u32 {
        self.y_speed
    }

    /// Set the vertical speed. Same rule as [`Self::set_x_speed`].
    pub fn set_y_speed(&mut self, value: u32) -> bool {
        if value <= 30 {
            self.y_speed = value;
            self.f_dy = speed_factor(value);
            true
        } else {
            false
        }
    }

    /// Acceleration level (0 to 5).
    pub fn acceleration(&self) -> u32 {
        self.acceleration
    }

    /// Set the acceleration level. A level above 5 is set to 5.
    pub fn set_acceleration(&mut self, level: u32) {
        let level = level.min(5);
        match level {
            0 => self.set_rel_acceleration2(9999, 1.0, 9999, 1.0),
            1 => self.set_rel_acceleration2(7, 1.5, 9999, 1.0),
            2 => self.set_rel_acceleration2(7, 2.0, 9999, 1.0),
            3 => self.set_rel_acceleration2(7, 1.5, 14, 2.0),
            4 => self.set_rel_acceleration2(7, 2.0, 14, 1.5),
            _ => self.set_rel_acceleration2(7, 2.0, 14, 2.0),
        }
        self.acceleration = level;
    }

    /// Fill the acceleration table (`CMouseControl::SetRelAcceleration2`).
    ///
    /// The table has 30 entries. It is indexed by the length of the motion
    /// in pixels. Entries below `delta0` are 1. Entries from `delta0` below
    /// `delta1` are `factor0`. Entries from `delta1` on are
    /// `factor0 * factor1 + j`, where `j` grows by 0.1 for each entry.
    ///
    /// ODD: the third group grows without a limit that depends on the
    /// factors. With the levels 3, 4 and 5 the last entry is 4.5, 4.5 and
    /// 5.5. The sum `j` is an `f32` sum of 0.1 and is not exact.
    ///
    /// The C++ code asserts `delta > 2` and a factor above 0. This port does
    /// not panic. It sets a negative delta to 0.
    pub fn set_rel_acceleration2(&mut self, delta0: i32, factor0: f32, delta1: i32, factor1: f32) {
        let size = ACCEL_ARRAY_SIZE as i32;
        let clamp = |d: i32| if d >= size { size } else { d.max(0) };
        let (delta0, delta1) = (clamp(delta0), clamp(delta1));
        let mut i: i32 = 0;
        while i < delta0 {
            self.accel_array[i as usize] = 1.0;
            i += 1;
        }
        while i < delta1 {
            self.accel_array[i as usize] = factor0;
            i += 1;
        }
        let mut j: f32 = 0.0;
        while i < size {
            self.accel_array[i as usize] = factor0 * factor1 + j;
            j += 0.1;
            i += 1;
        }
    }

    /// The acceleration table.
    pub fn accel_table(&self) -> &[f32; ACCEL_ARRAY_SIZE] {
        &self.accel_array
    }

    /// Smoothness setting (0 to 8).
    pub fn smoothness(&self) -> u32 {
        weight_to_smoothness(self.actual_motion_weight)
    }

    /// Set the smoothness. A value above 8 is set to 8.
    pub fn set_smoothness(&mut self, smoothness: u32) {
        self.actual_motion_weight = smoothness_to_weight(smoothness);
    }

    /// Weight of the old motion in the low-pass filter (0.0 to 1.0).
    pub fn low_pass_filter_weight(&self) -> f32 {
        self.actual_motion_weight
    }

    /// Set the filter weight. The C++ code asserts 0.0 to 1.0. This port
    /// keeps the value in that range.
    pub fn set_low_pass_filter_weight(&mut self, w: f32) {
        self.actual_motion_weight = w.clamp(0.0, 1.0);
    }

    /// Easy stop setting (0 to 10).
    pub fn easy_stop(&self) -> u32 {
        self.min_delta_threshold as u32
    }

    /// Set the easy stop value. A value above 10 is set to 10.
    pub fn set_easy_stop(&mut self, value: u32) {
        self.min_delta_threshold = value.min(10) as f32;
    }

    /// Use the working area limits when true.
    pub fn set_restricted_working_area(&mut self, value: bool) {
        self.restricted_working_area = value;
    }

    /// Wrap the pointer to the other side at the limits when true.
    pub fn set_wrap_pointer(&mut self, value: bool) {
        self.wrap_pointer = value;
    }

    /// Set the four workspace settings (0 to 50 each).
    pub fn set_workspace(&mut self, top: u32, left: u32, right: u32, bottom: u32) {
        self.top_percent = workspace_to_percent(top);
        self.left_percent = workspace_to_percent(left);
        self.right_percent = workspace_to_percent(right);
        self.bottom_percent = workspace_to_percent(bottom);
    }

    /// Working area for the current screen size and workspace settings
    /// (`CMouseControl::RecomputeWorkingArea`). The divisions are integer
    /// divisions that cut towards zero, as in C++.
    pub fn working_area(&self) -> WorkingArea {
        let (w, h) = (self.screen_width, self.screen_height);
        WorkingArea {
            min_x: (w - ((w as f32) * self.left_percent) as i32) / 2,
            min_y: (h - ((h as f32) * self.top_percent) as i32) / 2,
            max_x: (w - 1) - (w - ((w as f32) * self.right_percent) as i32) / 2,
            max_y: (h - 1) - (h - ((h as f32) * self.bottom_percent) as i32) / 2,
        }
    }

    /// Process the motion of one frame (`CPointerAction::ProcessMotion`).
    ///
    /// - `dx_sensor`, `dy_sensor`: tracker motion for this frame.
    /// - `pointer`: current pointer position `(x, y)` in screen pixels.
    ///
    /// Return `None` if the pointer feel is disabled. Then no state changes.
    pub fn process_motion(
        &mut self,
        dx_sensor: f32,
        dy_sensor: f32,
        pointer: (i32, i32),
    ) -> Option<Motion> {
        if !self.enabled {
            return None;
        }
        Some(self.move_pointer_rel(dx_sensor, dy_sensor, pointer))
    }

    /// Compute the pointer movement (`CMouseControl::MovePointerRel`).
    ///
    /// Steps, in this order:
    ///
    /// 1. Multiply by the speed factor of each axis.
    /// 2. Low-pass filter: `new = in * (1 - w) + old * w`. `old` is the
    ///    previous filter output, before acceleration and easy stop.
    /// 3. Acceleration: look up the table with `(int)(length + 0.5)`
    ///    (at most 29) and multiply both axes by that entry.
    /// 4. Easy stop: an axis with `|value| < threshold` is set to 0.
    /// 5. Round with [`eviacam_roundf`].
    /// 6. Working area limit, or wrap.
    ///
    /// ODD: the round in step 5 keeps no remainder. A movement below 0.5
    /// pixel is lost, not saved for the next frame.
    ///
    /// ODD: step 4 works on each axis alone, not on the vector length. A
    /// diagonal motion with one small axis loses that axis.
    ///
    /// ODD: in step 4 the test is strict (`-t < v < t`). A value that is
    /// exactly `t` or `-t` passes. With `t = 0` nothing is cut.
    pub fn move_pointer_rel(&mut self, dx: f32, dy: f32, pointer: (i32, i32)) -> Motion {
        let area = self.working_area();
        let (mut dx, mut dy) = (dx * self.f_dx, dy * self.f_dy);

        // Low-pass filter.
        let w = self.actual_motion_weight;
        dx = dx * (1.0 - w) + self.dx_ant * w;
        dy = dy * (1.0 - w) + self.dy_ant * w;
        self.dx_ant = dx;
        self.dy_ant = dy;

        // Acceleration. A NaN length gives index 0 here. The C++ result
        // for NaN is not defined.
        let distance = (dx * dx + dy * dy).sqrt();
        let i_accel = ((distance + 0.5) as u32).min(ACCEL_ARRAY_SIZE as u32 - 1) as usize;
        dx *= self.accel_array[i_accel];
        dy *= self.accel_array[i_accel];

        // Easy stop.
        let t = self.min_delta_threshold;
        if -t < dx && dx < t {
            dx = 0.0;
        }
        if -t < dy && dy < t {
            dy = 0.0;
        }

        let mut idx = eviacam_roundf(dx) as i32;
        let mut idy = eviacam_roundf(dy) as i32;
        let (mut mouse_x, mut mouse_y) = pointer;
        let mut motion = Motion {
            dx: 0,
            dy: 0,
            distance: 0.0,
            warps: [(0, 0); 4],
            warp_count: 0,
        };

        if self.restricted_working_area && !self.wrap_pointer {
            if mouse_x + idx < area.min_x {
                idx = area.min_x - mouse_x;
            } else if mouse_x + idx > area.max_x {
                idx = area.max_x - mouse_x;
            }
            if mouse_y + idy < area.min_y {
                idy = area.min_y - mouse_y;
            } else if mouse_y + idy > area.max_y {
                idy = area.max_y - mouse_y;
            }
        }

        if self.wrap_pointer {
            let (mut min_wx, mut max_wx) = (0, self.screen_width);
            let (mut min_wy, mut max_wy) = (0, self.screen_height);
            // ODD: without a restricted area the wrap limit is the screen
            // size, which is one pixel past the last pixel.
            if self.restricted_working_area {
                min_wx = area.min_x;
                max_wx = area.max_x;
                min_wy = area.min_y;
                max_wy = area.max_y;
            }
            // After a warp, only the overshoot is still to move. On the left
            // and top sides it is `idx + (mouse_x - min_wx)`. The original
            // C++ code had the wrong sign here (`-=`); OpenViacam fixed it in
            // both programs (plan question Q6). Example: pointer at x = 5,
            // move of -10: the overshoot is -5 (the old code gave -15).
            //
            // After each warp, the position is set to the warp point, so a
            // warp on the second axis keeps the first warp (plan question
            // Q7). The original C++ code read the position once only, so at
            // a corner the second warp undid the first.
            if mouse_x + idx < min_wx {
                idx += mouse_x - min_wx;
                mouse_x = max_wx;
                motion.push_warp(mouse_x, mouse_y);
            }
            if mouse_x + idx > max_wx {
                idx -= max_wx - mouse_x;
                mouse_x = min_wx;
                motion.push_warp(mouse_x, mouse_y);
            }
            if mouse_y + idy < min_wy {
                idy += mouse_y - min_wy;
                mouse_y = max_wy;
                motion.push_warp(mouse_x, mouse_y);
            }
            if mouse_y + idy > max_wy {
                idy -= max_wy - mouse_y;
                mouse_y = min_wy;
                motion.push_warp(mouse_x, mouse_y);
            }
        }

        motion.dx = idx;
        motion.dy = idy;
        // C++: sqrt((double)(idx * idx + idy * idy)), then cast to float.
        // The sum is an int sum.
        motion.distance =
            f64::from(idx.wrapping_mul(idx).wrapping_add(idy.wrapping_mul(idy))).sqrt() as f32;
        motion
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: (i32, i32) = (1000, 800);

    /// A pointer feel with the plain setting: factor 1, no filter, no
    /// acceleration, no easy stop. Tests change what they need.
    fn plain() -> PointerFeel {
        let mut p = PointerFeel::new(SCREEN.0, SCREEN.1);
        p.set_x_speed(0); // factor e^0 = 1
        p.set_y_speed(0);
        p.set_acceleration(0); // all entries 1
        p.set_smoothness(0); // weight log10(1) = 0
        p.set_easy_stop(0);
        p.set_workspace(0, 0, 0, 0);
        p.set_enabled(true);
        p
    }

    fn mv(p: &mut PointerFeel, dx: f32, dy: f32) -> (i32, i32) {
        let m = p.move_pointer_rel(dx, dy, (500, 400));
        (m.dx, m.dy)
    }

    // ----- helpers ---------------------------------------------------

    #[test]
    fn round_exact_half_goes_down() {
        // eviacam_roundf(x) = ceil(x) if frac(x) > 0.5, else floor(x),
        // with frac(x) = x - floor(x).
        // 0.5: floor 0, frac 0.5, not > 0.5, so floor = 0.
        // 1.5: floor 1, frac 0.5, so 1.        2.5: floor 2, so 2.
        // -0.5: floor -1, frac 0.5, so floor = -1.
        // -1.5: floor -2, so -2.               -2.5: floor -3, so -3.
        // 0.5001: frac 0.5001 > 0.5, so ceil = 1.
        // -0.4: floor -1, frac 0.6 > 0.5, so ceil = 0.
        let cases: [(f32, f32); 9] = [
            (0.5, 0.0),
            (1.5, 1.0),
            (2.5, 2.0),
            (-0.5, -1.0),
            (-1.5, -2.0),
            (-2.5, -3.0),
            (0.5001, 1.0),
            (-0.4, 0.0),
            (3.0, 3.0),
        ];
        for (x, want) in cases {
            assert_eq!(eviacam_roundf(x), want, "round of {x}");
        }
    }

    #[test]
    fn speed_factor_values() {
        // factor = e^(speed / 6)
        // speed 0: e^0 = 1 exactly.   speed 6: e^1 = 2.7182817.
        // speed 10: e^(10/6) = e^1.666667 = 5.29449.
        // speed 30: e^5 = 148.41316.
        assert_eq!(speed_factor(0), 1.0);
        assert!((speed_factor(6) - std::f32::consts::E).abs() < 1e-6);
        assert!((speed_factor(10) - 5.29449).abs() < 1e-4);
        assert!((speed_factor(30) - 148.41316).abs() < 1e-3);
    }

    #[test]
    fn speed_above_30_is_ignored() {
        let mut p = plain();
        assert!(p.set_x_speed(20));
        assert!(!p.set_x_speed(31));
        assert_eq!(p.x_speed(), 20);
        assert!(!p.set_y_speed(1000));
        assert_eq!(p.y_speed(), 0);
    }

    #[test]
    fn smoothness_round_trip() {
        // weight = log10(s + 1); get = (int)(10^weight + 0.5) - 1.
        // s = 2: weight log10(3) = 0.4771213; 10^0.4771213 = 3.0000;
        //        3.0 + 0.5 = 3.5 -> 3; 3 - 1 = 2.
        let mut p = plain();
        for s in 0..=8 {
            p.set_smoothness(s);
            assert_eq!(p.smoothness(), s);
        }
        p.set_smoothness(2);
        assert!((p.low_pass_filter_weight() - 0.4771213).abs() < 1e-6);
        // A value above 8 is set to 8.
        p.set_smoothness(100);
        assert_eq!(p.smoothness(), 8);
    }

    #[test]
    fn easy_stop_clamps_at_10() {
        let mut p = plain();
        p.set_easy_stop(25);
        assert_eq!(p.easy_stop(), 10);
        p.set_easy_stop(3);
        assert_eq!(p.easy_stop(), 3);
    }

    #[test]
    fn workspace_round_trip() {
        // percent = (50 - v) / 50;  get = (int)((1 - percent) * 50 + 0.5).
        // v = 1: percent 0.98 (f32 0.98000002); (1 - 0.98) * 50 = 0.99999905;
        // + 0.5 = 1.49999905 -> 1.
        for v in 0..=50 {
            assert_eq!(percent_to_workspace(workspace_to_percent(v)), v);
        }
        // A value above 50 is set to 50, which is percent 0.
        assert_eq!(workspace_to_percent(80), 0.0);
    }

    // ----- acceleration table -----------------------------------------

    #[test]
    fn accel_table_levels() {
        let mut p = plain();

        // Level 0: delta0 and delta1 are 9999, set to 30. All 1.
        p.set_acceleration(0);
        assert!(p.accel_table().iter().all(|&f| f == 1.0));

        // Level 1: (7, 1.5). Entries 0..7 are 1, entries 7..30 are 1.5.
        p.set_acceleration(1);
        assert!(p.accel_table()[..7].iter().all(|&f| f == 1.0));
        assert!(p.accel_table()[7..].iter().all(|&f| f == 1.5));

        // Level 2: (7, 2.0). Entries 7..30 are 2.0.
        p.set_acceleration(2);
        assert!(p.accel_table()[7..].iter().all(|&f| f == 2.0));

        // Level 3: (7, 1.5, 14, 2.0).
        // 0..7 = 1; 7..14 = 1.5; entry 14 + k = 1.5 * 2.0 + 0.1 * k.
        // Entry 14 = 3.0. Entry 29 = 3.0 + 1.5 = 4.5.
        p.set_acceleration(3);
        let t = p.accel_table();
        assert!(t[..7].iter().all(|&f| f == 1.0));
        assert!(t[7..14].iter().all(|&f| f == 1.5));
        assert_eq!(t[14], 3.0);
        assert!((t[15] - 3.1).abs() < 1e-6);
        assert!((t[29] - 4.5).abs() < 1e-5);

        // Level 4: (7, 2.0, 14, 1.5). 7..14 = 2.0; entry 14 = 3.0.
        p.set_acceleration(4);
        let t = p.accel_table();
        assert!(t[7..14].iter().all(|&f| f == 2.0));
        assert_eq!(t[14], 3.0);

        // Level 5: (7, 2.0, 14, 2.0). Entry 14 = 4.0. Entry 29 = 5.5.
        p.set_acceleration(5);
        let t = p.accel_table();
        assert_eq!(t[14], 4.0);
        assert!((t[29] - 5.5).abs() < 1e-5);

        // A level above 5 is set to 5.
        p.set_acceleration(77);
        assert_eq!(p.acceleration(), 5);
    }

    #[test]
    fn accel_table_is_fully_rewritten() {
        // Level 5 then level 0: no old entry stays.
        let mut p = plain();
        p.set_acceleration(5);
        p.set_acceleration(0);
        assert!(p.accel_table().iter().all(|&f| f == 1.0));
    }

    // ----- motion ---------------------------------------------------

    #[test]
    fn defaults_follow_init_defaults() {
        let p = PointerFeel::new(1000, 800);
        assert_eq!((p.x_speed(), p.y_speed()), (10, 10));
        assert_eq!(p.acceleration(), 2);
        assert_eq!(p.smoothness(), 2);
        assert_eq!(p.easy_stop(), 1);
        assert!(!p.enabled());
    }

    #[test]
    fn disabled_does_nothing() {
        let mut p = PointerFeel::new(1000, 800);
        assert!(p.process_motion(5.0, 5.0, (10, 10)).is_none());
        // The filter memory is still 0, so the first enabled frame has no
        // old motion mixed in.
        p.set_enabled(true);
        let m = p.process_motion(0.0, 0.0, (10, 10)).unwrap();
        assert_eq!((m.dx, m.dy), (0, 0));
    }

    #[test]
    fn default_settings_three_frames() {
        // Defaults: factor f = e^(10/6) = 5.29449, weight w = 0.4771213,
        // acceleration level 2 (entries 0..7 = 1, 7.. = 2.0), threshold 1.
        //
        // Frame 1, input (1, 0):
        //   x = 1 * 5.29449 = 5.29449
        //   filter: 5.29449 * (1 - 0.4771213) + 0 = 5.29449 * 0.5228787 = 2.76836
        //   length 2.76836; index (int)(2.76836 + 0.5) = 3; entry 1.
        //   threshold 1: 2.76836 is not below 1; stays.
        //   round: frac 0.76836 > 0.5, so ceil = 3.      Result (3, 0).
        // Frame 2, input (0, 0):
        //   filter: 0 + 2.76836 * 0.4771213 = 1.32085
        //   index (int)(1.82085) = 1; entry 1; not below 1; stays.
        //   round: frac 0.32085, so floor = 1.            Result (1, 0).
        // Frame 3, input (0, 0):
        //   filter: 1.32085 * 0.4771213 = 0.63020
        //   index 1; entry 1; 0.63020 < 1, so easy stop sets it to 0.
        //                                                  Result (0, 0).
        let mut p = PointerFeel::new(1000, 800);
        p.set_enabled(true);
        assert_eq!(mv(&mut p, 1.0, 0.0), (3, 0));
        assert_eq!(mv(&mut p, 0.0, 0.0), (1, 0));
        assert_eq!(mv(&mut p, 0.0, 0.0), (0, 0));
    }

    #[test]
    fn acceleration_step_at_6_5() {
        // Level 2: entries 0..7 = 1, entries 7.. = 2. Plain setting
        // (factor 1, no filter, no easy stop).
        // Input 6.4: index (int)(6.4 + 0.5) = (int)6.9 = 6; entry 1;
        //   6.4 -> round: frac 0.4, floor = 6.
        // Input 6.5: index (int)(6.5 + 0.5) = (int)7.0 = 7; entry 2;
        //   13.0 -> 13.
        // Input 10: index 10; entry 2; 20.
        // Input 100: index (int)100.5 = 100, set to 29; entry 2; 200.
        let mut p = plain();
        p.set_acceleration(2);
        assert_eq!(mv(&mut p, 6.4, 0.0), (6, 0));
        assert_eq!(mv(&mut p, 6.5, 0.0), (13, 0));
        assert_eq!(mv(&mut p, 10.0, 0.0), (20, 0));
        assert_eq!(mv(&mut p, 100.0, 0.0), (200, 0));
    }

    #[test]
    fn acceleration_uses_vector_length() {
        // Input (4.5, 4.5) at level 2: length 6.364; index (int)6.864 = 6;
        // entry 1. So no acceleration: 4.5 -> round 4 (exact half down).
        // Input (5, 5): length 7.071; index (int)7.571 = 7; entry 2;
        // 10, 10.
        let mut p = plain();
        p.set_acceleration(2);
        assert_eq!(mv(&mut p, 4.5, 4.5), (4, 4));
        assert_eq!(mv(&mut p, 5.0, 5.0), (10, 10));
    }

    #[test]
    fn rounding_is_asymmetric() {
        // Plain setting. Round as in eviacam_roundf.
        // 0.5 -> 0, 1.5 -> 1, -0.5 -> -1, -1.5 -> -2, 2.5 -> 2, -2.5 -> -3.
        let mut p = plain();
        assert_eq!(mv(&mut p, 0.5, -0.5), (0, -1));
        assert_eq!(mv(&mut p, 1.5, -1.5), (1, -2));
        assert_eq!(mv(&mut p, 2.5, -2.5), (2, -3));
    }

    #[test]
    fn small_motion_is_lost() {
        // Plain setting. 0.4 per frame: round gives 0 each time. No
        // remainder is saved. After 100 frames the total is still 0,
        // although the sensor moved 40 pixels.
        let mut p = plain();
        let mut total = 0;
        for _ in 0..100 {
            total += mv(&mut p, 0.4, 0.0).0;
        }
        assert_eq!(total, 0);
    }

    #[test]
    fn easy_stop_works_per_axis() {
        // Plain setting with threshold 1.
        // Input (0.9, 5.0): x 0.9 is inside -1..1, so 0. y 5.0 stays.
        // Input (-0.9, 0.99): both inside, so (0, 0).
        // Input (1.0, -1.0): not strictly inside, so they pass: (1, -1).
        let mut p = plain();
        p.set_easy_stop(1);
        assert_eq!(mv(&mut p, 0.9, 5.0), (0, 5));
        assert_eq!(mv(&mut p, -0.9, 0.99), (0, 0));
        assert_eq!(mv(&mut p, 1.0, -1.0), (1, -1));
    }

    #[test]
    fn easy_stop_zero_cuts_nothing() {
        // Threshold 0: `-0 < v < 0` is never true. Input 0.4 -> round 0
        // anyway, input 0.6 -> 1.
        let mut p = plain();
        assert_eq!(mv(&mut p, 0.6, -0.6), (1, -1));
    }

    #[test]
    fn filter_keeps_old_motion() {
        // Weight 0.5 (set directly). Plain otherwise.
        // Frame 1, input 8: 8 * 0.5 + 0 * 0.5 = 4.      Result 4.
        // Frame 2, input 8: 8 * 0.5 + 4 * 0.5 = 6.      Result 6.
        // Frame 3, input 0: 0 * 0.5 + 6 * 0.5 = 3.      Result 3.
        // The old value is the filter output before acceleration and easy
        // stop.
        let mut p = plain();
        p.set_low_pass_filter_weight(0.5);
        assert_eq!(mv(&mut p, 8.0, 0.0), (4, 0));
        assert_eq!(mv(&mut p, 8.0, 0.0), (6, 0));
        assert_eq!(mv(&mut p, 0.0, 0.0), (3, 0));
    }

    #[test]
    fn filter_memory_ignores_acceleration_and_easy_stop() {
        // Level 2 (entries 7.. = 2), threshold 1, weight 0.5, factor 1.
        // Frame 1, input 16: filter 8; index (int)8.5 = 8; entry 2;
        //   16. Result 16. The memory is 8, not 16.
        // Frame 2, input 0: filter 0 * 0.5 + 8 * 0.5 = 4; index 4;
        //   entry 1; 4. Result 4. (With memory 16 it would be 8 * 2.)
        let mut p = plain();
        p.set_acceleration(2);
        p.set_easy_stop(1);
        p.set_low_pass_filter_weight(0.5);
        assert_eq!(mv(&mut p, 16.0, 0.0), (16, 0));
        assert_eq!(mv(&mut p, 0.0, 0.0), (4, 0));
    }

    #[test]
    fn speed_factor_scales_input() {
        // Speed 6: factor e = 2.7182817. Input 4: 10.873 -> index
        // (int)11.373 = 11, entry 1 (level 0); round: frac 0.873 -> 11.
        let mut p = plain();
        p.set_x_speed(6);
        assert_eq!(mv(&mut p, 4.0, 4.0), (11, 4));
    }

    #[test]
    fn distance_is_vector_length_of_result() {
        let mut p = plain();
        let m = p.move_pointer_rel(3.0, 4.0, (500, 400));
        assert_eq!((m.dx, m.dy), (3, 4));
        assert_eq!(m.distance, 5.0);
    }

    // ----- working area ---------------------------------------------

    #[test]
    fn working_area_values() {
        // Screen 1000 x 800, workspace 1 on each side: percent 0.98f.
        // x: 1000 * 0.98f = 980.0 (f32), (int) 980.
        //   min_x = (1000 - 980) / 2 = 10.
        //   max_x = 999 - (1000 - 980) / 2 = 999 - 10 = 989.
        // y: 800 * 0.98f = 784.0, (int) 784.
        //   min_y = (800 - 784) / 2 = 8.   max_y = 799 - 8 = 791.
        let p = PointerFeel::new(1000, 800);
        assert_eq!(
            p.working_area(),
            WorkingArea {
                min_x: 10,
                min_y: 8,
                max_x: 989,
                max_y: 791
            }
        );
        // Percent 1.0 (workspace 0): the whole screen.
        let mut q = PointerFeel::new(1000, 800);
        q.set_workspace(0, 0, 0, 0);
        assert_eq!(
            q.working_area(),
            WorkingArea {
                min_x: 0,
                min_y: 0,
                max_x: 999,
                max_y: 799
            }
        );
        // Odd cut: workspace 50 is percent 0. min_x = (1000 - 0) / 2 = 500;
        // max_x = 999 - 500 = 499. The limits cross.
        q.set_workspace(50, 50, 50, 50);
        let a = q.working_area();
        assert_eq!((a.min_x, a.max_x), (500, 499));
    }

    #[test]
    fn restricted_area_stops_pointer_at_limit() {
        // Area x 10..989, y 8..791 (see working_area_values).
        // Pointer (12, 100), move (-20, 0): 12 - 20 = -8 < 10,
        //   so dx = 10 - 12 = -2.
        // Pointer (985, 790), move (10, 5): 995 > 989, so dx = 989 - 985 = 4.
        //   790 + 5 = 795 > 791, so dy = 791 - 790 = 1.
        let mut p = PointerFeel::new(1000, 800);
        p.set_x_speed(0);
        p.set_y_speed(0);
        p.set_acceleration(0);
        p.set_smoothness(0);
        p.set_easy_stop(0);
        p.set_restricted_working_area(true);
        let m = p.move_pointer_rel(-20.0, 0.0, (12, 100));
        assert_eq!((m.dx, m.dy), (-2, 0));
        assert!(m.warps().is_empty());
        let m = p.move_pointer_rel(10.0, 5.0, (985, 790));
        assert_eq!((m.dx, m.dy), (4, 1));
    }

    #[test]
    fn restricted_area_pointer_outside_is_pulled_in() {
        // Pointer already left of the area at x = 3, move (+2, 0):
        // 3 + 2 = 5 < 10, so dx = 10 - 3 = 7. The move is bigger than the
        // input: the pointer is pulled into the area.
        let mut p = plain();
        p.set_workspace(1, 1, 1, 1);
        p.set_restricted_working_area(true);
        let m = p.move_pointer_rel(2.0, 0.0, (3, 400));
        assert_eq!(m.dx, 7);
    }

    // ----- wrap -------------------------------------------------------

    fn wrapper() -> PointerFeel {
        let mut p = plain();
        p.set_wrap_pointer(true);
        p
    }

    #[test]
    fn wrap_right_side_is_correct() {
        // Screen 1000 wide, no restricted area: max_wx = 1000, min_wx = 0.
        // Pointer x = 995, move +10: 1005 > 1000.
        //   dx = 10 - (1000 - 995) = 5. Warp to (0, y). Then move +5.
        let mut p = wrapper();
        let m = p.move_pointer_rel(10.0, 0.0, (995, 400));
        assert_eq!(m.warps(), &[(0, 400)]);
        assert_eq!((m.dx, m.dy), (5, 0));
    }

    #[test]
    fn wrap_left_side_is_correct() {
        // Pointer x = 5, move -10: 5 - 10 = -5 < 0.
        //   dx = -10 + (5 - 0) = -5. Warp to (1000, y). Then move -5,
        //   which ends at x = 995 (the mirror of the right side).
        //   Before the Q6 fix the C++ code gave -15 (end at x = 985).
        let mut p = wrapper();
        let m = p.move_pointer_rel(-10.0, 0.0, (5, 400));
        assert_eq!(m.warps(), &[(1000, 400)]);
        assert_eq!((m.dx, m.dy), (-5, 0));
    }

    #[test]
    fn wrap_bottom_and_top_sides() {
        // Bottom: y = 795, move +10: 805 > 800. dy = 10 - (800 - 795) = 5.
        //   Warp to (x, 0).
        // Top: y = 5, move -10: -5 < 0. dy = -10 + (5 - 0) = -5.
        //   Warp to (x, 800).
        let mut p = wrapper();
        let m = p.move_pointer_rel(0.0, 10.0, (300, 795));
        assert_eq!(m.warps(), &[(300, 0)]);
        assert_eq!((m.dx, m.dy), (0, 5));
        let m = p.move_pointer_rel(0.0, -10.0, (300, 5));
        assert_eq!(m.warps(), &[(300, 800)]);
        assert_eq!((m.dx, m.dy), (0, -5));
    }

    #[test]
    fn wrap_top_left_corner_keeps_both_warps() {
        // Pointer (5, 5), move (-10, -10).
        // x: 5 - 10 < 0: dx = -5, warp (1000, 5).
        // y: 5 - 10 < 0: dy = -5, warp (1000, 800). The y warp uses the
        //    new x, so the x warp is kept. The pointer ends at (995, 795).
        //    Before the Q7 fix the y warp went to (5, 800) and undid the
        //    x warp.
        let mut p = wrapper();
        let m = p.move_pointer_rel(-10.0, -10.0, (5, 5));
        assert_eq!(m.warps(), &[(1000, 5), (1000, 800)]);
        assert_eq!((m.dx, m.dy), (-5, -5));
    }

    #[test]
    fn wrap_bottom_right_corner_keeps_both_warps() {
        // Pointer (995, 795), move (+10, +10).
        // x: 1005 > 1000: dx = 5, warp (0, 795).
        // y: 805 > 800: dy = 5, warp (0, 0). The pointer ends at (5, 5).
        let mut p = wrapper();
        let m = p.move_pointer_rel(10.0, 10.0, (995, 795));
        assert_eq!(m.warps(), &[(0, 795), (0, 0)]);
        assert_eq!((m.dx, m.dy), (5, 5));
    }

    #[test]
    fn wrap_inside_does_nothing() {
        let mut p = wrapper();
        let m = p.move_pointer_rel(10.0, -10.0, (500, 400));
        assert!(m.warps().is_empty());
        assert_eq!((m.dx, m.dy), (10, -10));
    }

    #[test]
    fn wrap_uses_working_area_when_restricted() {
        // Area x 10..989 (workspace 1). Pointer x = 985, move +10:
        // 995 > 989. dx = 10 - (989 - 985) = 6. Warp to (10, y).
        let mut p = plain();
        p.set_workspace(1, 1, 1, 1);
        p.set_restricted_working_area(true);
        p.set_wrap_pointer(true);
        let m = p.move_pointer_rel(10.0, 0.0, (985, 400));
        assert_eq!(m.warps(), &[(10, 400)]);
        assert_eq!(m.dx, 6);
    }

    #[test]
    fn wrap_has_priority_over_restricted_stop() {
        // With wrap on, the plain stop at the limit is not used.
        let mut p = plain();
        p.set_workspace(1, 1, 1, 1);
        p.set_restricted_working_area(true);
        p.set_wrap_pointer(true);
        let m = p.move_pointer_rel(-20.0, 0.0, (12, 400));
        // 12 - 20 = -8 < 10: dx = -20 + (12 - 10) = -18; warp (989, 400).
        assert_eq!(m.warps(), &[(989, 400)]);
        assert_eq!(m.dx, -18);
    }
}
