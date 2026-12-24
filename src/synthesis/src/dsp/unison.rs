// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a unison of oscillators is detuned and placed between the speakers: Szabo's seven measured offsets, and each
//! oscillator's place from left to right, neighbors in tune on opposite sides. The places follow the pan law of
//! sst-basic-blocks' dsp/OscillatorDriftUnisonCharacter.h (the Surge Synth Team, GPL-3.0-or-later); the implementation
//! here is our own.

use llamatron_math::constants::units::PAIR;

use super::CENTS_AN_OCTAVE;

/// The seven offsets that Szabo measured, as a share of the note's frequency, and what they are scaled by at the
/// Ultrasawrus's Spread 5.
// Adam Szabo, "How to Emulate the Super Saw" (KTH, 2010).
const CLASSIC_OFFSETS: [f64; 7] =
    [-0.110_023_13, -0.062_884_39, -0.019_523_56, 0.0, 0.019_912_21, 0.062_165_38, 0.107_452_42];
const CLASSIC_SCALE: f64 = 0.11;

/// The detuning of Szabo's seven oscillators, in cents, from flat to sharp, the middle one in tune.
pub(crate) fn classic_cents() -> Vec<f64> {
    CLASSIC_OFFSETS
        .iter()
        .map(|offset| CENTS_AN_OCTAVE * (1.0 + offset * CLASSIC_SCALE).log2())
        .collect()
}

/// Where an oscillator of a set sits from left (-1) to right (1), neighbors in tune on opposite sides.
// sst-basic-blocks (the Surge Synth Team), dsp/OscillatorDriftUnisonCharacter.h, `panLaw`, GPL-3.0-or-later.
pub(crate) fn pan_place(index: usize, set: usize) -> f64 {
    let last = (set - 1) as f64;
    let outward = (index as f64 * 2.0 / last - 1.0).abs();
    let is_past_middle = index >= set.div_ceil(PAIR);
    let side = if set % PAIR == 1 && is_past_middle { -outward } else { outward };
    if index % PAIR == 1 {
        -side
    } else {
        side
    }
}
