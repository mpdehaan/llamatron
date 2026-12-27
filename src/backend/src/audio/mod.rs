// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The daemon's edge with the sound card and the computer.

pub(crate) mod clock;
pub mod devices;
pub mod output_buffer;
pub mod player;

#[cfg(feature = "testing")]
pub use clock::processor_time;
