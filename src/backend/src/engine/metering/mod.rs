// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The meter of one instrument's output, while something shows it: the audio callback only copies what the instrument
//! plays, and another thread works out the level of each band of frequencies in it.

mod spectrum;
mod tap;

pub(crate) use self::spectrum::SpectrumMeter;
pub use self::spectrum::{SpectrumReading, SPECTRUM_BANDS};
pub(crate) use self::tap::MeteredOutput;
pub use self::tap::OutputTap;
