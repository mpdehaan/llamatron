// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the notes a tune, a riff and a solo are made of.

use llamatron_strings::traits::{
    MSG_CLASH_DARK_NOTES, MSG_CLASH_HALF_STEP, MSG_CLASH_NO_NOTE_TO_LOWER,
};

use crate::traits::{riffs, Clash, Subject, Trait, TraitRow, TraitShape};

/// A lowered third and seventh in the tune over major chords (a few, many).
pub static BLUE_NOTES: Trait = Trait {
    number: 156,
    key: "scale.blue_notes",
    shape: TraitShape::HowMuch(Subject::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[Clash {
        with: &riffs::LOOP_THAT_NEVER_CHANGES_ITS_NOTES,
        reason: MSG_CLASH_NO_NOTE_TO_LOWER,
    }],
};

/// Tune and riffs on five notes of the minor scale.
pub static MINOR_FIVE_NOTE_SCALE: Trait = Trait {
    number: 157,
    key: "scale.minor_five_note_scale",
    shape: TraitShape::OneOf(TraitRow::TuneScale),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &RAISED_SEVENTH_IN_MINOR, reason: MSG_CLASH_HALF_STEP }],
};

/// The tune on five notes of the major scale.
pub static MAJOR_FIVE_NOTE_SCALE: Trait = Trait {
    number: 158,
    key: "scale.major_five_note_scale",
    shape: TraitShape::OneOf(TraitRow::TuneScale),
    offered: None,
    goes_with: &[],
    clashes: &[
        Clash { with: &LOWERED_FIFTH, reason: MSG_CLASH_DARK_NOTES },
        Clash { with: &LOWERED_SECOND, reason: MSG_CLASH_DARK_NOTES },
        Clash { with: &riffs::CHORDS_THAT_CRAWL_BY_HALF_STEPS, reason: MSG_CLASH_DARK_NOTES },
    ],
};

/// The note between the fourth and the fifth, as a passing or leaning note.
pub static LOWERED_FIFTH: Trait = Trait {
    number: 159,
    key: "scale.lowered_fifth",
    shape: TraitShape::Switch(Subject::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &MAJOR_FIVE_NOTE_SCALE, reason: MSG_CLASH_DARK_NOTES }],
};

/// The note a half step above home, in the riff, the bass or a chord's move.
pub static LOWERED_SECOND: Trait = Trait {
    number: 160,
    key: "scale.lowered_second",
    shape: TraitShape::Switch(Subject::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &MAJOR_FIVE_NOTE_SCALE, reason: MSG_CLASH_DARK_NOTES }],
};

/// Riff notes a half step above or below a chord note.
pub static HALF_STEP_NEIGHBORS: Trait = Trait {
    number: 161,
    key: "scale.half_step_neighbors",
    shape: TraitShape::Switch(Subject::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A raised sixth in a minor tune, or a major fourth chord in a minor key.
pub static NATURAL_SIXTH_IN_MINOR: Trait = Trait {
    number: 162,
    key: "scale.natural_sixth_in_minor",
    shape: TraitShape::Switch(Subject::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The lowered third struck just before the major third.
pub static CRUSHED_THIRD: Trait = Trait {
    number: 163,
    key: "scale.crushed_third",
    shape: TraitShape::Switch(Subject::Lead),
    offered: None,
    goes_with: &[],
    clashes: &[Clash {
        with: &riffs::LOOP_THAT_NEVER_CHANGES_ITS_NOTES,
        reason: MSG_CLASH_NO_NOTE_TO_LOWER,
    }],
};

/// The note a half step under home, at the ends of phrases and in solos.
pub static RAISED_SEVENTH_IN_MINOR: Trait = Trait {
    number: 231,
    key: "scale.raised_seventh_in_minor",
    shape: TraitShape::Switch(Subject::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &MINOR_FIVE_NOTE_SCALE, reason: MSG_CLASH_HALF_STEP }],
};
