// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The shape of the sound the backend makes: its channels, and the level its mix leaves at.

/// The channels of stereo sound, left and right, interleaved.
pub const STEREO: usize = 2;
/// The gain the whole mix is turned down by before the output's filters and limiter, 6 dB, playing and exporting alike:
/// the room over a mix that leaves the limiter little to do.
pub const HEADROOM: f64 = 0.5;
