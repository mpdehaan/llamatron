// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the lines a player plays because of the tune: the lead's responses, with every rhythm of them,
//! and harmony.

use llamatron_strings::traits::{
    MSG_CLASH_NO_TUNE, MSG_TRAIT_END_OF_PHRASE, MSG_TRAIT_FALLING, MSG_TRAIT_RISING,
    MSG_TRAIT_SHORT_PICKUP, MSG_TRAIT_SILENT,
};

use crate::band::{hit, HitTone, Way, STATE_COUNT};
use crate::touch::Touch;
use crate::traits::lines::{EIGHTH, FOUR, QUARTER, THREE, THREE_AND};
use crate::traits::rhythm::{Rhythm, RhythmContent};
use crate::traits::{tune, Clash, OfferedTrait, Subject, Trait, TraitRow, TraitShape};

/// A guitar or saxophone replies in the tune's gaps.
pub static LEAD_ANSWERS: Trait = Trait {
    number: 136,
    key: "second_lines.lead_answers",
    shape: TraitShape::OneOf(TraitRow::AnsweredBy),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &tune::NO_TUNE_OVER_THE_GROOVE, reason: MSG_CLASH_NO_TUNE }],
};

/// The horns reply to each line with two or three notes.
pub static HORNS_ANSWER: Trait = Trait {
    number: 137,
    key: "second_lines.horns_answer",
    shape: TraitShape::OneOf(TraitRow::AnsweredBy),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &tune::NO_TUNE_OVER_THE_GROOVE, reason: MSG_CLASH_NO_TUNE }],
};

/// A second line a third or a sixth from the tune, moving with it.
pub static HARMONY_LINE: Trait = Trait {
    number: 138,
    key: "second_lines.harmony_line",
    shape: TraitShape::OneOf(TraitRow::Harmony),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &tune::NO_TUNE_OVER_THE_GROOVE, reason: MSG_CLASH_NO_TUNE }],
};

/// Two or three close parts moving with the tune.
pub static STACKED_HARMONY: Trait = Trait {
    number: 139,
    key: "second_lines.stacked_harmony",
    shape: TraitShape::OneOf(TraitRow::Harmony),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &tune::NO_TUNE_OVER_THE_GROOVE, reason: MSG_CLASH_NO_TUNE }],
};

/// Two guitars play one tune a third apart (a third above, a sixth under).
pub static TWIN_LEAD_LINES: Trait = Trait {
    number: 140,
    key: "second_lines.twin_lead_lines",
    shape: TraitShape::OneOf(TraitRow::Harmony),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &tune::NO_TUNE_OVER_THE_GROOVE, reason: MSG_CLASH_NO_TUNE }],
};

/// A second instrument plays the tune an octave away.
pub static TUNE_IN_OCTAVES: Trait = Trait {
    number: 141,
    key: "second_lines.tune_in_octaves",
    shape: TraitShape::OneOf(TraitRow::Harmony),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &tune::NO_TUNE_OVER_THE_GROOVE, reason: MSG_CLASH_NO_TUNE }],
};

/// The hook's last notes again, a bar later, on another instrument.
pub static ECHO_OF_THE_HOOK: Trait = Trait {
    number: 142,
    key: "second_lines.echo_of_the_hook",
    shape: TraitShape::Switch(Subject::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &tune::NO_TUNE_OVER_THE_GROOVE, reason: MSG_CLASH_NO_TUNE }],
};

/// Clipped riffs by both at once, or one answering the other.
pub static GUITAR_AND_ORGAN_TOGETHER: Trait = Trait {
    number: 143,
    key: "second_lines.guitar_and_organ_together",
    shape: TraitShape::OneOf(TraitRow::AnsweredBy),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Two notes a sixth or a third apart that slide by step in the gaps.
pub static SLIDING_SIXTHS: Trait = Trait {
    number: 144,
    key: "second_lines.sliding_sixths",
    shape: TraitShape::OneOf(TraitRow::Harmony),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &tune::NO_TUNE_OVER_THE_GROOVE, reason: MSG_CLASH_NO_TUNE }],
};

/// Short string chords reply to the tune.
pub static STRINGS_ANSWER: Trait = Trait {
    number: 145,
    key: "second_lines.strings_answer",
    shape: TraitShape::OneOf(TraitRow::AnsweredBy),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &tune::NO_TUNE_OVER_THE_GROOVE, reason: MSG_CLASH_NO_TUNE }],
};

/// The lead plays the riff's notes high above it.
pub static LEAD_FOLLOWS_THE_RIFF: Trait = Trait {
    number: 228,
    key: "second_lines.lead_follows_the_riff",
    shape: TraitShape::OneOf(TraitRow::Harmony),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The top note of the chord figure in each bar is the tune's note of that bar.
pub static CHORD_FIGURE_TRACES_THE_TUNE: Trait = Trait {
    number: 246,
    key: "second_lines.chord_figure_traces_the_tune",
    shape: TraitShape::Switch(Subject::Keyboard),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A response at the bar's end.
pub static END_OF_PHRASE: Trait = Trait {
    number: 280,
    key: "second_lines.end_of_phrase",
    shape: TraitShape::OneOf(TraitRow::Response),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_END_OF_PHRASE,
        heard: None,
        rhythms: [&ANSWER_AT_THE_END; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A response that climbs.
pub static RISING: Trait = Trait {
    number: 281,
    key: "second_lines.rising",
    shape: TraitShape::OneOf(TraitRow::Response),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_RISING,
        heard: None,
        rhythms: [&ANSWER_RISING; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A response that falls.
pub static FALLING: Trait = Trait {
    number: 282,
    key: "second_lines.falling",
    shape: TraitShape::OneOf(TraitRow::Response),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_FALLING,
        heard: None,
        rhythms: [&ANSWER_FALLING; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A few quick notes into the next bar.
pub static SHORT_PICKUP: Trait = Trait {
    number: 283,
    key: "second_lines.short_pickup",
    shape: TraitShape::OneOf(TraitRow::Response),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SHORT_PICKUP,
        heard: None,
        rhythms: [&LITTLE_RUN_UP; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Nothing played.
pub static SILENT: Trait = Trait {
    number: 284,
    key: "second_lines.silent",
    shape: TraitShape::OneOf(TraitRow::Response),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SILENT,
        heard: None,
        rhythms: [&OUT; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A held note at the bar's end, where the tune has landed: the lead's answer.
pub(crate) static ANSWER_AT_THE_END: Rhythm = Rhythm {
    key: "second_lines.answer_at_the_end",
    of: &END_OF_PHRASE,
    name: None,
    played: RhythmContent::Line(
        Way { hits: &[hit(FOUR, QUARTER, HitTone::Octave, Touch::Plain)] },
        None,
    ),
};

/// The fifth then the octave, rising into the next bar: a fuller answer.
pub(crate) static ANSWER_RISING: Rhythm = Rhythm {
    key: "second_lines.answer_rising",
    of: &RISING,
    name: None,
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(THREE, QUARTER, HitTone::Fifth, Touch::Plain),
                hit(FOUR, QUARTER, HitTone::Octave, Touch::Accent),
            ],
        },
        None,
    ),
};

/// The octave then the fifth, falling back toward the tune: an answer that settles.
pub(crate) static ANSWER_FALLING: Rhythm = Rhythm {
    key: "second_lines.answer_falling",
    of: &FALLING,
    name: None,
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(THREE, QUARTER, HitTone::Octave, Touch::Accent),
                hit(FOUR, QUARTER, HitTone::Fifth, Touch::Plain),
            ],
        },
        None,
    ),
};

/// The fifth, the sixth and the octave run up in the bar's second half: the retired sixties template's flute
/// figure.
pub(crate) static LITTLE_RUN_UP: Rhythm = Rhythm {
    key: "second_lines.little_run_up",
    of: &SHORT_PICKUP,
    name: None,
    played: RhythmContent::Line(
        Way {
            hits: &[
                hit(THREE, EIGHTH, HitTone::Fifth, Touch::Soft),
                hit(THREE_AND, EIGHTH, HitTone::Sixth, Touch::Plain),
                hit(FOUR, QUARTER, HitTone::Octave, Touch::Accent),
            ],
        },
        None,
    ),
};

/// Nothing played.
pub(crate) static OUT: Rhythm =
    Rhythm { key: "second_lines.out", of: &SILENT, name: None, played: RhythmContent::Silent };
