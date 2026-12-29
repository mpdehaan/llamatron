// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the drummer's fills, each with how the drummer plays it.

use llamatron_strings::traits::{
    MSG_HEARD_FILLS_DESCENDING_TOMS, MSG_TRAIT_DESCENDING_TOMS, MSG_TRAIT_ONE_BEAT_REST,
    MSG_TRAIT_ONE_BEAT_SNARE, MSG_TRAIT_WITH_STEADY_KICK, MSG_TRAIT_WITH_STEADY_TAMBOURINE,
};

use crate::band::STATE_COUNT;
use crate::drums::FillStyle;
use crate::traits::rhythm::{Rhythm, RhythmContent};
use crate::traits::{OfferedTrait, Trait, TraitRow, TraitShape};

/// A run round the toms into a section.
pub static DESCENDING_TOMS: Trait = Trait {
    number: 31,
    key: "fills.descending_toms",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_DESCENDING_TOMS,
        heard: Some(MSG_HEARD_FILLS_DESCENDING_TOMS),
        rhythms: [&DOWN_THE_KIT; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The beat goes on through most section changes.
pub static FEW_FILLS: Trait = Trait {
    number: 32,
    key: "fills.few_fills",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Fills longer than a bar, six hits to a beat.
pub static LONG_DENSE_FILLS: Trait = Trait {
    number: 33,
    key: "fills.long_dense_fills",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Fills that roll in threes.
pub static FILLS_IN_TRIPLETS: Trait = Trait {
    number: 34,
    key: "fills.fills_in_triplets",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A snare roll whose strokes get twice as fast, then twice again, into a section.
pub static ROLL_THAT_DOUBLES: Trait = Trait {
    number: 35,
    key: "fills.roll_that_doubles",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A roll on a kettledrum into a section.
pub static TIMPANI_ROLL: Trait = Trait {
    number: 36,
    key: "fills.timpani_roll",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The toms reply to the guitar's phrases like a second voice.
pub static DRUMS_THAT_ANSWER_THE_GUITAR: Trait = Trait {
    number: 37,
    key: "fills.drums_that_answer_the_guitar",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A short drum or guitar figure in the riff's rests, about once in two bars.
pub static FILLS_IN_THE_RIFFS_GAPS: Trait = Trait {
    number: 252,
    key: "fills.fills_in_the_riffs_gaps",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The snare alone for a beat at most.
pub static ONE_BEAT_SNARE: Trait = Trait {
    number: 263,
    key: "fills.one_beat_snare",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_ONE_BEAT_SNARE,
        heard: None,
        rhythms: [&SNARE_FOR_A_BEAT; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A fill over a kick that never stops.
pub static WITH_STEADY_KICK: Trait = Trait {
    number: 264,
    key: "fills.with_steady_kick",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_WITH_STEADY_KICK,
        heard: None,
        rhythms: [&OVER_THE_KICK; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A fill over a tambourine that never stops.
pub static WITH_STEADY_TAMBOURINE: Trait = Trait {
    number: 265,
    key: "fills.with_steady_tambourine",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_WITH_STEADY_TAMBOURINE,
        heard: None,
        rhythms: [&OVER_THE_TAMBOURINE; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A beat of silence in the place of a fill.
pub static ONE_BEAT_REST: Trait = Trait {
    number: 266,
    key: "fills.one_beat_rest",
    shape: TraitShape::OneOf(TraitRow::Fills),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_ONE_BEAT_REST,
        heard: None,
        rhythms: [&REST_FOR_A_BEAT; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Down the kit on every step of the grid.
pub(crate) static DOWN_THE_KIT: Rhythm = Rhythm {
    key: "fills.down_the_kit",
    of: &DESCENDING_TOMS,
    name: None,
    played: RhythmContent::Fills(FillStyle::DownTheKit),
};

/// One beat of the snare in sixteenths at most.
pub(crate) static SNARE_FOR_A_BEAT: Rhythm = Rhythm {
    key: "fills.snare_for_a_beat",
    of: &ONE_BEAT_SNARE,
    name: None,
    played: RhythmContent::Fills(FillStyle::OneBeatSnare),
};

/// A fill under which the kick never stops.
pub(crate) static OVER_THE_KICK: Rhythm = Rhythm {
    key: "fills.over_the_kick",
    of: &WITH_STEADY_KICK,
    name: None,
    played: RhythmContent::Fills(FillStyle::WithSteadyKick),
};

/// A fill through which the tambourine plays on.
pub(crate) static OVER_THE_TAMBOURINE: Rhythm = Rhythm {
    key: "fills.over_the_tambourine",
    of: &WITH_STEADY_TAMBOURINE,
    name: None,
    played: RhythmContent::Fills(FillStyle::WithSteadyTambourine),
};

/// A beat of silence in the place of every other beat's fill.
pub(crate) static REST_FOR_A_BEAT: Rhythm = Rhythm {
    key: "fills.rest_for_a_beat",
    of: &ONE_BEAT_REST,
    name: None,
    played: RhythmContent::Fills(FillStyle::OneBeatRest),
};
