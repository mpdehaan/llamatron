// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the envelopes' tests share: an envelope's data, one played for a time and let go, and the levels a chip
//! envelope reaches.

use llamatron_core::data::Data;

use super::*;
use crate::dsp::smoother::SETTLED;
use crate::dsp::MILLISECONDS_A_SECOND;

pub(crate) const CHIP_TOP_LEVEL: i64 = 15;

/// A sustain of half, in percent.
pub(crate) const HALF_PERCENT: i64 = 50;

pub(crate) fn spec(pairs: &[(&str, Data)]) -> Data {
    Data::map_of(pairs.to_vec())
}

/// An unaccented note struck at a velocity from 0 to 1, a number of seconds into the voice's clock.
pub(crate) fn struck(velocity: f64, seconds: f64) -> StruckNote {
    StruckNote { velocity, accent: false, seconds }
}

pub(crate) fn play(
    part: &CompiledEnvelope,
    released: Option<f64>,
    seconds: f64,
) -> (Vec<f64>, bool) {
    let mut state = EnvelopeState::default();
    let levels: Vec<f64> = (0..(seconds * MILLISECONDS_A_SECOND) as usize)
        .map(|ms| {
            part.level(
                &mut state,
                NoteTime { age: ms as f64 / MILLISECONDS_A_SECOND, released },
                SETTLED,
            )
        })
        .collect();
    (levels, state.done)
}
