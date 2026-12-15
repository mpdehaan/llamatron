// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Music theory's fundamentals: intervals, the scale and chord shapes, and voice leading.

pub mod chord_text;
pub mod doubled_notes;
pub mod fixed_chords;
pub mod heard_chords;
pub mod numerals;
pub mod scale_types;
pub mod tables;
pub mod voice_leading;

use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::utils::pairs::lookup;
use tables::chord_shapes::ROLES_BY_HALF_STEPS;

/// What a chord's note some half steps above its root is to the chord: root, third or fifth, or None.
pub fn role_of(half_steps: i64) -> Option<&'static str> {
    let place = half_steps.rem_euclid(HALF_STEPS_PER_OCTAVE);
    lookup(ROLES_BY_HALF_STEPS, &place).copied()
}
