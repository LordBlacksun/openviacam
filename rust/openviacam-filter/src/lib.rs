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

//! Filters that make a head-tracking signal calm.
//!
//! This crate has two parts:
//!
//! - [`one_euro`]: the One Euro filter. It removes jitter when the head is
//!   slow and keeps the lag low when the head is fast.
//! - [`dead_zone`]: a tremor dead zone. It holds the output still while the
//!   input stays in a small circle.
//!
//! Time is always an input, in seconds. No code here reads a clock.

pub mod dead_zone;
pub mod one_euro;

pub use dead_zone::{DeadZone2D, DeadZoneError};
pub use one_euro::{OneEuroError, OneEuroFilter, OneEuroFilter2D, OneEuroParams};
