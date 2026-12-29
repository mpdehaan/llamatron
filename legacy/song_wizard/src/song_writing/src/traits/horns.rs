// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the horns, the strings and the backing voices, and every line of a bar they play.

use llamatron_strings::traits::{
    MSG_HEARD_HORNS_BACKGROUND_RIFF, MSG_HEARD_HORNS_STABS, MSG_HEARD_HORNS_SUSTAINED_CHORDS,
    MSG_RHYTHM_BEAT_1, MSG_RHYTHM_HALF_NOTES, MSG_RHYTHM_INTO_BEAT_3, MSG_RHYTHM_INTO_BEAT_4,
    MSG_RHYTHM_QUARTER_NOTES, MSG_RHYTHM_WHOLE_NOTES, MSG_TRAIT_BACKGROUND_RIFF,
    MSG_TRAIT_CALL_AND_RESPONSE, MSG_TRAIT_HIGH_SUSTAINED_CHORDS, MSG_TRAIT_SILENT,
    MSG_TRAIT_STABS, MSG_TRAIT_SUSTAINED_CHORDS,
};

use crate::band::{hit, HitTone, Way, STATE_COUNT};
use crate::touch::Touch;
use crate::traits::lines::{
    CHORD_ON_ONE_BAR, DOTTED_QUARTER, EIGHTH, FOUR, HIGH_TRIAD_HELD_BAR, ONE_AND, QUARTER, THREE,
    THREE_AND, TRIAD_HALVES_BAR, TRIAD_HELD_BAR, TRIAD_QUARTERS_BAR, TWO, TWO_AND,
};
use crate::traits::rhythm::{Rhythm, RhythmContent};
use crate::traits::{OfferedTrait, Subject, Trait, TraitRow, TraitShape};

/// Short loud chords from the horns on accents.
pub static STABS: Trait = Trait {
    number: 100,
    key: "horns.stabs",
    shape: TraitShape::OneOf(TraitRow::HornPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_STABS,
        heard: Some(MSG_HEARD_HORNS_STABS),
        rhythms: [&HORN_PUSH_TO_THREE, &HORN_PUSH_TO_THREE, &HORN_ANSWER_LATE, &HORN_PUSH_TO_THREE],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A figure of one or two bars that the horns repeat over the changes.
pub static BACKGROUND_RIFF: Trait = Trait {
    number: 101,
    key: "horns.background_riff",
    shape: TraitShape::OneOf(TraitRow::HornPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_BACKGROUND_RIFF,
        heard: Some(MSG_HEARD_HORNS_BACKGROUND_RIFF),
        rhythms: [&HORN_RIFF; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// All the horns play one line together.
pub static HORNS_IN_UNISON_LINES: Trait = Trait {
    number: 102,
    key: "horns.horns_in_unison_lines",
    shape: TraitShape::OneOf(TraitRow::HornPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A hard start, a drop to soft, then a rise into the next downbeat.
pub static HORNS_THAT_SWELL: Trait = Trait {
    number: 103,
    key: "horns.horns_that_swell",
    shape: TraitShape::Switch(Subject::Horns),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A slow line high above the band.
pub static STRINGS_IN_LONG_HIGH_LINES: Trait = Trait {
    number: 104,
    key: "horns.strings_in_long_high_lines",
    shape: TraitShape::OneOf(TraitRow::HornPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A harmonica through an amplifier, playing riffs and answers.
pub static HARMONICA_LIKE_A_HORN: Trait = Trait {
    number: 207,
    key: "horns.harmonica_like_a_horn",
    shape: TraitShape::OneOf(TraitRow::HornPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Bell-like notes and high strings over the band.
pub static VIBRAPHONE_AND_STRINGS_ABOVE: Trait = Trait {
    number: 221,
    key: "horns.vibraphone_and_strings_above",
    shape: TraitShape::OneOf(TraitRow::HornPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Sustained horn chords under the tune.
pub static SUSTAINED_CHORDS: Trait = Trait {
    number: 224,
    key: "horns.sustained_chords",
    shape: TraitShape::OneOf(TraitRow::HornPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SUSTAINED_CHORDS,
        heard: Some(MSG_HEARD_HORNS_SUSTAINED_CHORDS),
        rhythms: [&TRIAD_HELD, &TRIAD_HELD, &TRIAD_QUARTERS, &TRIAD_QUARTERS],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A chord an octave up, sounding through the bar.
pub static HIGH_SUSTAINED_CHORDS: Trait = Trait {
    number: 277,
    key: "horns.high_sustained_chords",
    shape: TraitShape::OneOf(TraitRow::HornPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_HIGH_SUSTAINED_CHORDS,
        heard: None,
        rhythms: [&HIGH_TRIAD_HELD; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Chords in the bar's second half, answering its first.
pub static CALL_AND_RESPONSE: Trait = Trait {
    number: 278,
    key: "horns.call_and_response",
    shape: TraitShape::OneOf(TraitRow::HornPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_CALL_AND_RESPONSE,
        heard: None,
        rhythms: [&VOICES_ANSWER; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Nothing played.
pub static SILENT: Trait = Trait {
    number: 279,
    key: "horns.silent",
    shape: TraitShape::OneOf(TraitRow::HornPart),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SILENT,
        heard: None,
        rhythms: [&OUT; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A chord held through the bar.
pub(crate) static TRIAD_HELD: Rhythm = Rhythm {
    key: "horns.triad_held",
    of: &SUSTAINED_CHORDS,
    name: Some(MSG_RHYTHM_WHOLE_NOTES),
    played: RhythmContent::Line(TRIAD_HELD_BAR, None),
};

/// A chord held for half the bar and struck again on three.
pub(crate) static TRIAD_HALVES: Rhythm = Rhythm {
    key: "horns.triad_halves",
    of: &SUSTAINED_CHORDS,
    name: Some(MSG_RHYTHM_HALF_NOTES),
    played: RhythmContent::Line(TRIAD_HALVES_BAR, None),
};

/// The chord on every beat: the retired templates' "organ held", which strikes it in quarters.
pub(crate) static TRIAD_QUARTERS: Rhythm = Rhythm {
    key: "horns.triad_quarters",
    of: &SUSTAINED_CHORDS,
    name: Some(MSG_RHYTHM_QUARTER_NOTES),
    played: RhythmContent::Line(TRIAD_QUARTERS_BAR, None),
};

/// A chord an octave up held through the bar, struck harder.
pub(crate) static HIGH_TRIAD_HELD: Rhythm = Rhythm {
    key: "horns.high_triad_held",
    of: &HIGH_SUSTAINED_CHORDS,
    name: None,
    played: RhythmContent::Line(HIGH_TRIAD_HELD_BAR, None),
};

/// One short chord on the first beat, the rest of the bar left open: a stab.
pub(crate) static HORN_STAB_ON_ONE: Rhythm = Rhythm {
    key: "horns.horn_stab_on_one",
    of: &STABS,
    name: Some(MSG_RHYTHM_BEAT_1),
    played: RhythmContent::Line(CHORD_ON_ONE_BAR, None),
};

/// A short chord on the and of two and a longer one on three: the retired templates' horns answering.
pub(crate) static HORN_PUSH_TO_THREE: Rhythm = Rhythm {
    key: "horns.horn_push_to_three",
    of: &STABS,
    name: Some(MSG_RHYTHM_INTO_BEAT_3),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(TWO_AND, EIGHTH, HitTone::Triad, Touch::Accent),
                hit(THREE, QUARTER, HitTone::Triad, Touch::Plain),
            ],
        },
        None,
    ),
};

/// A short chord on the and of three and a held one on four, answering the line before.
pub(crate) static HORN_ANSWER_LATE: Rhythm = Rhythm {
    key: "horns.horn_answer_late",
    of: &STABS,
    name: Some(MSG_RHYTHM_INTO_BEAT_4),
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(THREE_AND, EIGHTH, HitTone::HighTriad, Touch::Accent),
                hit(FOUR, QUARTER, HitTone::HighTriad, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The horns' riff: a short chord on the and of one pushing into a longer one on two, the retired template's
/// "horn riffs" with its twelve eighths a bar written as eight.
pub(crate) static HORN_RIFF: Rhythm = Rhythm {
    key: "horns.horn_riff",
    of: &BACKGROUND_RIFF,
    name: None,
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(ONE_AND, EIGHTH, HitTone::Triad, Touch::Accent),
                hit(TWO, DOTTED_QUARTER, HitTone::Triad, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The voices answering in the bar's second half, two short chords and a held one: the retired templates'
/// "answering" voices.
pub(crate) static VOICES_ANSWER: Rhythm = Rhythm {
    key: "horns.voices_answer",
    of: &CALL_AND_RESPONSE,
    name: None,
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(THREE, EIGHTH, HitTone::Triad, Touch::Plain),
                hit(THREE_AND, EIGHTH, HitTone::Triad, Touch::Plain),
                hit(FOUR, QUARTER, HitTone::Triad, Touch::Accent),
            ],
        },
        None,
    ),
};

/// Nothing played.
pub(crate) static OUT: Rhythm =
    Rhythm { key: "horns.out", of: &SILENT, name: None, played: RhythmContent::Silent };
