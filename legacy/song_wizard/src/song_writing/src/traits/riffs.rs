// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of riffs and figures.

use llamatron_strings::traits::{MSG_CLASH_DARK_NOTES, MSG_CLASH_NO_NOTE_TO_LOWER};

use crate::traits::{scale, Clash, Subject, Trait, TraitRow, TraitShape};

/// A figure of one or two bars that the song is known by.
pub static GUITAR_RIFF_AS_THE_MAIN_IDEA: Trait = Trait {
    number: 105,
    key: "riffs.guitar_riff_as_the_main_idea",
    shape: TraitShape::OneOf(TraitRow::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A beat of silence inside the riff that the drums fill.
pub static HOLE_IN_THE_RIFF: Trait = Trait {
    number: 107,
    key: "riffs.hole_in_the_riff",
    shape: TraitShape::Switch(Subject::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Three or four notes, each a beat or longer.
pub static SLOW_RIFF: Trait = Trait {
    number: 109,
    key: "riffs.slow_riff",
    shape: TraitShape::OneOf(TraitRow::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A riff that goes between power chords and single low notes.
pub static CHORDS_AND_SINGLE_NOTES_MIXED: Trait = Trait {
    number: 110,
    key: "riffs.chords_and_single_notes_mixed",
    shape: TraitShape::OneOf(TraitRow::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// One or two bars on three to five pitches, through drive.
pub static LOW_DRIVEN_SYNTH_RIFF: Trait = Trait {
    number: 111,
    key: "riffs.low_driven_synth_riff",
    shape: TraitShape::OneOf(TraitRow::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A short synth figure the song is known by.
pub static KEYBOARD_HOOK_FIGURE: Trait = Trait {
    number: 112,
    key: "riffs.keyboard_hook_figure",
    shape: TraitShape::OneOf(TraitRow::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// One or two pitches in one rhythm for the whole track.
pub static LOOP_THAT_NEVER_CHANGES_ITS_NOTES: Trait = Trait {
    number: 113,
    key: "riffs.loop_that_never_changes_its_notes",
    shape: TraitShape::OneOf(TraitRow::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[
        Clash { with: &scale::BLUE_NOTES, reason: MSG_CLASH_NO_NOTE_TO_LOWER },
        Clash { with: &scale::CRUSHED_THIRD, reason: MSG_CLASH_NO_NOTE_TO_LOWER },
    ],
};

/// A figure 3, 5 or 7 steps long that turns against the bar of 16.
pub static FIGURE_OF_ODD_LENGTH: Trait = Trait {
    number: 114,
    key: "riffs.figure_of_odd_length",
    shape: TraitShape::OneOf(TraitRow::RiffLength),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Loud strokes grouped three, three and two, in a hook, a riff's accents, the hats or a cut.
pub static THREE_THREE_TWO: Trait = Trait {
    number: 115,
    key: "riffs.three_three_two",
    shape: TraitShape::Switch(Subject::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A sixteenth line whose sound opens and closes as it runs.
pub static SQUELCHING_LINE: Trait = Trait {
    number: 116,
    key: "riffs.squelching_line",
    shape: TraitShape::OneOf(TraitRow::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The guitar plays a low riff where it would otherwise strum or chug.
pub static RIFF_UNDER_THE_TUNE: Trait = Trait {
    number: 117,
    key: "riffs.riff_under_the_tune",
    shape: TraitShape::OneOf(TraitRow::GuitarPart),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// One or two notes, like a shout, every few bars.
pub static SHORT_THROWN_IN_FIGURE: Trait = Trait {
    number: 118,
    key: "riffs.short_thrown_in_figure",
    shape: TraitShape::Switch(Subject::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Power chords a half step from the home chord, as passing strokes in a riff.
pub static CHORDS_THAT_CRAWL_BY_HALF_STEPS: Trait = Trait {
    number: 232,
    key: "riffs.chords_that_crawl_by_half_steps",
    shape: TraitShape::Switch(Subject::Riff),
    offered: None,
    goes_with: &[],
    clashes: &[Clash { with: &scale::MAJOR_FIVE_NOTE_SCALE, reason: MSG_CLASH_DARK_NOTES }],
};
