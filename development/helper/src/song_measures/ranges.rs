// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lowest and the highest note each General MIDI sound's instrument can play, for the sounds the wizard's bands
//! use: a guitar from its lowest open string to its 24th fret, a bass from its lowest open string to its 24th fret, a
//! horn or a flute between the notes its player's parts are written in.

/// The sounds of a family of instruments, counted from 1, and the family's lowest and highest note in MIDI numbers.
struct InstrumentRange {
    sounds: (i64, i64),
    notes: (i64, i64),
}

const RANGES: [InstrumentRange; 9] = [
    // The pianos, and the clavinet with them, an 88-key keyboard.
    InstrumentRange {
        sounds: (1, 8),
        notes: (21, 108),
    },
    // The organs, a five-octave keyboard.
    InstrumentRange {
        sounds: (17, 24),
        notes: (36, 96),
    },
    // The guitars, from E2.
    InstrumentRange {
        sounds: (25, 32),
        notes: (40, 88),
    },
    // The basses, from E1.
    InstrumentRange {
        sounds: (33, 40),
        notes: (28, 67),
    },
    // The strings together, from the double basses to the violins.
    InstrumentRange {
        sounds: (41, 52),
        notes: (28, 103),
    },
    // The voices together, from the basses to the sopranos.
    InstrumentRange {
        sounds: (53, 55),
        notes: (40, 84),
    },
    // The brass together, from the trombone to the trumpet.
    InstrumentRange {
        sounds: (57, 64),
        notes: (40, 84),
    },
    // The saxophones together, from the baritone to the soprano.
    InstrumentRange {
        sounds: (65, 68),
        notes: (36, 88),
    },
    // The flutes.
    InstrumentRange {
        sounds: (73, 80),
        notes: (60, 98),
    },
];

/// The lowest and the highest note of a General MIDI sound's instrument; none for a sound no made song uses.
pub(super) fn range_of(sound: i64) -> Option<(i64, i64)> {
    let family = RANGES
        .iter()
        .find(|each| (each.sounds.0..=each.sounds.1).contains(&sound));
    family.map(|each| each.notes)
}

/// Whether a General MIDI sound's instrument can play a note; so for a sound with no range here.
pub(super) fn is_in_range(sound: i64, pitch: i64) -> bool {
    range_of(sound).is_none_or(|(lowest, highest)| (lowest..=highest).contains(&pitch))
}
