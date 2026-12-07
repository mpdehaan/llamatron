// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Notes as a person reads them: a MIDI number named as llamatron names it (MIDI 48 is C4), and a note's step in
//! the key's scale.

use llamatron_importers::keys::MusicalKey;
use llamatron_model::values::tables::note::SHARP_NAMES;
use llamatron_names::units::HALF_STEPS_PER_OCTAVE;

/// The degrees of a seven-note scale.
const DEGREES: i64 = 7;

/// A MIDI number's name and octave as llamatron spells it, with sharps.
pub(crate) fn note_name(midi: i64) -> String {
    let name = SHARP_NAMES[midi.rem_euclid(HALF_STEPS_PER_OCTAVE) as usize];
    format!("{name}{}", midi.div_euclid(HALF_STEPS_PER_OCTAVE))
}

/// A note's scale step in the key, counted from the key's root in its octave; a note outside the scale takes the step
/// of the scale note under it.
pub(crate) fn scale_step(midi: i64, key: &MusicalKey) -> i64 {
    let above_root = midi - key.root_place();
    let octave = above_root.div_euclid(HALF_STEPS_PER_OCTAVE);
    let within = above_root.rem_euclid(HALF_STEPS_PER_OCTAVE);
    let degree = key
        .half_steps()
        .iter()
        .rposition(|steps| *steps <= within)
        .unwrap_or(0) as i64;
    octave * DEGREES + degree
}
