// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the pieces played beside the kick, the snare and the cymbal, and every rhythm of them.

use llamatron_strings::traits::{
    MSG_HEARD_PERCUSSION_HANDCLAPS, MSG_HEARD_PERCUSSION_OFFBEAT_OPEN_HI_HAT,
    MSG_HEARD_PERCUSSION_PEDAL_HI_HAT, MSG_HEARD_PERCUSSION_TAMBOURINE, MSG_TRAIT_COWBELL,
    MSG_TRAIT_HANDCLAPS, MSG_TRAIT_NONE, MSG_TRAIT_OFFBEAT_OPEN_HI_HAT,
    MSG_TRAIT_OFFBEAT_OPEN_HI_HAT_AND_TAMBOURINE, MSG_TRAIT_PEDAL_HI_HAT, MSG_TRAIT_TAMBOURINE,
    MSG_TRAIT_TAMBOURINE_AND_HANDCLAPS,
};

use crate::band::STATE_COUNT;
use crate::drums::KitPieceKind;
use crate::touch::{L, N, P, S};
use crate::traits::rhythm::{Rhythm, RhythmContent};
use crate::traits::{OfferedTrait, Subject, Trait, TraitRow, TraitShape};

/// A tambourine on 2 and 4, then on every half beat as the song grows.
pub static TAMBOURINE: Trait = Trait {
    number: 39,
    key: "percussion.tambourine",
    shape: TraitShape::OneOf(TraitRow::Percussion),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_TAMBOURINE,
        heard: Some(MSG_HEARD_PERCUSSION_TAMBOURINE),
        rhythms: [
            &TAMBOURINE_ON_TWO_AND_FOUR,
            &TAMBOURINE_ON_TWO_AND_FOUR,
            &TAMBOURINE_ON_TWO_AND_FOUR,
            &TAMBOURINE_IN_EIGHTHS,
        ],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Claps on the backbeat in the bigger sections.
pub static HANDCLAPS: Trait = Trait {
    number: 40,
    key: "percussion.handclaps",
    shape: TraitShape::OneOf(TraitRow::Percussion),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_HANDCLAPS,
        heard: Some(MSG_HEARD_PERCUSSION_HANDCLAPS),
        rhythms: [&CLAPS_ON_TWO_AND_FOUR; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Castanets and tambourine all through, toms and timpani added later.
pub static LAYERS_OF_PERCUSSION: Trait = Trait {
    number: 41,
    key: "percussion.layers_of_percussion",
    shape: TraitShape::OneOf(TraitRow::Percussion),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Hand drums and a shaker above the kit.
pub static CONGAS_AND_SHAKER: Trait = Trait {
    number: 42,
    key: "percussion.congas_and_shaker",
    shape: TraitShape::OneOf(TraitRow::Percussion),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A dry, pitched knock on the offbeats.
pub static COWBELL_ON_A_DRY_MACHINE_KIT: Trait = Trait {
    number: 43,
    key: "percussion.cowbell_on_a_dry_machine_kit",
    shape: TraitShape::OneOf(TraitRow::Percussion),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A rim click every three sixteenths, running against the four beats.
pub static RIM_FIGURE_IN_THREES: Trait = Trait {
    number: 44,
    key: "percussion.rim_figure_in_threes",
    shape: TraitShape::Switch(Subject::Drums),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The hi-hat closed with the foot on beats 2 and 4.
pub static PEDAL_HI_HAT: Trait = Trait {
    number: 257,
    key: "percussion.pedal_hi_hat",
    shape: TraitShape::OneOf(TraitRow::Percussion),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_PEDAL_HI_HAT,
        heard: Some(MSG_HEARD_PERCUSSION_PEDAL_HI_HAT),
        rhythms: [&PEDAL_ON_TWO_AND_FOUR; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// An open hi-hat between every two beats, closing on the beat.
pub static OFFBEAT_OPEN_HI_HAT: Trait = Trait {
    number: 258,
    key: "percussion.offbeat_open_hi_hat",
    shape: TraitShape::OneOf(TraitRow::Percussion),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_OFFBEAT_OPEN_HI_HAT,
        heard: Some(MSG_HEARD_PERCUSSION_OFFBEAT_OPEN_HI_HAT),
        rhythms: [
            &OPEN_HAT_OFFBEATS_SOFT,
            &OPEN_HAT_OFFBEATS_LOUD_LATE,
            &OPEN_HAT_OFFBEATS_LOUD_EARLY,
            &OPEN_HAT_BARKS,
        ],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A cowbell on every beat.
pub static COWBELL: Trait = Trait {
    number: 259,
    key: "percussion.cowbell",
    shape: TraitShape::OneOf(TraitRow::Percussion),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_COWBELL,
        heard: None,
        rhythms: [&COWBELL_ON_THE_BEAT; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A tambourine and handclaps together.
pub static TAMBOURINE_AND_HANDCLAPS: Trait = Trait {
    number: 260,
    key: "percussion.tambourine_and_handclaps",
    shape: TraitShape::OneOf(TraitRow::Percussion),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_TAMBOURINE_AND_HANDCLAPS,
        heard: None,
        rhythms: [&TAMBOURINE_AND_CLAP_ON_FOUR; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// An open hi-hat between the beats over a tambourine.
pub static OFFBEAT_OPEN_HI_HAT_AND_TAMBOURINE: Trait = Trait {
    number: 261,
    key: "percussion.offbeat_open_hi_hat_and_tambourine",
    shape: TraitShape::OneOf(TraitRow::Percussion),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_OFFBEAT_OPEN_HI_HAT_AND_TAMBOURINE,
        heard: None,
        rhythms: [&OPEN_HAT_OFFBEATS_WITH_TAMBOURINE; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// No piece beside the kick, the snare and the cymbal.
pub static NONE: Trait = Trait {
    number: 262,
    key: "percussion.none",
    shape: TraitShape::OneOf(TraitRow::Percussion),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_NONE,
        heard: None,
        rhythms: [&NO_PERCUSSION; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A tambourine on two and four.
pub(crate) static TAMBOURINE_ON_TWO_AND_FOUR: Rhythm = Rhythm {
    key: "percussion.tambourine_on_two_and_four",
    of: &TAMBOURINE,
    name: None,
    played: RhythmContent::Percussion(&[(KitPieceKind::Tambourine, &[N, N, L, N, N, N, L, N])]),
};

/// A tambourine on every beat, two and four loud.
pub(crate) static TAMBOURINE_ON_THE_BEAT: Rhythm = Rhythm {
    key: "percussion.tambourine_on_the_beat",
    of: &TAMBOURINE,
    name: None,
    played: RhythmContent::Percussion(&[(KitPieceKind::Tambourine, &[P, N, L, N, P, N, L, N])]),
};

/// A tambourine in eighths, two and four loud.
pub(crate) static TAMBOURINE_IN_EIGHTHS: Rhythm = Rhythm {
    key: "percussion.tambourine_in_eighths",
    of: &TAMBOURINE,
    name: None,
    played: RhythmContent::Percussion(&[(KitPieceKind::Tambourine, &[S, S, L, S, S, S, L, S])]),
};

/// Claps on two and four.
pub(crate) static CLAPS_ON_TWO_AND_FOUR: Rhythm = Rhythm {
    key: "percussion.claps_on_two_and_four",
    of: &HANDCLAPS,
    name: None,
    played: RhythmContent::Percussion(&[(KitPieceKind::Clap, &[N, N, L, N, N, N, L, N])]),
};

/// The hat pedal on two and four.
pub(crate) static PEDAL_ON_TWO_AND_FOUR: Rhythm = Rhythm {
    key: "percussion.pedal_on_two_and_four",
    of: &PEDAL_HI_HAT,
    name: None,
    played: RhythmContent::Percussion(&[(KitPieceKind::PedalHat, &[N, N, P, N, N, N, P, N])]),
};

/// An open hat softly on every "and".
pub(crate) static OPEN_HAT_OFFBEATS_SOFT: Rhythm = Rhythm {
    key: "percussion.open_hat_offbeats_soft",
    of: &OFFBEAT_OPEN_HI_HAT,
    name: None,
    played: RhythmContent::Percussion(&[(KitPieceKind::OpenHat, &[N, S, N, S, N, S, N, S])]),
};

/// An open hat on every "and", loud after two and four.
pub(crate) static OPEN_HAT_OFFBEATS_LOUD_LATE: Rhythm = Rhythm {
    key: "percussion.open_hat_offbeats_loud_late",
    of: &OFFBEAT_OPEN_HI_HAT,
    name: None,
    played: RhythmContent::Percussion(&[(KitPieceKind::OpenHat, &[N, S, N, L, N, S, N, L])]),
};

/// An open hat on every "and", loud after one and three.
pub(crate) static OPEN_HAT_OFFBEATS_LOUD_EARLY: Rhythm = Rhythm {
    key: "percussion.open_hat_offbeats_loud_early",
    of: &OFFBEAT_OPEN_HI_HAT,
    name: None,
    played: RhythmContent::Percussion(&[(KitPieceKind::OpenHat, &[N, L, N, P, N, L, N, P])]),
};

/// An open hat twice a bar, on the last sixteenths of one and of three.
pub(crate) static OPEN_HAT_BARKS: Rhythm = Rhythm {
    key: "percussion.open_hat_barks",
    of: &OFFBEAT_OPEN_HI_HAT,
    name: None,
    played: RhythmContent::Percussion(&[(
        KitPieceKind::OpenHat,
        &[N, N, N, P, N, N, N, N, N, N, N, P, N, N, N, N],
    )]),
};

/// A cowbell on every beat, one and three leaned on.
pub(crate) static COWBELL_ON_THE_BEAT: Rhythm = Rhythm {
    key: "percussion.cowbell_on_the_beat",
    of: &COWBELL,
    name: None,
    played: RhythmContent::Percussion(&[(KitPieceKind::Cowbell, &[L, N, S, N, P, N, S, N])]),
};

/// A tambourine and a clap together on four.
pub(crate) static TAMBOURINE_AND_CLAP_ON_FOUR: Rhythm = Rhythm {
    key: "percussion.tambourine_and_clap_on_four",
    of: &TAMBOURINE_AND_HANDCLAPS,
    name: None,
    played: RhythmContent::Percussion(&[
        (KitPieceKind::Tambourine, &[N, N, N, N, N, N, L, N]),
        (KitPieceKind::Clap, &[N, N, N, N, N, N, L, N]),
    ]),
};

/// An open hat on every "and" over a tambourine in eighths.
pub(crate) static OPEN_HAT_OFFBEATS_WITH_TAMBOURINE: Rhythm = Rhythm {
    key: "percussion.open_hat_offbeats_with_tambourine",
    of: &OFFBEAT_OPEN_HI_HAT_AND_TAMBOURINE,
    name: None,
    played: RhythmContent::Percussion(&[
        (KitPieceKind::OpenHat, &[N, N, L, N, N, N, P, N, N, N, L, N, N, N, P, N]),
        (KitPieceKind::Tambourine, &[S, S, L, S, S, S, L, S]),
    ]),
};

/// Nothing beside the kit.
pub(crate) static NO_PERCUSSION: Rhythm = Rhythm {
    key: "percussion.no_percussion",
    of: &NONE,
    name: None,
    played: RhythmContent::Percussion(&[]),
};
