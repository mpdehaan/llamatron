// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the tune.

use llamatron_strings::traits::MSG_CLASH_NO_TUNE;

use crate::traits::{second_lines, Clash, Subject, Trait, TraitRow, TraitShape};

/// A slow, singable tune above fast playing.
pub static LONG_NOTES_OVER_A_FAST_BAND: Trait = Trait {
    number: 119,
    key: "tune.long_notes_over_a_fast_band",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Each line of the chorus is the hook again.
pub static HOOK_ON_EVERY_LINE: Trait = Trait {
    number: 120,
    key: "tune.hook_on_every_line",
    shape: TraitShape::OneOf(TraitRow::LinePlan),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A line, the same line over the next chord, then an answering line.
pub static TWELVE_BAR_CALL: Trait = Trait {
    number: 121,
    key: "tune.twelve_bar_call",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A hook of two to five notes, then silence for the answer.
pub static TITLE_AND_ANSWER: Trait = Trait {
    number: 122,
    key: "tune.title_and_answer",
    shape: TraitShape::OneOf(TraitRow::LinePlan),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The hook's main note arrives early (a little, clearly).
pub static PUSHED_HOOK: Trait = Trait {
    number: 123,
    key: "tune.pushed_hook",
    shape: TraitShape::OneOf(TraitRow::TuneStart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Two to four notes on one or two pitches in under a bar, most of the bar empty.
pub static CHANT: Trait = Trait {
    number: 124,
    key: "tune.chant",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A sparse tune in threes, with a turn of several notes on one long note.
pub static TRIPLET_TUNE_WITH_TURNS: Trait = Trait {
    number: 125,
    key: "tune.triplet_tune_with_turns",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Long notes on the sixth, seventh or second; steps; one leap of a sixth.
pub static LONG_NOTES_OFF_THE_CHORD: Trait = Trait {
    number: 126,
    key: "tune.long_notes_off_the_chord",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Three even notes over two beats, climbing to a long high note.
pub static QUARTER_NOTE_TRIPLETS: Trait = Trait {
    number: 127,
    key: "tune.quarter_note_triplets",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A note longer than a bar, reached by a leap.
pub static FOUR_BAR_LINES_WITH_A_LONG_NOTE: Trait = Trait {
    number: 128,
    key: "tune.four_bar_lines_with_a_long_note",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Rhythm more than pitch; no falling close.
pub static REPEATED_NOTES: Trait = Trait {
    number: 129,
    key: "tune.repeated_notes",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Four lines, the title as the last, falling home.
pub static STATEMENT_AGAIN_DEPARTURE_TITLE: Trait = Trait {
    number: 130,
    key: "tune.statement_again_departure_title",
    shape: TraitShape::OneOf(TraitRow::LinePlan),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Verses low on few notes, choruses high and long.
pub static LOW_VERSE_HIGH_CHORUS: Trait = Trait {
    number: 131,
    key: "tune.low_verse_high_chorus",
    shape: TraitShape::OneOf(TraitRow::Contrast),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Notes of half a bar each, over eight bars.
pub static EIGHT_BAR_TUNE_IN_LONG_NOTES: Trait = Trait {
    number: 132,
    key: "tune.eight_bar_tune_in_long_notes",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A thin lead sound plays a tune from start to end.
pub static LEAD_TUNE_THROUGHOUT: Trait = Trait {
    number: 133,
    key: "tune.lead_tune_throughout",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A phrase, then silence for half the line.
pub static SHORT_PHRASES_WITH_ROOM: Trait = Trait {
    number: 134,
    key: "tune.short_phrases_with_room",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A short tune in the riff's gaps, resting on the lowered seventh.
pub static HOOK_THAT_ANSWERS_THE_RIFF: Trait = Trait {
    number: 135,
    key: "tune.hook_that_answers_the_riff",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A line's note arrives on the last third of the beat before.
pub static PUSHED_SWUNG_NOTE: Trait = Trait {
    number: 210,
    key: "tune.pushed_swung_note",
    shape: TraitShape::Switch(Subject::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Two or four narrow notes on the beats, never varied.
pub static CHANTED_HOOK_ON_THE_BEATS: Trait = Trait {
    number: 211,
    key: "tune.chanted_hook_on_the_beats",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The tune's figure again, a step lower each time, with leaning notes.
pub static SEQUENCES_THAT_STEP_DOWN: Trait = Trait {
    number: 215,
    key: "tune.sequences_that_step_down",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The tune moves in threes while the band plays in twos.
pub static TUNE_IN_TRIPLETS_OVER_A_STRAIGHT_BAND: Trait = Trait {
    number: 222,
    key: "tune.tune_in_triplets_over_a_straight_band",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Nothing a person could sing; the figure and how it changes are the main idea.
pub static NO_TUNE_OVER_THE_GROOVE: Trait = Trait {
    number: 243,
    key: "tune.no_tune_over_the_groove",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[
        Clash { with: &second_lines::LEAD_ANSWERS, reason: MSG_CLASH_NO_TUNE },
        Clash { with: &second_lines::HORNS_ANSWER, reason: MSG_CLASH_NO_TUNE },
        Clash { with: &second_lines::HARMONY_LINE, reason: MSG_CLASH_NO_TUNE },
        Clash { with: &second_lines::STACKED_HARMONY, reason: MSG_CLASH_NO_TUNE },
        Clash { with: &second_lines::TWIN_LEAD_LINES, reason: MSG_CLASH_NO_TUNE },
        Clash { with: &second_lines::TUNE_IN_OCTAVES, reason: MSG_CLASH_NO_TUNE },
        Clash { with: &second_lines::ECHO_OF_THE_HOOK, reason: MSG_CLASH_NO_TUNE },
        Clash { with: &second_lines::SLIDING_SIXTHS, reason: MSG_CLASH_NO_TUNE },
        Clash { with: &second_lines::STRINGS_ANSWER, reason: MSG_CLASH_NO_TUNE },
    ],
};

/// A short slow tune of three to five notes that returns once or twice, each time in another register.
pub static THEME_OF_A_FEW_LONG_NOTES_STATED_RARELY: Trait = Trait {
    number: 247,
    key: "tune.theme_of_a_few_long_notes_stated_rarely",
    shape: TraitShape::OneOf(TraitRow::Tune),
    offered: None,
    goes_with: &[],
    clashes: &[],
};
