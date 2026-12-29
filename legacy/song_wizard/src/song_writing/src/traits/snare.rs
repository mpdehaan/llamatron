// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the snare, its rim and the clap in its place, and every rhythm of them.

use llamatron_strings::traits::{
    MSG_HEARD_SNARE_BACKBEATS, MSG_HEARD_SNARE_CROSS_STICK, MSG_HEARD_SNARE_DOUBLE_TIME,
    MSG_HEARD_SNARE_EVERY_BEAT, MSG_HEARD_SNARE_SECOND_LINE, MSG_TRAIT_BACKBEAT,
    MSG_TRAIT_CROSS_STICK, MSG_TRAIT_DOUBLE_TIME, MSG_TRAIT_EVERY_BEAT, MSG_TRAIT_HANDCLAPS,
    MSG_TRAIT_SECOND_LINE,
};

use crate::band::STATE_COUNT;
use crate::drums::{DrumPart, KitPieceKind};
use crate::touch::{G, L, N, P, S};
use crate::traits::rhythm::{Rhythm, RhythmContent};
use crate::traits::{OfferedTrait, Subject, Trait, TraitRow, TraitShape};

/// The snare on beats 2 and 4.
pub static BACKBEATS: Trait = Trait {
    number: 12,
    key: "snare.backbeats",
    shape: TraitShape::OneOf(TraitRow::Snare),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_BACKBEAT,
        heard: Some(MSG_HEARD_SNARE_BACKBEATS),
        rhythms: [&BACKBEAT; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Four snare hits a bar.
pub static EVERY_BEAT: Trait = Trait {
    number: 14,
    key: "snare.every_beat",
    shape: TraitShape::OneOf(TraitRow::Snare),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_EVERY_BEAT,
        heard: Some(MSG_HEARD_SNARE_EVERY_BEAT),
        rhythms: [&ON_EVERY_BEAT; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// One snare a bar, on beat 3, so the drums seem half as fast as the band.
pub static HALF_TIME_BACKBEAT: Trait = Trait {
    number: 15,
    key: "snare.half_time_backbeat",
    shape: TraitShape::OneOf(TraitRow::Snare),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The snare on every other eighth, twice as often as a backbeat.
pub static DOUBLE_TIME: Trait = Trait {
    number: 16,
    key: "snare.double_time",
    shape: TraitShape::OneOf(TraitRow::Snare),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_DOUBLE_TIME,
        heard: Some(MSG_HEARD_SNARE_DOUBLE_TIME),
        rhythms: [&ON_EVERY_AND; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A handclap sound where the snare would be, or with it.
pub static CLAP_ON_TWO_AND_FOUR: Trait = Trait {
    number: 17,
    key: "snare.clap_on_two_and_four",
    shape: TraitShape::Switch(Subject::Drums),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A dry click on the rim in place of the snare while the band is quiet.
pub static CROSS_STICK: Trait = Trait {
    number: 18,
    key: "snare.cross_stick",
    shape: TraitShape::OneOf(TraitRow::Snare),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_CROSS_STICK,
        heard: Some(MSG_HEARD_SNARE_CROSS_STICK),
        rhythms: [&SIDE_STICK_EVEN, &SIDE_STICK_EVEN, &SIDE_STICK, &SIDE_STICK],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Very soft snare taps between the loud ones.
pub static GHOST_NOTES: Trait = Trait {
    number: 19,
    key: "snare.ghost_notes",
    shape: TraitShape::HowMuch(Subject::Drums),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Accents and rolls around a walking pulse, three hits then two over two bars.
pub static SECOND_LINE: Trait = Trait {
    number: 20,
    key: "snare.second_line",
    shape: TraitShape::OneOf(TraitRow::Snare),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SECOND_LINE,
        heard: Some(MSG_HEARD_SNARE_SECOND_LINE),
        rhythms: [&STREET_ROLL; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Kick and hats alone for many bars.
pub static NO_BACKBEAT_FOR_LONG_STRETCHES: Trait = Trait {
    number: 21,
    key: "snare.no_backbeat_for_long_stretches",
    shape: TraitShape::OneOf(TraitRow::Snare),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The snare played with brushes, softly.
pub static BRUSHES: Trait = Trait {
    number: 219,
    key: "snare.brushes",
    shape: TraitShape::Switch(Subject::Drums),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Claps on beats 2 and 4 in the snare's place.
pub static HANDCLAPS: Trait = Trait {
    number: 253,
    key: "snare.handclaps",
    shape: TraitShape::OneOf(TraitRow::Snare),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_HANDCLAPS,
        heard: None,
        rhythms: [&CLAP_SOFT; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Two and four, both loud.
pub(crate) static BACKBEAT: Rhythm = Rhythm {
    key: "snare.backbeat",
    of: &BACKBEATS,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[N, N, L, N, N, N, L, N],
        added: None,
    }),
};

/// Two and four, at the plain loudness.
pub(crate) static BACKBEAT_EVEN: Rhythm = Rhythm {
    key: "snare.backbeat_even",
    of: &BACKBEATS,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[N, N, P, N, N, N, P, N],
        added: None,
    }),
};

/// Two and four, both soft.
pub(crate) static BACKBEAT_SOFT: Rhythm = Rhythm {
    key: "snare.backbeat_soft",
    of: &BACKBEATS,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[N, N, S, N, N, N, S, N],
        added: None,
    }),
};

/// Two and four, with a heavy fourth beat every second bar whatever else the snare does there.
pub(crate) static BACKBEAT_HEAVY_FOUR: Rhythm = Rhythm {
    key: "snare.backbeat_heavy_four",
    of: &BACKBEATS,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[N, N, L, N, N, N, L, N],
        added: Some(&[N, N, N, N, N, N, L, N]),
    }),
};

/// Two and four, with a soft note before four.
pub(crate) static BACKBEAT_WITH_A_NOTE_BEFORE_FOUR: Rhythm = Rhythm {
    key: "snare.backbeat_with_a_note_before_four",
    of: &BACKBEATS,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[N, N, L, N, N, S, L, N],
        added: None,
    }),
};

/// Two and four, with ghost notes around them.
pub(crate) static BACKBEAT_WITH_GHOSTS: Rhythm = Rhythm {
    key: "snare.backbeat_with_ghosts",
    of: &BACKBEATS,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[N, G, L, N, N, G, L, G],
        added: None,
    }),
};

/// Four alone.
pub(crate) static BACKBEAT_ON_FOUR: Rhythm = Rhythm {
    key: "snare.backbeat_on_four",
    of: &BACKBEATS,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[N, N, N, N, N, N, L, N],
        added: None,
    }),
};

/// Two and four, with a ghost note around each beat.
pub(crate) static BACKBEAT_WITH_SIXTEENTH_GHOSTS: Rhythm = Rhythm {
    key: "snare.backbeat_with_sixteenth_ghosts",
    of: &BACKBEATS,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[N, G, N, N, L, N, N, G, N, G, N, N, L, N, N, G],
        added: None,
    }),
};

/// Two and four, with a ghost note on every sixteenth between.
pub(crate) static BACKBEAT_WITH_BUSY_GHOSTS: Rhythm = Rhythm {
    key: "snare.backbeat_with_busy_ghosts",
    of: &BACKBEATS,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[N, G, N, G, L, G, N, G, N, G, N, G, L, G, N, G],
        added: None,
    }),
};

/// Two and four on triplets, with a ghost note after each.
pub(crate) static BACKBEAT_WITH_TRIPLET_GHOSTS: Rhythm = Rhythm {
    key: "snare.backbeat_with_triplet_ghosts",
    of: &BACKBEATS,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[N, N, N, L, N, G, N, N, N, L, N, G],
        added: None,
    }),
};

/// Every beat, two and four loud.
pub(crate) static ON_EVERY_BEAT: Rhythm = Rhythm {
    key: "snare.on_every_beat",
    of: &EVERY_BEAT,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[S, N, L, N, S, N, L, N],
        added: None,
    }),
};

/// Every "and": the backbeat of a tempo twice as fast.
pub(crate) static ON_EVERY_AND: Rhythm = Rhythm {
    key: "snare.on_every_and",
    of: &DOUBLE_TIME,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[N, L, N, L, N, L, N, L],
        added: None,
    }),
};

/// Two and four on the rim, both loud.
pub(crate) static SIDE_STICK: Rhythm = Rhythm {
    key: "snare.side_stick",
    of: &CROSS_STICK,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::SideStick,
        bar: &[N, N, L, N, N, N, L, N],
        added: None,
    }),
};

/// Two and four on the rim, at the plain loudness.
pub(crate) static SIDE_STICK_EVEN: Rhythm = Rhythm {
    key: "snare.side_stick_even",
    of: &CROSS_STICK,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::SideStick,
        bar: &[N, N, P, N, N, N, P, N],
        added: None,
    }),
};

/// Two and four on the rim, both soft.
pub(crate) static SIDE_STICK_SOFT: Rhythm = Rhythm {
    key: "snare.side_stick_soft",
    of: &CROSS_STICK,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::SideStick,
        bar: &[N, N, S, N, N, N, S, N],
        added: None,
    }),
};

/// Two and four on the rim, a ghost note before each.
pub(crate) static SIDE_STICK_WITH_GHOSTS: Rhythm = Rhythm {
    key: "snare.side_stick_with_ghosts",
    of: &CROSS_STICK,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::SideStick,
        bar: &[N, G, L, N, N, G, L, N],
        added: None,
    }),
};

/// Four alone, on the rim.
pub(crate) static SIDE_STICK_ON_FOUR: Rhythm = Rhythm {
    key: "snare.side_stick_on_four",
    of: &CROSS_STICK,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::SideStick,
        bar: &[N, N, N, N, N, N, L, N],
        added: None,
    }),
};

/// Accents in threes over a walking pulse, with a heavy fourth beat every second bar.
pub(crate) static STREET_ROLL: Rhythm = Rhythm {
    key: "snare.street_roll",
    of: &SECOND_LINE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Snare,
        bar: &[L, S, S, L, S, L, P, S],
        added: Some(&[N, N, N, N, N, N, L, N]),
    }),
};

/// Two and four, clapped softly in the snare's place.
pub(crate) static CLAP_SOFT: Rhythm = Rhythm {
    key: "snare.clap_soft",
    of: &HANDCLAPS,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Clap,
        bar: &[N, N, S, N, N, N, S, N],
        added: None,
    }),
};
