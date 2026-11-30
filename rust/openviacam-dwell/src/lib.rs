// Copyright (C) 2026 OpenViacam contributors
//
// Based on dwellclick.cpp and dwellclick.h from Enable Viacam, Copyright
// (C) 2010-2012 Cesar Mauri Loba (CREA Software Systems), and on
// waittime.cpp and waittime.h from Enable Viacam, Copyright (C) 2008
// Cesar Mauri Loba (CREA Software Systems).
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

//! Dwell click of Enable Viacam, ported to Rust.
//!
//! Dwell click makes a click when the pointer stays still for some time.
//!
//! The rule for this crate: it must give the same results as the C++ code.
//! The C++ behaviour is the reference, also where it looks wrong. Each such
//! place has a comment that starts with `ODD:`.
//!
//! Time is an input. Every call that needs the time gets `now_ms`, a
//! millisecond counter that the caller reads from its own clock. The counter
//! is a `u32` that wraps, like `GetTickCount` on Windows. This crate never
//! reads a clock and makes no system calls.
//!
//! What the C++ class did that this crate does not do:
//!
//! - It sent the click to the mouse. Here the function returns the command,
//!   and the caller sends it.
//! - It asked the click window which command to send at the pointer
//!   position. Here the caller gives a function that does this. The function
//!   runs only when the C++ code would ask.
//! - It told the click window that the action is done (`ActionDone`). The
//!   caller does this when the result has a command.
//! - It showed and hid the progress indicator. Here the result says what the
//!   indicator must do.
//!
//! Source map (C++ to Rust):
//!
//! | C++ | Rust |
//! |---|---|
//! | `CWaitTime::Reset` | `Countdown::reset` (private) |
//! | `CWaitTime::OneShootAction` | `Countdown::one_shot_action` (private) |
//! | `CWaitTime::HasExpired` | `Countdown::has_expired` (private) |
//! | `CWaitTime::PercentagePassed` | `Countdown::percentage_passed` (private) |
//! | `CDwellClick::InitDefaults` | [`DwellClick::new`] |
//! | `CDwellClick::ProcessMotion` | [`DwellClick::process_motion`] |
//! | `CDwellClick::SetEnabled` | [`DwellClick::set_enabled`] |
//! | `CDwellClick::Reset` | [`DwellClick::reset`] |
//! | `SetDwellTime`, `GetDwellTime` | [`DwellClick::set_dwell_time`], [`DwellClick::dwell_time`] |
//! | `SetDwellToleranceArea`, `GetDwellToleranceArea` | [`DwellClick::set_tolerance_area`], [`DwellClick::tolerance_area`] |
//! | `mousecmd::mousecmd` | [`MouseCommand`] |

/// A mouse command (`mousecmd::mousecmd` in the C++ code).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseCommand {
    /// No click.
    NoClick,
    LeftClick,
    MiddleClick,
    RightClick,
    LeftDown,
    LeftUp,
    DoubleClick,
}

/// What the progress indicator must do after one call of
/// [`DwellClick::process_motion`]. The indicator is only used when visual
/// alerts are on. If both fields are set, do `progress` first, then `end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Alert {
    /// Show the progress at this percentage (0 to 100).
    pub progress: Option<i32>,
    /// Hide the indicator.
    pub end: bool,
}

/// Result of one call of [`DwellClick::process_motion`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DwellOutput {
    /// The command to send, or [`MouseCommand::NoClick`].
    pub command: MouseCommand,
    /// What the progress indicator must do.
    pub alert: Alert,
}

/// The countdown (`CWaitTime`).
#[derive(Debug, Clone, Copy)]
struct Countdown {
    start_ms: u32,
    wait_ms: u32,
    action_done: bool,
}

impl Countdown {
    fn new(wait_ms: u32, now_ms: u32) -> Self {
        Self {
            start_ms: now_ms,
            wait_ms,
            action_done: false,
        }
    }

    fn reset(&mut self, now_ms: u32) {
        self.start_ms = now_ms;
        self.action_done = false;
    }

    /// ODD: the time that passed is `now - start` in 32-bit unsigned
    /// arithmetic that wraps (as `GetTickCount` does after 49.7 days). If
    /// the caller gives a `now_ms` that is earlier than `start`, the result
    /// is a very large number, so the countdown is expired.
    fn elapsed(&self, now_ms: u32) -> u32 {
        now_ms.wrapping_sub(self.start_ms)
    }

    /// ODD: the test is strict. The countdown has not expired when the
    /// elapsed time is exactly the wait time.
    fn has_expired(&self, now_ms: u32) -> bool {
        self.elapsed(now_ms) > self.wait_ms
    }

    /// True once after the countdown expires, then false until a reset.
    fn one_shot_action(&mut self, now_ms: u32) -> bool {
        if !self.action_done && self.has_expired(now_ms) {
            self.action_done = true;
            return true;
        }
        false
    }

    /// Percentage that passed, 0 to 100.
    ///
    /// ODD: with a wait time of 0 and an elapsed time of 0, the C++ code
    /// divides 0 by 0 and converts the NaN to an int. That is not defined in
    /// C++. This port gives 0.
    fn percentage_passed(&self, now_ms: u32) -> i32 {
        let elapsed = self.elapsed(now_ms);
        if elapsed > self.wait_ms {
            return 100;
        }
        // C++: (int) (100.0f * (float) elapsed / (float) wait). The cast
        // from f32 to i32 in Rust turns NaN into 0.
        (100.0_f32 * (elapsed as f32) / (self.wait_ms as f32)) as i32
    }
}

/// The dwell click state machine (`CDwellClick`).
#[derive(Debug, Clone)]
pub struct DwellClick {
    enabled: bool,
    consecutive_clicks_allowed: bool,
    visual_alerts_enabled: bool,
    /// Largest movement of one frame, in pixels, that still counts as
    /// still.
    tolerance_area: f32,
    countdown: Countdown,
}

impl DwellClick {
    /// Make a dwell click with the default settings of the C++ program
    /// (`CDwellClick::InitDefaults`): no consecutive clicks, visual alerts
    /// on, tolerance 3 pixels, dwell time 10 (1.0 second). It starts
    /// disabled. `now_ms` is the current time.
    pub fn new(now_ms: u32) -> Self {
        Self {
            enabled: false,
            consecutive_clicks_allowed: false,
            visual_alerts_enabled: true,
            tolerance_area: 3.0,
            countdown: Countdown::new(1000, now_ms),
        }
    }

    /// True if dwell click is on.
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Switch dwell click on or off. Switching on resets the countdown.
    /// Switching off does not.
    pub fn set_enabled(&mut self, value: bool, now_ms: u32) {
        if value != self.enabled {
            if value {
                self.reset(now_ms);
            }
            self.enabled = value;
        }
    }

    /// Reset the countdown. The caller must also hide the progress
    /// indicator (the C++ code does that here).
    pub fn reset(&mut self, now_ms: u32) {
        self.countdown.reset(now_ms);
    }

    /// True if the click repeats while the pointer stays still.
    pub fn consecutive_clicks_allowed(&self) -> bool {
        self.consecutive_clicks_allowed
    }

    /// Allow or stop repeated clicks while the pointer stays still. The
    /// default is off: after a click, the pointer must move before the next
    /// click.
    pub fn set_consecutive_clicks_allowed(&mut self, value: bool) {
        self.consecutive_clicks_allowed = value;
    }

    /// True if the result of [`Self::process_motion`] has alert commands.
    pub fn visual_alerts_enabled(&self) -> bool {
        self.visual_alerts_enabled
    }

    /// Turn the alert commands on or off.
    pub fn set_visual_alerts_enabled(&mut self, value: bool) {
        self.visual_alerts_enabled = value;
    }

    /// Dwell time in tenths of a second (0 to 50).
    pub fn dwell_time(&self) -> u32 {
        self.countdown.wait_ms / 100
    }

    /// Set the dwell time in tenths of a second. A value above 50 is set to
    /// 50.
    pub fn set_dwell_time(&mut self, ds: u32) {
        self.countdown.wait_ms = ds.min(50) * 100;
    }

    /// Tolerance in pixels (0 to 8).
    pub fn tolerance_area(&self) -> u32 {
        self.tolerance_area as u32
    }

    /// Set the tolerance in pixels. A value above 8 is set to 8.
    pub fn set_tolerance_area(&mut self, value: u32) {
        self.tolerance_area = value.min(8) as f32;
    }

    /// Process the motion of one frame (`CDwellClick::ProcessMotion`).
    ///
    /// - `now_ms`: the current time.
    /// - `dx_pix`, `dy_pix`: pointer movement in pixels in this frame (the
    ///   `dx` and `dy` of the pointer feel result).
    /// - `get_action`: gives the command that the click window selects at
    ///   the pointer position. The function runs only if the pointer is
    ///   still, as in the C++ code.
    ///
    /// The result has the command to send. A command comes at most once for
    /// each countdown.
    ///
    /// How it works:
    ///
    /// 1. If dwell click is off, nothing happens.
    /// 2. If the movement of this frame is longer than the tolerance, the
    ///    countdown restarts.
    /// 3. Otherwise the pointer is still. If `get_action` gives
    ///    [`MouseCommand::NoClick`], the countdown restarts.
    /// 4. Otherwise, when the countdown has expired, the command is sent
    ///    once. With consecutive clicks on, the countdown then restarts. With
    ///    them off, it stays expired until the pointer moves.
    ///
    /// ODD: the tolerance is compared with the movement of one frame, not
    /// with the distance from the place where the countdown started (the
    /// C++ code has a TODO for this). A slow drift of 2 pixels each frame
    /// never restarts the countdown, and the pointer can leave the area by
    /// far before the click.
    ///
    /// ODD: the comparison is strict. A movement equal to the tolerance
    /// counts as still. A tolerance of 0 allows only a movement of 0.
    pub fn process_motion(
        &mut self,
        now_ms: u32,
        dx_pix: i32,
        dy_pix: i32,
        get_action: impl FnOnce() -> MouseCommand,
    ) -> DwellOutput {
        let mut alert = Alert::default();
        let none = |alert| DwellOutput {
            command: MouseCommand::NoClick,
            alert,
        };
        if !self.enabled {
            return none(alert);
        }

        // C++: sqrtf((float)(dxPix * dxPix + dyPix * dyPix)). The sum is an
        // int sum. This port uses 64 bits so it cannot overflow.
        let sum = i64::from(dx_pix) * i64::from(dx_pix) + i64::from(dy_pix) * i64::from(dy_pix);
        let despl = (sum as f32).sqrt();

        if despl > self.tolerance_area {
            // The pointer is moving.
            if self.visual_alerts_enabled {
                alert.end = true;
            }
            self.countdown.reset(now_ms);
            return none(alert);
        }

        // The pointer is still.
        if !self.countdown.has_expired(now_ms) && self.visual_alerts_enabled {
            alert.progress = Some(self.countdown.percentage_passed(now_ms));
        }

        let action = get_action();
        if action == MouseCommand::NoClick {
            if self.visual_alerts_enabled {
                alert.end = true;
            }
            self.countdown.reset(now_ms);
            return none(alert);
        }

        if self.countdown.one_shot_action(now_ms) {
            if self.visual_alerts_enabled {
                alert.end = true;
            }
            if self.consecutive_clicks_allowed {
                self.countdown.reset(now_ms);
            }
            return DwellOutput {
                command: action,
                alert,
            };
        }
        none(alert)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// A dwell click that is on, made at time 0, with the default settings:
    /// dwell 1000 ms, tolerance 3, no consecutive clicks.
    fn on() -> DwellClick {
        let mut d = DwellClick::new(0);
        d.set_enabled(true, 0);
        d
    }

    fn still(d: &mut DwellClick, t: u32) -> MouseCommand {
        d.process_motion(t, 0, 0, || MouseCommand::LeftClick)
            .command
    }

    fn step(d: &mut DwellClick, t: u32, dx: i32, dy: i32) -> MouseCommand {
        d.process_motion(t, dx, dy, || MouseCommand::LeftClick)
            .command
    }

    #[test]
    fn defaults() {
        let d = DwellClick::new(0);
        assert!(!d.enabled());
        assert_eq!(d.dwell_time(), 10);
        assert_eq!(d.tolerance_area(), 3);
        assert!(!d.consecutive_clicks_allowed());
        assert!(d.visual_alerts_enabled());
    }

    #[test]
    fn click_fires_after_dwell_time_when_still() {
        // Countdown starts at t = 0. Wait 1000 ms. Expired when
        // elapsed > 1000 (strict).
        // t = 1000: elapsed 1000, not > 1000: no click.
        // t = 1100: elapsed 1100 > 1000: click.
        let mut d = on();
        for t in (100..=1000).step_by(100) {
            assert_eq!(still(&mut d, t), MouseCommand::NoClick, "t = {t}");
        }
        assert_eq!(still(&mut d, 1100), MouseCommand::LeftClick);
    }

    #[test]
    fn no_repeated_click_without_movement() {
        // After the click at t = 1100, the countdown stays expired but the
        // action is done. No more click until a reset.
        let mut d = on();
        assert_eq!(still(&mut d, 1100), MouseCommand::LeftClick);
        for t in (1200..=10_000).step_by(100) {
            assert_eq!(still(&mut d, t), MouseCommand::NoClick, "t = {t}");
        }
    }

    #[test]
    fn movement_beyond_tolerance_resets() {
        // Still until t = 900. At t = 1000 a move of (4, 0): length 4 > 3,
        // so the countdown restarts at t = 1000.
        // t = 2000: elapsed 1000, no click. t = 2100: elapsed 1100: click.
        let mut d = on();
        for t in (100..=900).step_by(100) {
            assert_eq!(still(&mut d, t), MouseCommand::NoClick);
        }
        assert_eq!(step(&mut d, 1000, 4, 0), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 2000), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 2100), MouseCommand::LeftClick);
    }

    #[test]
    fn click_again_after_movement() {
        // Click at t = 1100. Move at t = 1200 (length 5): reset at 1200.
        // The next click needs elapsed > 1000: t = 2300.
        let mut d = on();
        assert_eq!(still(&mut d, 1100), MouseCommand::LeftClick);
        assert_eq!(step(&mut d, 1200, 0, 5), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 2200), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 2300), MouseCommand::LeftClick);
    }

    #[test]
    fn tolerance_test_is_strict_and_uses_vector_length() {
        // Tolerance 3.
        // (3, 0): length 3, not > 3: still.
        // (2, 2): length 2.83: still.
        // (3, 1): length sqrt(10) = 3.16 > 3: moving.
        // (0, -4): length 4: moving.
        let mut d = on();
        d.reset(0);
        assert_eq!(step(&mut d, 1100, 3, 0), MouseCommand::LeftClick);
        let mut d = on();
        assert_eq!(step(&mut d, 1100, 2, -2), MouseCommand::LeftClick);
        let mut d = on();
        assert_eq!(step(&mut d, 1100, 3, 1), MouseCommand::NoClick);
        let mut d = on();
        assert_eq!(step(&mut d, 1100, 0, -4), MouseCommand::NoClick);
    }

    #[test]
    fn tolerance_zero_allows_only_zero_movement() {
        let mut d = on();
        d.set_tolerance_area(0);
        // Length 1 > 0: moving. Reset at 1100. No click at 1100.
        assert_eq!(step(&mut d, 1100, 1, 0), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 2100), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 2200), MouseCommand::LeftClick);
    }

    #[test]
    fn slow_drift_does_not_reset() {
        // ODD: the tolerance is for one frame, not for the distance from
        // the start. A drift of 2 pixels each frame never resets.
        // 12 frames of 100 ms: the pointer moved 24 pixels, and the click
        // still comes at t = 1100.
        let mut d = on();
        for t in (100..=1000).step_by(100) {
            assert_eq!(step(&mut d, t, 2, 0), MouseCommand::NoClick);
        }
        assert_eq!(step(&mut d, 1100, 2, 0), MouseCommand::LeftClick);
    }

    #[test]
    fn consecutive_clicks_repeat_while_still() {
        // Click at 1100. With consecutive clicks the countdown restarts at
        // 1100. Next click: elapsed > 1000, so t = 2200. Then 3300.
        let mut d = on();
        d.set_consecutive_clicks_allowed(true);
        assert_eq!(still(&mut d, 1100), MouseCommand::LeftClick);
        assert_eq!(still(&mut d, 2100), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 2200), MouseCommand::LeftClick);
        assert_eq!(still(&mut d, 3200), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 3300), MouseCommand::LeftClick);
    }

    #[test]
    fn no_click_action_resets_every_frame() {
        // The click window gives NoClick for 5 s. The countdown restarts on
        // every frame. At t = 5000 the window gives LeftClick. The last
        // reset was at t = 5000 (the NoClick frame at 5000 is the last).
        let mut d = on();
        for t in (100..=5000).step_by(100) {
            let c = d.process_motion(t, 0, 0, || MouseCommand::NoClick).command;
            assert_eq!(c, MouseCommand::NoClick);
        }
        assert_eq!(still(&mut d, 6000), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 6100), MouseCommand::LeftClick);
    }

    #[test]
    fn command_comes_from_the_action() {
        for cmd in [
            MouseCommand::LeftClick,
            MouseCommand::MiddleClick,
            MouseCommand::RightClick,
            MouseCommand::LeftDown,
            MouseCommand::LeftUp,
            MouseCommand::DoubleClick,
        ] {
            let mut d = on();
            assert_eq!(d.process_motion(1100, 0, 0, || cmd).command, cmd);
        }
    }

    #[test]
    fn get_action_runs_only_when_still_and_enabled() {
        // The C++ code asks the click window only in the still branch.
        let calls = Cell::new(0);
        let ask = || {
            calls.set(calls.get() + 1);
            MouseCommand::LeftClick
        };
        let mut d = on();
        d.process_motion(100, 10, 10, ask); // moving
        assert_eq!(calls.get(), 0);
        d.process_motion(200, 0, 0, ask); // still
        assert_eq!(calls.get(), 1);
        let mut off = DwellClick::new(0);
        off.process_motion(100, 0, 0, ask); // disabled
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn disabled_gives_no_click_and_keeps_state() {
        let mut d = DwellClick::new(0);
        assert_eq!(still(&mut d, 5000), MouseCommand::NoClick);
        // Switching on at t = 5000 resets the countdown to 5000.
        d.set_enabled(true, 5000);
        assert_eq!(still(&mut d, 6000), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 6100), MouseCommand::LeftClick);
    }

    #[test]
    fn set_enabled_same_value_does_not_reset() {
        let mut d = on();
        d.set_enabled(true, 900); // already on: no reset
        assert_eq!(still(&mut d, 1100), MouseCommand::LeftClick);
    }

    #[test]
    fn switching_off_then_on_resets() {
        let mut d = on();
        d.set_enabled(false, 800);
        d.set_enabled(true, 900); // reset at 900
        assert_eq!(still(&mut d, 1900), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 2000), MouseCommand::LeftClick);
    }

    #[test]
    fn explicit_reset_allows_a_new_click() {
        let mut d = on();
        assert_eq!(still(&mut d, 1100), MouseCommand::LeftClick);
        d.reset(1200);
        assert_eq!(still(&mut d, 2200), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 2300), MouseCommand::LeftClick);
    }

    #[test]
    fn dwell_time_and_tolerance_are_clamped() {
        let mut d = DwellClick::new(0);
        d.set_dwell_time(99);
        assert_eq!(d.dwell_time(), 50);
        d.set_dwell_time(25);
        assert_eq!(d.dwell_time(), 25);
        d.set_tolerance_area(99);
        assert_eq!(d.tolerance_area(), 8);
    }

    #[test]
    fn dwell_time_changes_the_wait() {
        // Dwell time 5 = 500 ms. Click when elapsed > 500: t = 600.
        let mut d = on();
        d.set_dwell_time(5);
        assert_eq!(still(&mut d, 500), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 600), MouseCommand::LeftClick);
    }

    #[test]
    fn dwell_time_zero_clicks_after_one_millisecond() {
        // Wait 0. At elapsed 0 the countdown has not expired (0 > 0 is
        // false). At elapsed 1 it has.
        let mut d = on();
        d.set_dwell_time(0);
        assert_eq!(still(&mut d, 0), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 1), MouseCommand::LeftClick);
    }

    #[test]
    fn dwell_time_zero_progress_is_zero_not_nan() {
        // ODD: 100 * 0 / 0 is NaN in C++. Here the result is 0.
        let mut d = on();
        d.set_dwell_time(0);
        let out = d.process_motion(0, 0, 0, || MouseCommand::LeftClick);
        assert_eq!(out.alert.progress, Some(0));
    }

    #[test]
    fn timer_wrap_is_handled() {
        // Countdown starts at 4_294_967_000 (296 ms before the wrap).
        // At now = 800 (after the wrap) elapsed = 800 + 296 = 1096 > 1000.
        // At now = 700: elapsed 996: not expired.
        let mut d = DwellClick::new(4_294_967_000);
        d.set_enabled(true, 4_294_967_000);
        assert_eq!(still(&mut d, 700), MouseCommand::NoClick);
        assert_eq!(still(&mut d, 800), MouseCommand::LeftClick);
    }

    #[test]
    fn time_going_backwards_counts_as_expired() {
        // ODD: now < start gives a huge elapsed time with unsigned wrap.
        let mut d = on();
        d.reset(5000);
        assert_eq!(still(&mut d, 4000), MouseCommand::LeftClick);
    }

    #[test]
    fn progress_alert_values() {
        // Progress = (int)(100 * elapsed / wait) while not expired.
        // t = 500: 100 * 500 / 1000 = 50.
        // t = 333: 100 * 333 / 1000 = 33.3 -> 33.
        // t = 1000: 100 -> not expired (strict), so progress 100.
        let mut d = on();
        let p = |d: &mut DwellClick, t| d.process_motion(t, 0, 0, || MouseCommand::LeftClick);
        assert_eq!(p(&mut d, 333).alert.progress, Some(33));
        assert_eq!(p(&mut d, 500).alert.progress, Some(50));
        assert_eq!(p(&mut d, 1000).alert.progress, Some(100));
        // At t = 1100 the countdown has expired: no progress, the click
        // fires and the indicator ends.
        let out = p(&mut d, 1100);
        assert_eq!(out.command, MouseCommand::LeftClick);
        assert_eq!(
            out.alert,
            Alert {
                progress: None,
                end: true
            }
        );
        // After the click: expired, no progress, no end.
        assert_eq!(p(&mut d, 1200).alert, Alert::default());
    }

    #[test]
    fn movement_ends_the_alert() {
        let mut d = on();
        let out = d.process_motion(100, 9, 9, || MouseCommand::LeftClick);
        assert_eq!(
            out.alert,
            Alert {
                progress: None,
                end: true
            }
        );
    }

    #[test]
    fn no_click_action_ends_the_alert_after_progress() {
        // Still, not expired, window gives NoClick: progress is shown,
        // then the indicator ends (both in one frame, as in C++).
        let mut d = on();
        let out = d.process_motion(500, 0, 0, || MouseCommand::NoClick);
        assert_eq!(
            out.alert,
            Alert {
                progress: Some(50),
                end: true
            }
        );
    }

    #[test]
    fn alerts_off_gives_no_alert() {
        let mut d = on();
        d.set_visual_alerts_enabled(false);
        assert_eq!(
            d.process_motion(500, 0, 0, || MouseCommand::LeftClick)
                .alert,
            Alert::default()
        );
        assert_eq!(
            d.process_motion(600, 9, 9, || MouseCommand::LeftClick)
                .alert,
            Alert::default()
        );
        let out = d.process_motion(1700, 0, 0, || MouseCommand::LeftClick);
        assert_eq!(out.command, MouseCommand::LeftClick);
        assert_eq!(out.alert, Alert::default());
    }
}
