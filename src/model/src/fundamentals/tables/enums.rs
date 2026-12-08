// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every scale type and chord type by each name a file may use for it, with the name it is known by and its
//! semitones above the root, read from the shapes' own files.

use llamatron_strings::labels;

use crate::fundamentals::tables::{chord_shapes, scale_shapes};

/// A scale type by one name a file may use for it: the name it is known by, its semitones above the root, and a
/// shorter name a page shows it by where its words are too long.
#[derive(Debug)]
pub struct ScaleTypeEntry {
    name: &'static str,
    member: &'static str,
    shape: &'static [i64],
    short: Option<&'static str>,
}

impl ScaleTypeEntry {
    const fn new(
        name: &'static str,
        member: &'static str,
        shape: &'static [i64],
    ) -> ScaleTypeEntry {
        ScaleTypeEntry {
            name,
            member,
            shape,
            short: None,
        }
    }

    const fn shortened(self, short: &'static str) -> ScaleTypeEntry {
        ScaleTypeEntry {
            short: Some(short),
            ..self
        }
    }

    /// The name a file may write, in capitals.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The name of the scale type the name stands for, in capitals; an alias's member.
    pub fn member(&self) -> &'static str {
        self.member
    }

    pub fn shape(&self) -> &'static [i64] {
        self.shape
    }

    /// The shorter name a page shows the scale type by; None where its words are shown.
    pub fn short(&self) -> Option<&'static str> {
        self.short
    }

    /// Whether the name is the scale type's own and not an alias.
    pub fn is_member(&self) -> bool {
        self.name == self.member
    }
}

pub static SCALE_TYPES: &[ScaleTypeEntry] = &[
    ScaleTypeEntry::new("MAJOR", "MAJOR", scale_shapes::MAJOR),
    ScaleTypeEntry::new("IONIAN", "MAJOR", scale_shapes::IONIAN),
    ScaleTypeEntry::new("DORIAN", "DORIAN", scale_shapes::DORIAN),
    ScaleTypeEntry::new("PHRYGIAN", "PHRYGIAN", scale_shapes::PHRYGIAN),
    ScaleTypeEntry::new("LYDIAN", "LYDIAN", scale_shapes::LYDIAN),
    ScaleTypeEntry::new("MIXOLYDIAN", "MIXOLYDIAN", scale_shapes::MIXOLYDIAN),
    ScaleTypeEntry::new("MINOR", "MINOR", scale_shapes::MINOR),
    ScaleTypeEntry::new("AEOLIAN", "MINOR", scale_shapes::AEOLIAN),
    ScaleTypeEntry::new("NATURAL_MINOR", "MINOR", scale_shapes::NATURAL_MINOR),
    ScaleTypeEntry::new("LOCRIAN", "LOCRIAN", scale_shapes::LOCRIAN),
    ScaleTypeEntry::new(
        "HARMONIC_MINOR",
        "HARMONIC_MINOR",
        scale_shapes::HARMONIC_MINOR,
    ),
    ScaleTypeEntry::new(
        "MELODIC_MINOR",
        "MELODIC_MINOR",
        scale_shapes::MELODIC_MINOR,
    ),
    ScaleTypeEntry::new(
        "HARMONIC_MAJOR",
        "HARMONIC_MAJOR",
        scale_shapes::HARMONIC_MAJOR,
    ),
    ScaleTypeEntry::new(
        "MAJOR_PENTATONIC",
        "MAJOR_PENTATONIC",
        scale_shapes::MAJOR_PENTATONIC,
    ),
    ScaleTypeEntry::new(
        "MINOR_PENTATONIC",
        "MINOR_PENTATONIC",
        scale_shapes::MINOR_PENTATONIC,
    ),
    ScaleTypeEntry::new("BLUES", "BLUES", scale_shapes::BLUES),
    ScaleTypeEntry::new("MAJOR_BLUES", "MAJOR_BLUES", scale_shapes::MAJOR_BLUES),
    ScaleTypeEntry::new("CHROMATIC", "CHROMATIC", scale_shapes::CHROMATIC),
    ScaleTypeEntry::new("WHOLE_TONE", "WHOLE_TONE", scale_shapes::WHOLE_TONE),
    ScaleTypeEntry::new(
        "WHOLE_HALF_DIMINISHED",
        "WHOLE_HALF_DIMINISHED",
        scale_shapes::WHOLE_HALF_DIMINISHED,
    )
    .shortened(labels::MSG_WHOLE_HALF_DIMINISHED_SHORT_NAME),
    ScaleTypeEntry::new(
        "HALF_WHOLE_DIMINISHED",
        "HALF_WHOLE_DIMINISHED",
        scale_shapes::HALF_WHOLE_DIMINISHED,
    )
    .shortened(labels::MSG_HALF_WHOLE_DIMINISHED_SHORT_NAME),
    ScaleTypeEntry::new("AUGMENTED", "AUGMENTED", scale_shapes::AUGMENTED),
    ScaleTypeEntry::new("DORIAN_FLAT2", "DORIAN_FLAT2", scale_shapes::DORIAN_FLAT2),
    ScaleTypeEntry::new(
        "LYDIAN_AUGMENTED",
        "LYDIAN_AUGMENTED",
        scale_shapes::LYDIAN_AUGMENTED,
    ),
    ScaleTypeEntry::new(
        "LYDIAN_DOMINANT",
        "LYDIAN_DOMINANT",
        scale_shapes::LYDIAN_DOMINANT,
    )
    .shortened(labels::MSG_LYDIAN_DOMINANT_SHORT_NAME),
    ScaleTypeEntry::new(
        "MIXOLYDIAN_FLAT6",
        "MIXOLYDIAN_FLAT6",
        scale_shapes::MIXOLYDIAN_FLAT6,
    ),
    ScaleTypeEntry::new(
        "LOCRIAN_NATURAL2",
        "LOCRIAN_NATURAL2",
        scale_shapes::LOCRIAN_NATURAL2,
    ),
    ScaleTypeEntry::new("ALTERED", "ALTERED", scale_shapes::ALTERED),
    ScaleTypeEntry::new(
        "BEBOP_DOMINANT",
        "BEBOP_DOMINANT",
        scale_shapes::BEBOP_DOMINANT,
    )
    .shortened(labels::MSG_BEBOP_DOMINANT_SHORT_NAME),
    ScaleTypeEntry::new("BEBOP_MAJOR", "BEBOP_MAJOR", scale_shapes::BEBOP_MAJOR),
    ScaleTypeEntry::new("PROMETHEUS", "PROMETHEUS", scale_shapes::PROMETHEUS),
    ScaleTypeEntry::new(
        "PHRYGIAN_DOMINANT",
        "PHRYGIAN_DOMINANT",
        scale_shapes::PHRYGIAN_DOMINANT,
    )
    .shortened(labels::MSG_PHRYGIAN_DOMINANT_SHORT_NAME),
    ScaleTypeEntry::new(
        "DOUBLE_HARMONIC",
        "DOUBLE_HARMONIC",
        scale_shapes::DOUBLE_HARMONIC,
    ),
    ScaleTypeEntry::new(
        "HUNGARIAN_MINOR",
        "HUNGARIAN_MINOR",
        scale_shapes::HUNGARIAN_MINOR,
    ),
    ScaleTypeEntry::new(
        "HUNGARIAN_MAJOR",
        "HUNGARIAN_MAJOR",
        scale_shapes::HUNGARIAN_MAJOR,
    ),
    ScaleTypeEntry::new(
        "UKRAINIAN_DORIAN",
        "UKRAINIAN_DORIAN",
        scale_shapes::UKRAINIAN_DORIAN,
    ),
    ScaleTypeEntry::new("PERSIAN", "PERSIAN", scale_shapes::PERSIAN),
    ScaleTypeEntry::new(
        "NEAPOLITAN_MINOR",
        "NEAPOLITAN_MINOR",
        scale_shapes::NEAPOLITAN_MINOR,
    ),
    ScaleTypeEntry::new(
        "NEAPOLITAN_MAJOR",
        "NEAPOLITAN_MAJOR",
        scale_shapes::NEAPOLITAN_MAJOR,
    ),
    ScaleTypeEntry::new("ENIGMATIC", "ENIGMATIC", scale_shapes::ENIGMATIC),
    ScaleTypeEntry::new("EGYPTIAN", "EGYPTIAN", scale_shapes::EGYPTIAN),
    ScaleTypeEntry::new("HIRAJOSHI", "HIRAJOSHI", scale_shapes::HIRAJOSHI),
    ScaleTypeEntry::new("IN_SEN", "IN_SEN", scale_shapes::IN_SEN),
    ScaleTypeEntry::new("IWATO", "IWATO", scale_shapes::IWATO),
    ScaleTypeEntry::new("KUMOI", "KUMOI", scale_shapes::KUMOI),
    ScaleTypeEntry::new("YO", "YO", scale_shapes::YO),
    ScaleTypeEntry::new("RYUKYU", "RYUKYU", scale_shapes::RYUKYU),
    ScaleTypeEntry::new("TODI", "TODI", scale_shapes::TODI),
    ScaleTypeEntry::new("MARWA", "MARWA", scale_shapes::MARWA),
    ScaleTypeEntry::new("PURVI", "PURVI", scale_shapes::PURVI),
];
pub static CHORD_TYPES: &[(&str, &str, &[i64])] = &[
    ("POWER", "POWER", chord_shapes::POWER),
    ("OCTAVE", "OCTAVE", chord_shapes::OCTAVE),
    ("MINOR_THIRD", "MINOR_THIRD", chord_shapes::MINOR_THIRD),
    ("MAJOR_THIRD", "MAJOR_THIRD", chord_shapes::MAJOR_THIRD),
    ("FOURTH", "FOURTH", chord_shapes::FOURTH),
    ("MINOR_SIXTH", "MINOR_SIXTH", chord_shapes::MINOR_SIXTH),
    ("MAJOR_SIXTH", "MAJOR_SIXTH", chord_shapes::MAJOR_SIXTH),
    ("MAJOR", "MAJOR", chord_shapes::MAJOR),
    ("MINOR", "MINOR", chord_shapes::MINOR),
    ("DIMINISHED", "DIMINISHED", chord_shapes::DIMINISHED),
    ("AUGMENTED", "AUGMENTED", chord_shapes::AUGMENTED),
    ("SUS2", "SUS2", chord_shapes::SUS2),
    ("SUS4", "SUS4", chord_shapes::SUS4),
    ("MAJOR6", "MAJOR6", chord_shapes::MAJOR6),
    ("MINOR6", "MINOR6", chord_shapes::MINOR6),
    ("DOMINANT7", "DOMINANT7", chord_shapes::DOMINANT7),
    ("MAJOR7", "MAJOR7", chord_shapes::MAJOR7),
    ("MINOR7", "MINOR7", chord_shapes::MINOR7),
    ("MINOR_MAJOR7", "MINOR_MAJOR7", chord_shapes::MINOR_MAJOR7),
    ("DIMINISHED7", "DIMINISHED7", chord_shapes::DIMINISHED7),
    (
        "HALF_DIMINISHED7",
        "HALF_DIMINISHED7",
        chord_shapes::HALF_DIMINISHED7,
    ),
    ("AUGMENTED7", "AUGMENTED7", chord_shapes::AUGMENTED7),
    (
        "AUGMENTED_MAJOR7",
        "AUGMENTED_MAJOR7",
        chord_shapes::AUGMENTED_MAJOR7,
    ),
    (
        "DOMINANT7_SUS4",
        "DOMINANT7_SUS4",
        chord_shapes::DOMINANT7_SUS4,
    ),
    ("ADD9", "ADD9", chord_shapes::ADD9),
    ("MINOR_ADD9", "MINOR_ADD9", chord_shapes::MINOR_ADD9),
    ("DOMINANT9", "DOMINANT9", chord_shapes::DOMINANT9),
    ("MAJOR9", "MAJOR9", chord_shapes::MAJOR9),
    ("MINOR9", "MINOR9", chord_shapes::MINOR9),
    ("DOMINANT11", "DOMINANT11", chord_shapes::DOMINANT11),
    ("MAJOR11", "MAJOR11", chord_shapes::MAJOR11),
    ("MINOR11", "MINOR11", chord_shapes::MINOR11),
    ("DOMINANT13", "DOMINANT13", chord_shapes::DOMINANT13),
    ("MAJOR13", "MAJOR13", chord_shapes::MAJOR13),
    ("MINOR13", "MINOR13", chord_shapes::MINOR13),
];
