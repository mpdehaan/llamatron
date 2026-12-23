// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the cymbal that keeps time, and of the crashes, and every rhythm of the first.

use llamatron_strings::traits::{
    MSG_CLASH_THREE_PLACES, MSG_HEARD_CYMBALS_EIGHTH_NOTE_HI_HAT,
    MSG_HEARD_CYMBALS_EIGHTH_NOTE_RIDE, MSG_HEARD_CYMBALS_NONE,
    MSG_HEARD_CYMBALS_OFFBEAT_OPEN_HI_HAT, MSG_HEARD_CYMBALS_OPEN_HI_HAT,
    MSG_HEARD_CYMBALS_SIXTEENTH_NOTE_HI_HAT, MSG_HEARD_CYMBALS_SWING_RIDE,
    MSG_HEARD_CYMBALS_TRIPLET_HI_HAT, MSG_HEARD_CYMBALS_TRIPLET_RIDE, MSG_TRAIT_EIGHTH_NOTE_HI_HAT,
    MSG_TRAIT_EIGHTH_NOTE_RIDE, MSG_TRAIT_NONE, MSG_TRAIT_OFFBEAT_OPEN_HI_HAT,
    MSG_TRAIT_OPEN_HI_HAT, MSG_TRAIT_SIXTEENTH_NOTE_HI_HAT, MSG_TRAIT_SWING_RIDE,
    MSG_TRAIT_TRIPLET_HI_HAT, MSG_TRAIT_TRIPLET_RIDE,
};

use crate::band::STATE_COUNT;
use crate::drums::{DrumPart, KitPieceKind};
use crate::grid::RhythmGrid;
use crate::touch::{G, L, N, P, S};
use crate::traits::rhythm::{Rhythm, RhythmContent};
use crate::traits::{feel, Clash, OfferedTrait, Subject, Trait, TraitRow, TraitShape};

/// A closed hi-hat on every half beat.
pub static EIGHTH_NOTE_HI_HAT: Trait = Trait {
    number: 22,
    key: "cymbals.eighth_note_hi_hat",
    shape: TraitShape::OneOf(TraitRow::Cymbals),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_EIGHTH_NOTE_HI_HAT,
        heard: Some(MSG_HEARD_CYMBALS_EIGHTH_NOTE_HI_HAT),
        rhythms: [&HATS_ON_THE_BEAT, &HATS_IN_EIGHTHS, &HATS_IN_EIGHTHS, &HATS_IN_EIGHTHS],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A closed hi-hat four times a beat.
pub static SIXTEENTH_NOTE_HI_HAT: Trait = Trait {
    number: 23,
    key: "cymbals.sixteenth_note_hi_hat",
    shape: TraitShape::OneOf(TraitRow::Cymbals),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SIXTEENTH_NOTE_HI_HAT,
        heard: Some(MSG_HEARD_CYMBALS_SIXTEENTH_NOTE_HI_HAT),
        rhythms: [
            &HATS_IN_SIXTEENTHS,
            &HATS_IN_SIXTEENTHS,
            &HATS_IN_SIXTEENTHS,
            &HATS_IN_SIXTEENTHS_WITH_BREATHS,
        ],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[
        Clash { with: &feel::SWING, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::SHUFFLE, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::TWELVE_EIGHT, reason: MSG_CLASH_THREE_PLACES },
    ],
};

/// An open hi-hat between every two beats, closing on the beat.
pub static OFFBEAT_OPEN_HI_HAT: Trait = Trait {
    number: 24,
    key: "cymbals.offbeat_open_hi_hat",
    shape: TraitShape::OneOf(TraitRow::Cymbals),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_OFFBEAT_OPEN_HI_HAT,
        heard: Some(MSG_HEARD_CYMBALS_OFFBEAT_OPEN_HI_HAT),
        rhythms: [&OPEN_HAT_OFFBEATS; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A short open hi-hat as an accent, once or twice a bar.
pub static OPEN_HAT_BARKS: Trait = Trait {
    number: 25,
    key: "cymbals.open_hat_barks",
    shape: TraitShape::Switch(Subject::Drums),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The cymbal changes from the hi-hat to the ride when the band lifts.
pub static EIGHTH_NOTE_RIDE: Trait = Trait {
    number: 26,
    key: "cymbals.eighth_note_ride",
    shape: TraitShape::OneOf(TraitRow::Cymbals),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_EIGHTH_NOTE_RIDE,
        heard: Some(MSG_HEARD_CYMBALS_EIGHTH_NOTE_RIDE),
        rhythms: [&RIDE_IN_EIGHTHS; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The ride cymbal plays the long-short pattern all through.
pub static SWING_RIDE: Trait = Trait {
    number: 27,
    key: "cymbals.swing_ride",
    shape: TraitShape::OneOf(TraitRow::Cymbals),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SWING_RIDE,
        heard: Some(MSG_HEARD_CYMBALS_SWING_RIDE),
        rhythms: [&SWUNG_RIDE, &SWUNG_RIDE, &SWUNG_RIDE_LOUDER, &SWUNG_OPEN_HAT],
        grid: Some(RhythmGrid::Triplets),
    }),
    goes_with: &[],
    clashes: &[],
};

/// A crash cymbal on the first beat of each bigger section.
pub static CRASH_WHERE_A_SECTION_LIFTS: Trait = Trait {
    number: 28,
    key: "cymbals.crash_where_a_section_lifts",
    shape: TraitShape::OneOf(TraitRow::Crashes),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Almost no crash cymbals; the lift comes from the percussion.
pub static FEW_CRASHES: Trait = Trait {
    number: 29,
    key: "cymbals.few_crashes",
    shape: TraitShape::OneOf(TraitRow::Crashes),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A crash or ride struck on each beat and left to ring, with no hi-hat between.
pub static OPEN_HI_HAT: Trait = Trait {
    number: 30,
    key: "cymbals.open_hi_hat",
    shape: TraitShape::OneOf(TraitRow::Cymbals),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_OPEN_HI_HAT,
        heard: Some(MSG_HEARD_CYMBALS_OPEN_HI_HAT),
        rhythms: [
            &OPEN_HAT_ON_THE_BEAT,
            &OPEN_HAT_ON_THE_BEAT,
            &OPEN_HAT_IN_EIGHTHS,
            &OPEN_HAT_ON_THE_BEAT,
        ],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Hi-hats or a shaker whose louder strokes make a rhythm of their own.
pub static HATS_WITH_A_PATTERN_OF_LOUD_STROKES: Trait = Trait {
    number: 225,
    key: "cymbals.hats_with_a_pattern_of_loud_strokes",
    shape: TraitShape::OneOf(TraitRow::Cymbals),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The closed hi-hat on all three notes of each beat.
pub static TRIPLET_HI_HAT: Trait = Trait {
    number: 254,
    key: "cymbals.triplet_hi_hat",
    shape: TraitShape::OneOf(TraitRow::Cymbals),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_TRIPLET_HI_HAT,
        heard: Some(MSG_HEARD_CYMBALS_TRIPLET_HI_HAT),
        rhythms: [&HATS_IN_TRIPLETS_LIGHT, &HATS_IN_TRIPLETS, &HATS_IN_TRIPLETS, &HATS_IN_TRIPLETS],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The ride on all three notes of each beat.
pub static TRIPLET_RIDE: Trait = Trait {
    number: 255,
    key: "cymbals.triplet_ride",
    shape: TraitShape::OneOf(TraitRow::Cymbals),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_TRIPLET_RIDE,
        heard: Some(MSG_HEARD_CYMBALS_TRIPLET_RIDE),
        rhythms: [&RIDE_IN_TRIPLETS, &RIDE_IN_TRIPLETS, &RIDE_IN_TRIPLETS, &RIDE_IN_TRIPLETS_LOUD],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// No cymbal plays and the snare carries the time.
pub static NONE: Trait = Trait {
    number: 256,
    key: "cymbals.none",
    shape: TraitShape::OneOf(TraitRow::Cymbals),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_NONE,
        heard: Some(MSG_HEARD_CYMBALS_NONE),
        rhythms: [&NO_CYMBAL; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Closed hats on every beat, one and three leaned on.
pub(crate) static HATS_ON_THE_BEAT: Rhythm = Rhythm {
    key: "cymbals.hats_on_the_beat",
    of: &EIGHTH_NOTE_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[L, N, P, N, L, N, P, N],
        added: None,
    }),
};

/// Closed hats on every beat, with a soft pickup into the next bar.
pub(crate) static HATS_ON_THE_BEAT_WITH_A_PICKUP: Rhythm = Rhythm {
    key: "cymbals.hats_on_the_beat_with_a_pickup",
    of: &EIGHTH_NOTE_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[P, N, P, N, P, N, P, S],
        added: None,
    }),
};

/// Closed hats on every beat, two and four soft.
pub(crate) static HATS_ON_THE_BEAT_SOFT: Rhythm = Rhythm {
    key: "cymbals.hats_on_the_beat_soft",
    of: &EIGHTH_NOTE_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[P, N, S, N, P, N, S, N],
        added: None,
    }),
};

/// Closed hats in eighths, one and three leaned on.
pub(crate) static HATS_IN_EIGHTHS: Rhythm = Rhythm {
    key: "cymbals.hats_in_eighths",
    of: &EIGHTH_NOTE_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[L, S, P, S, L, S, P, S],
        added: None,
    }),
};

/// Closed hats in eighths, the beats alike.
pub(crate) static HATS_IN_EIGHTHS_EVEN: Rhythm = Rhythm {
    key: "cymbals.hats_in_eighths_even",
    of: &EIGHTH_NOTE_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[P, S, P, S, P, S, P, S],
        added: None,
    }),
};

/// Closed hats on one and three alone, the open hat filling the rest.
pub(crate) static HATS_ON_ONE_AND_THREE: Rhythm = Rhythm {
    key: "cymbals.hats_on_one_and_three",
    of: &EIGHTH_NOTE_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[L, N, N, N, N, N, N, N, P, N, N, N, N, N, N, N],
        added: None,
    }),
};

/// Closed hats in sixteenths, every beat leaned on.
pub(crate) static HATS_IN_SIXTEENTHS: Rhythm = Rhythm {
    key: "cymbals.hats_in_sixteenths",
    of: &SIXTEENTH_NOTE_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[L, S, P, S, L, S, P, S, L, S, P, S, L, S, P, S],
        added: None,
    }),
};

/// Closed hats in sixteenths, two of them left out for the open hat.
pub(crate) static HATS_IN_SIXTEENTHS_WITH_BREATHS: Rhythm = Rhythm {
    key: "cymbals.hats_in_sixteenths_with_breaths",
    of: &SIXTEENTH_NOTE_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[L, S, P, N, L, S, P, S, L, S, P, N, L, S, P, S],
        added: None,
    }),
};

/// An open hat on every "and".
pub(crate) static OPEN_HAT_OFFBEATS: Rhythm = Rhythm {
    key: "cymbals.open_hat_offbeats",
    of: &OFFBEAT_OPEN_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::OpenHat,
        bar: &[N, L, N, P, N, L, N, P],
        added: None,
    }),
};

/// The ride in eighths, one and three leaned on.
pub(crate) static RIDE_IN_EIGHTHS: Rhythm = Rhythm {
    key: "cymbals.ride_in_eighths",
    of: &EIGHTH_NOTE_RIDE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Ride,
        bar: &[L, S, P, S, L, S, P, S],
        added: None,
    }),
};

/// The ride in eighths, every beat leaned on.
pub(crate) static RIDE_IN_EIGHTHS_LOUD: Rhythm = Rhythm {
    key: "cymbals.ride_in_eighths_loud",
    of: &EIGHTH_NOTE_RIDE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Ride,
        bar: &[L, P, L, P, L, P, L, P],
        added: None,
    }),
};

/// The ride's long and short pattern, its short notes soft.
pub(crate) static SWUNG_RIDE: Rhythm = Rhythm {
    key: "cymbals.swung_ride",
    of: &SWING_RIDE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Ride,
        bar: &[L, N, L, S, L, N, L, S],
        added: None,
    }),
};

/// The ride's long and short pattern, its short notes louder.
pub(crate) static SWUNG_RIDE_LOUDER: Rhythm = Rhythm {
    key: "cymbals.swung_ride_louder",
    of: &SWING_RIDE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Ride,
        bar: &[L, N, L, P, L, N, L, P],
        added: None,
    }),
};

/// The same pattern on the open hat.
pub(crate) static SWUNG_OPEN_HAT: Rhythm = Rhythm {
    key: "cymbals.swung_open_hat",
    of: &SWING_RIDE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::OpenHat,
        bar: &[L, N, L, P, L, N, L, P],
        added: None,
    }),
};

/// An open hat on every beat, one and three leaned on.
pub(crate) static OPEN_HAT_ON_THE_BEAT: Rhythm = Rhythm {
    key: "cymbals.open_hat_on_the_beat",
    of: &OPEN_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::OpenHat,
        bar: &[L, N, P, N, L, N, P, N],
        added: None,
    }),
};

/// An open hat in eighths, one and three leaned on.
pub(crate) static OPEN_HAT_IN_EIGHTHS: Rhythm = Rhythm {
    key: "cymbals.open_hat_in_eighths",
    of: &OPEN_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::OpenHat,
        bar: &[L, S, P, S, L, S, P, S],
        added: None,
    }),
};

/// An open hat in eighths, the beats alike.
pub(crate) static OPEN_HAT_IN_EIGHTHS_EVEN: Rhythm = Rhythm {
    key: "cymbals.open_hat_in_eighths_even",
    of: &OPEN_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::OpenHat,
        bar: &[P, S, P, S, P, S, P, S],
        added: None,
    }),
};

/// An open hat in eighths, every beat leaned on.
pub(crate) static OPEN_HAT_IN_EIGHTHS_ON_EVERY_BEAT: Rhythm = Rhythm {
    key: "cymbals.open_hat_in_eighths_on_every_beat",
    of: &OPEN_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::OpenHat,
        bar: &[L, S, L, S, L, S, L, S],
        added: None,
    }),
};

/// An open hat in eighths, every beat loud.
pub(crate) static OPEN_HAT_IN_EIGHTHS_LOUD: Rhythm = Rhythm {
    key: "cymbals.open_hat_in_eighths_loud",
    of: &OPEN_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::OpenHat,
        bar: &[L, P, L, P, L, P, L, P],
        added: None,
    }),
};

/// Closed hats in triplets, one and three leaned on.
pub(crate) static HATS_IN_TRIPLETS: Rhythm = Rhythm {
    key: "cymbals.hats_in_triplets",
    of: &TRIPLET_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[L, S, S, P, S, S, L, S, S, P, S, S],
        added: None,
    }),
};

/// Closed hats in triplets, the notes between the beats as ghosts, one and three leaned on.
pub(crate) static HATS_IN_TRIPLETS_WITH_GHOSTS: Rhythm = Rhythm {
    key: "cymbals.hats_in_triplets_with_ghosts",
    of: &TRIPLET_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[L, G, G, P, G, G, L, G, G, P, G, G],
        added: None,
    }),
};

/// Closed hats in triplets, the notes between the beats as ghosts.
pub(crate) static HATS_IN_TRIPLETS_LIGHT: Rhythm = Rhythm {
    key: "cymbals.hats_in_triplets_light",
    of: &TRIPLET_HI_HAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[P, G, G, P, G, G, P, G, G, P, G, G],
        added: None,
    }),
};

/// The ride in triplets, one and three leaned on.
pub(crate) static RIDE_IN_TRIPLETS: Rhythm = Rhythm {
    key: "cymbals.ride_in_triplets",
    of: &TRIPLET_RIDE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Ride,
        bar: &[L, S, S, P, S, S, L, S, S, P, S, S],
        added: None,
    }),
};

/// The ride in triplets, every beat leaned on.
pub(crate) static RIDE_IN_TRIPLETS_ON_EVERY_BEAT: Rhythm = Rhythm {
    key: "cymbals.ride_in_triplets_on_every_beat",
    of: &TRIPLET_RIDE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Ride,
        bar: &[L, S, S, L, S, S, L, S, S, L, S, S],
        added: None,
    }),
};

/// The ride in triplets, the notes between the beats as ghosts.
pub(crate) static RIDE_IN_TRIPLETS_WITH_GHOSTS: Rhythm = Rhythm {
    key: "cymbals.ride_in_triplets_with_ghosts",
    of: &TRIPLET_RIDE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Ride,
        bar: &[L, G, G, L, G, G, L, G, G, L, G, G],
        added: None,
    }),
};

/// The ride in triplets, every note loud or plain.
pub(crate) static RIDE_IN_TRIPLETS_LOUD: Rhythm = Rhythm {
    key: "cymbals.ride_in_triplets_loud",
    of: &TRIPLET_RIDE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Ride,
        bar: &[L, P, P, L, P, P, L, P, P, L, P, P],
        added: None,
    }),
};

/// No cymbal.
pub(crate) static NO_CYMBAL: Rhythm = Rhythm {
    key: "cymbals.no_cymbal",
    of: &NONE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::ClosedHat,
        bar: &[N, N, N, N, N, N, N, N],
        added: None,
    }),
};
