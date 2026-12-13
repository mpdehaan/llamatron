// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every scale type and chord type by each name a file may use for it, with the name it is known by and its
//! semitones above the root, read from the shapes' own files.

use llamatron_strings::labels;

use crate::fundamentals::tables::scale_shapes;

/// A scale type by one name a file may use for it: the name it is known by, its semitones above the root, and a
/// shorter name a page shows it by where its words are too long.
#[derive(Debug)]
pub(crate) struct ScaleTypeEntry {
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
        ScaleTypeEntry { name, member, shape, short: None }
    }

    const fn shortened(self, short: &'static str) -> ScaleTypeEntry {
        ScaleTypeEntry { short: Some(short), ..self }
    }

    /// The name a file may write, in capitals.
    pub(crate) fn name(&self) -> &'static str {
        self.name
    }

    /// The name of the scale type the name stands for, in capitals; an alias's member.
    pub(crate) fn member(&self) -> &'static str {
        self.member
    }

    pub(crate) fn shape(&self) -> &'static [i64] {
        self.shape
    }

    /// The shorter name a page shows the scale type by; None where its words are shown.
    pub(crate) fn short(&self) -> Option<&'static str> {
        self.short
    }

    /// Whether the name is the scale type's own and not an alias.
    pub(crate) fn is_member(&self) -> bool {
        self.name == self.member
    }
}

pub(crate) static SCALE_TYPES: &[ScaleTypeEntry] = &[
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
    ScaleTypeEntry::new("HARMONIC_MINOR", "HARMONIC_MINOR", scale_shapes::HARMONIC_MINOR),
    ScaleTypeEntry::new("MELODIC_MINOR", "MELODIC_MINOR", scale_shapes::MELODIC_MINOR),
    ScaleTypeEntry::new("HARMONIC_MAJOR", "HARMONIC_MAJOR", scale_shapes::HARMONIC_MAJOR),
    ScaleTypeEntry::new("MAJOR_PENTATONIC", "MAJOR_PENTATONIC", scale_shapes::MAJOR_PENTATONIC),
    ScaleTypeEntry::new("MINOR_PENTATONIC", "MINOR_PENTATONIC", scale_shapes::MINOR_PENTATONIC),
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
    ScaleTypeEntry::new("LYDIAN_AUGMENTED", "LYDIAN_AUGMENTED", scale_shapes::LYDIAN_AUGMENTED),
    ScaleTypeEntry::new("LYDIAN_DOMINANT", "LYDIAN_DOMINANT", scale_shapes::LYDIAN_DOMINANT)
        .shortened(labels::MSG_LYDIAN_DOMINANT_SHORT_NAME),
    ScaleTypeEntry::new("MIXOLYDIAN_FLAT6", "MIXOLYDIAN_FLAT6", scale_shapes::MIXOLYDIAN_FLAT6),
    ScaleTypeEntry::new("LOCRIAN_NATURAL2", "LOCRIAN_NATURAL2", scale_shapes::LOCRIAN_NATURAL2),
    ScaleTypeEntry::new("ALTERED", "ALTERED", scale_shapes::ALTERED),
    ScaleTypeEntry::new("BEBOP_DOMINANT", "BEBOP_DOMINANT", scale_shapes::BEBOP_DOMINANT)
        .shortened(labels::MSG_BEBOP_DOMINANT_SHORT_NAME),
    ScaleTypeEntry::new("BEBOP_MAJOR", "BEBOP_MAJOR", scale_shapes::BEBOP_MAJOR),
    ScaleTypeEntry::new("PROMETHEUS", "PROMETHEUS", scale_shapes::PROMETHEUS),
    ScaleTypeEntry::new("PHRYGIAN_DOMINANT", "PHRYGIAN_DOMINANT", scale_shapes::PHRYGIAN_DOMINANT)
        .shortened(labels::MSG_PHRYGIAN_DOMINANT_SHORT_NAME),
    ScaleTypeEntry::new("DOUBLE_HARMONIC", "DOUBLE_HARMONIC", scale_shapes::DOUBLE_HARMONIC),
    ScaleTypeEntry::new("HUNGARIAN_MINOR", "HUNGARIAN_MINOR", scale_shapes::HUNGARIAN_MINOR),
    ScaleTypeEntry::new("HUNGARIAN_MAJOR", "HUNGARIAN_MAJOR", scale_shapes::HUNGARIAN_MAJOR),
    ScaleTypeEntry::new("UKRAINIAN_DORIAN", "UKRAINIAN_DORIAN", scale_shapes::UKRAINIAN_DORIAN),
    ScaleTypeEntry::new("PERSIAN", "PERSIAN", scale_shapes::PERSIAN),
    ScaleTypeEntry::new("NEAPOLITAN_MINOR", "NEAPOLITAN_MINOR", scale_shapes::NEAPOLITAN_MINOR),
    ScaleTypeEntry::new("NEAPOLITAN_MAJOR", "NEAPOLITAN_MAJOR", scale_shapes::NEAPOLITAN_MAJOR),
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
