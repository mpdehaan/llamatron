// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lowest and the highest note each General MIDI sound's instrument plays, as MIDI note numbers, by which a part is
//! written in its player's range (judgment, from the instruments' usual ranges).

use std::ops::RangeInclusive;

/// Some sounds of one instrument, by their numbers counted from 1, and the notes it plays.
struct SoundRange {
    sounds: RangeInclusive<i64>,
    notes: RangeInclusive<i64>,
}

/// A run of sounds of one instrument and its lowest and highest notes.
const fn range(sounds: RangeInclusive<i64>, notes: RangeInclusive<i64>) -> SoundRange {
    SoundRange { sounds, notes }
}

/// Every instrument whose range is known, in the sounds' order.
static SOUND_RANGES: [SoundRange; 12] = [
    // The pianos and the other keyboards struck by hand.
    range(1..=8, 36..=96),
    // The electric and pipe organs.
    range(17..=20, 36..=96),
    // The harmonica.
    range(23..=23, 60..=96),
    // The guitars.
    range(25..=32, 40..=86),
    // The basses.
    range(33..=40, 28..=55),
    // The string sections.
    range(49..=52, 36..=96),
    // The singers.
    range(53..=55, 48..=79),
    // The brass sections.
    range(62..=64, 46..=82),
    // The tenor saxophone.
    range(67..=67, 44..=75),
    // The oboe.
    range(69..=69, 58..=91),
    // The flute.
    range(74..=74, 60..=96),
    // The synth leads and pads.
    range(81..=96, 36..=96),
];

/// The notes the instrument of a General MIDI sound plays, lowest to highest; None for a sound whose range is not
/// known.
pub fn sound_range(sound: i64) -> Option<RangeInclusive<i64>> {
    let found = SOUND_RANGES.iter().find(|range| range.sounds.contains(&sound));
    found.map(|range| range.notes.clone())
}

/// Whether the instrument of a General MIDI sound plays a note; so for a sound whose range is not known.
pub fn is_in_range(sound: i64, note: i64) -> bool {
    sound_range(sound).is_none_or(|range| range.contains(&note))
}
