// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of where the drummer sits against the beat, and of who plays the drums.

use llamatron_strings::traits::{
    MSG_HEARD_DRUM_FEEL_SNARE_BEHIND_THE_BEAT, MSG_TRAIT_AHEAD_OF_THE_BEAT,
    MSG_TRAIT_BEHIND_THE_BEAT, MSG_TRAIT_ON_THE_BEAT, MSG_TRAIT_SNARE_BEHIND_THE_BEAT,
};

use crate::band::STATE_COUNT;
use crate::drums::DrumFeel;
use crate::traits::rhythm::{Rhythm, RhythmContent};
use crate::traits::{OfferedTrait, Trait, TraitRow, TraitShape};

/// The backbeat lands a little late, so the beat feels heavy (a little, clearly).
pub static SNARE_BEHIND_THE_BEAT: Trait = Trait {
    number: 13,
    key: "drum_feel.snare_behind_the_beat",
    shape: TraitShape::OneOf(TraitRow::DrumFeel),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SNARE_BEHIND_THE_BEAT,
        heard: Some(MSG_HEARD_DRUM_FEEL_SNARE_BEHIND_THE_BEAT),
        rhythms: [&SNARE_BEHIND; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Every stroke exactly in place and at one of two or three loudnesses, with no loose fills.
pub static MACHINE_DRUMS: Trait = Trait {
    number: 38,
    key: "drum_feel.machine_drums",
    shape: TraitShape::OneOf(TraitRow::PlayedBy),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// One played bar of kick and snare, with its soft notes, repeated as the beat.
pub static LOOPED_BREAK: Trait = Trait {
    number: 45,
    key: "drum_feel.looped_break",
    shape: TraitShape::OneOf(TraitRow::PlayedBy),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The same break cut into pieces and put in another order.
pub static CHOPPED_BREAK: Trait = Trait {
    number: 46,
    key: "drum_feel.chopped_break",
    shape: TraitShape::OneOf(TraitRow::PlayedBy),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Every piece of the kit on the beat.
pub static ON_THE_BEAT: Trait = Trait {
    number: 267,
    key: "drum_feel.on_the_beat",
    shape: TraitShape::OneOf(TraitRow::DrumFeel),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_ON_THE_BEAT,
        heard: None,
        rhythms: [&PLAYED_ON_THE_BEAT; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The whole kit a little late.
pub static BEHIND_THE_BEAT: Trait = Trait {
    number: 268,
    key: "drum_feel.behind_the_beat",
    shape: TraitShape::OneOf(TraitRow::DrumFeel),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_BEHIND_THE_BEAT,
        heard: None,
        rhythms: [&LAID_BACK; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The whole kit a little early.
pub static AHEAD_OF_THE_BEAT: Trait = Trait {
    number: 269,
    key: "drum_feel.ahead_of_the_beat",
    shape: TraitShape::OneOf(TraitRow::DrumFeel),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_AHEAD_OF_THE_BEAT,
        heard: None,
        rhythms: [&PLAYED_AHEAD; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Every piece on the beat.
pub(crate) static PLAYED_ON_THE_BEAT: Rhythm = Rhythm {
    key: "drum_feel.played_on_the_beat",
    of: &ON_THE_BEAT,
    name: None,
    played: RhythmContent::Feel(DrumFeel::OnTheBeat),
};

/// Every piece behind the beat, the snare and the cymbals furthest.
pub(crate) static LAID_BACK: Rhythm = Rhythm {
    key: "drum_feel.laid_back",
    of: &BEHIND_THE_BEAT,
    name: None,
    played: RhythmContent::Feel(DrumFeel::LaidBack),
};

/// Every piece ahead of the beat.
pub(crate) static PLAYED_AHEAD: Rhythm = Rhythm {
    key: "drum_feel.played_ahead",
    of: &AHEAD_OF_THE_BEAT,
    name: None,
    played: RhythmContent::Feel(DrumFeel::Pushed),
};

/// The snare alone a little behind the beat.
pub(crate) static SNARE_BEHIND: Rhythm = Rhythm {
    key: "drum_feel.snare_behind",
    of: &SNARE_BEHIND_THE_BEAT,
    name: None,
    played: RhythmContent::Feel(DrumFeel::SnareBehind),
};
