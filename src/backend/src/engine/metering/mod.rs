// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The meter of one output, an instrument's or a mixer's, while something shows it: the audio callback only copies what
//! is played and tells an instrument's newest note, and another thread works out the level of each band of frequencies
//! in it.

mod input_level;
#[cfg(test)]
mod note_tests;
mod reading;
mod spectrum;
mod tap;

pub use self::input_level::InputLevels;
pub use self::reading::OutputReading;
pub(crate) use self::spectrum::SpectrumMeter;
pub use self::spectrum::{SpectrumReading, SPECTRUM_BANDS};
pub use self::tap::OutputTap;
pub(crate) use self::tap::{MeteredOutput, TappedOutput};
