// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of solos and of the lead's manner.

use crate::traits::{Subject, Trait, TraitRow, TraitShape};

/// It starts low, speaks in two-bar phrases with rests, and climbs to its highest note at the end.
pub static SOLO_THAT_SINGS: Trait = Trait {
    number: 146,
    key: "solos.solo_that_sings",
    shape: TraitShape::OneOf(TraitRow::Solo),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The solo is the tune with added notes.
pub static TUNE_DECORATED: Trait = Trait {
    number: 147,
    key: "solos.tune_decorated",
    shape: TraitShape::OneOf(TraitRow::Solo),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// One short phrase again and again with small changes, strong from the first bar.
pub static ONE_LICK_REPEATED: Trait = Trait {
    number: 148,
    key: "solos.one_lick_repeated",
    shape: TraitShape::OneOf(TraitRow::Solo),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Two bars of phrase, two bars of silence.
pub static PHRASE_AND_SPACE: Trait = Trait {
    number: 149,
    key: "solos.phrase_and_space",
    shape: TraitShape::OneOf(TraitRow::Solo),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Two instruments take turns, four bars each.
pub static TWO_PLAYERS_TRADE: Trait = Trait {
    number: 150,
    key: "solos.two_players_trade",
    shape: TraitShape::Switch(Subject::Lead),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Few notes, each long, with rests between them.
pub static SOLO_OF_FEW_LONG_NOTES: Trait = Trait {
    number: 151,
    key: "solos.solo_of_few_long_notes",
    shape: TraitShape::OneOf(TraitRow::Solo),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A rhythmic figure that moves against the beat and does not build.
pub static FIGURE_THAT_SHIFTS: Trait = Trait {
    number: 152,
    key: "solos.figure_that_shifts",
    shape: TraitShape::OneOf(TraitRow::Solo),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Streams of quick notes with a hard attack.
pub static FAST_RUNS: Trait = Trait {
    number: 153,
    key: "solos.fast_runs",
    shape: TraitShape::OneOf(TraitRow::Solo),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// High squeals, notes that drop far, slides between notes.
pub static SQUEALS_DIVES_AND_SLIDES: Trait = Trait {
    number: 154,
    key: "solos.squeals_dives_and_slides",
    shape: TraitShape::Switch(Subject::Lead),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Short figures of two strings at once.
pub static TWO_NOTE_LICKS: Trait = Trait {
    number: 155,
    key: "solos.two_note_licks",
    shape: TraitShape::OneOf(TraitRow::Solo),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The lead slides up into a note from just under it.
pub static BENT_NOTES: Trait = Trait {
    number: 229,
    key: "solos.bent_notes",
    shape: TraitShape::Switch(Subject::Lead),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A long note starts steady and then begins to waver.
pub static VIBRATO_THAT_COMES_IN_ON_LONG_NOTES: Trait = Trait {
    number: 230,
    key: "solos.vibrato_that_comes_in_on_long_notes",
    shape: TraitShape::Switch(Subject::Lead),
    offered: None,
    goes_with: &[],
    clashes: &[],
};
