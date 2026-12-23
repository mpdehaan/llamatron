// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the bass drum, and every rhythm of it.

use llamatron_strings::traits::{
    MSG_HEARD_KICK_BEATS_ONE_AND_THREE, MSG_HEARD_KICK_FEATHERED, MSG_HEARD_KICK_FOUR_ON_THE_FLOOR,
    MSG_HEARD_KICK_PUSHED, MSG_HEARD_KICK_SYNCOPATED, MSG_TRAIT_BEATS_1_AND_3, MSG_TRAIT_FEATHERED,
    MSG_TRAIT_FOUR_ON_THE_FLOOR, MSG_TRAIT_PUSHED, MSG_TRAIT_SYNCOPATED,
};

use crate::band::STATE_COUNT;
use crate::drums::{DrumPart, KitPieceKind};
use crate::touch::{L, N, P, S};
use crate::traits::rhythm::{Rhythm, RhythmContent};
use crate::traits::{OfferedTrait, Subject, Trait, TraitRow, TraitShape};

/// The bass drum on the first and third beats.
pub static BEATS_ONE_AND_THREE: Trait = Trait {
    number: 1,
    key: "kick.beats_one_and_three",
    shape: TraitShape::OneOf(TraitRow::Kick),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_BEATS_1_AND_3,
        heard: Some(MSG_HEARD_KICK_BEATS_ONE_AND_THREE),
        rhythms: [
            &ONE_AND_THREE,
            &ONE_AND_THREE_THEN_HEAVY_FOUR,
            &ONE_AND_THREE_THEN_HEAVY_FOUR,
            &ONE_AND_THREE_THEN_HEAVY_FOUR,
        ],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// An extra kick half a beat before beat 1 or 3.
pub static PUSHED: Trait = Trait {
    number: 2,
    key: "kick.pushed",
    shape: TraitShape::OneOf(TraitRow::Kick),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_PUSHED,
        heard: Some(MSG_HEARD_KICK_PUSHED),
        rhythms: [&LOUD_PUSH_TO_THREE, &PUSHED_AFTER_THREE, &SOFT_PUSH_TO_THREE, &PUSH_TO_THREE],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// The bass drum on every beat, never stopping.
pub static FOUR_ON_THE_FLOOR: Trait = Trait {
    number: 3,
    key: "kick.four_on_the_floor",
    shape: TraitShape::OneOf(TraitRow::Kick),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_FOUR_ON_THE_FLOOR,
        heard: Some(MSG_HEARD_KICK_FOUR_ON_THE_FLOOR),
        rhythms: [
            &FOUR_EVEN,
            &FOUR_LEANING_ON_ONE_AND_THREE,
            &FOUR_LEANING_ON_ONE_AND_THREE,
            &FOUR_LEANING_ON_ONE_AND_THREE,
        ],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// A light kick on every beat under a swinging ride cymbal.
pub static FEATHERED: Trait = Trait {
    number: 4,
    key: "kick.feathered",
    shape: TraitShape::OneOf(TraitRow::Kick),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_FEATHERED,
        heard: Some(MSG_HEARD_KICK_FEATHERED),
        rhythms: [&FEATHERED_LEANING_ON_ONE_AND_THREE; STATE_COUNT],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Kicks between the beats, so that the bar leans forward.
pub static SYNCOPATED: Trait = Trait {
    number: 5,
    key: "kick.syncopated",
    shape: TraitShape::OneOf(TraitRow::Kick),
    offered: Some(OfferedTrait {
        label: MSG_TRAIT_SYNCOPATED,
        heard: Some(MSG_HEARD_KICK_SYNCOPATED),
        rhythms: [&OFF_THE_BEAT, &OFF_THE_BEAT, &OFF_THE_BEAT, &OFF_THE_BEAT_BUSY],
        grid: None,
    }),
    goes_with: &[],
    clashes: &[],
};

/// Three kicks a bar in an uneven figure, none of them a steady pulse.
pub static BROKEN_KICK: Trait = Trait {
    number: 6,
    key: "kick.broken_kick",
    shape: TraitShape::OneOf(TraitRow::Kick),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A fast two-kick bar that leaves beats 2 and 4 to the snare.
pub static KICK_ON_ONE_AND_THE_AND_OF_THREE: Trait = Trait {
    number: 7,
    key: "kick.kick_on_one_and_the_and_of_three",
    shape: TraitShape::OneOf(TraitRow::Kick),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A kick on the riff's loud notes, or on every one of its notes.
pub static KICK_WITH_THE_RIFF: Trait = Trait {
    number: 8,
    key: "kick.kick_with_the_riff",
    shape: TraitShape::OneOf(TraitRow::Kick),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A steady stream of sixteenth kicks under everything.
pub static TWO_BASS_DRUMS_IN_SIXTEENTHS: Trait = Trait {
    number: 9,
    key: "kick.two_bass_drums_in_sixteenths",
    shape: TraitShape::OneOf(TraitRow::Kick),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Short runs of very fast kicks, then the plain beat again.
pub static BURSTS_OF_TWO_BASS_DRUMS: Trait = Trait {
    number: 10,
    key: "kick.bursts_of_two_bass_drums",
    shape: TraitShape::Switch(Subject::Drums),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Kick on 1, after 2, and on 3, then one very loud hit on 4.
pub static BIG_ROOM_FIGURE: Trait = Trait {
    number: 11,
    key: "kick.big_room_figure",
    shape: TraitShape::OneOf(TraitRow::Kick),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// One and three, both loud.
pub(crate) static ONE_AND_THREE: Rhythm = Rhythm {
    key: "kick.one_and_three",
    of: &BEATS_ONE_AND_THREE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, N, L, N, N, N],
        added: None,
    }),
};

/// One and three, the first leaned on.
pub(crate) static ONE_AND_PLAIN_THREE: Rhythm = Rhythm {
    key: "kick.one_and_plain_three",
    of: &BEATS_ONE_AND_THREE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, N, P, N, N, N],
        added: None,
    }),
};

/// One and three, with a heavy fourth beat every second bar.
pub(crate) static ONE_AND_THREE_THEN_HEAVY_FOUR: Rhythm = Rhythm {
    key: "kick.one_and_three_then_heavy_four",
    of: &BEATS_ONE_AND_THREE,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, N, L, N, N, N],
        added: Some(&[N, N, N, N, N, N, L, N]),
    }),
};

/// One and three, with a soft push before three.
pub(crate) static SOFT_PUSH_TO_THREE: Rhythm = Rhythm {
    key: "kick.soft_push_to_three",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, S, L, N, N, N],
        added: None,
    }),
};

/// One and three, with a push before three.
pub(crate) static PUSH_TO_THREE: Rhythm = Rhythm {
    key: "kick.push_to_three",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, P, L, N, N, N],
        added: None,
    }),
};

/// One, a push as loud as the beats, and three.
pub(crate) static LOUD_PUSH_TO_THREE: Rhythm = Rhythm {
    key: "kick.loud_push_to_three",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, L, L, N, N, N],
        added: None,
    }),
};

/// One and three, with a kick before three and one after it.
pub(crate) static PUSHED_BEFORE_AND_AFTER_THREE: Rhythm = Rhythm {
    key: "kick.pushed_before_and_after_three",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, P, L, P, N, N],
        added: None,
    }),
};

/// One and three, with a kick before three and a loud one after it.
pub(crate) static PUSHED_BEFORE_AND_LOUD_AFTER_THREE: Rhythm = Rhythm {
    key: "kick.pushed_before_and_loud_after_three",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, P, L, L, N, N],
        added: None,
    }),
};

/// One and three, pushed before three, after it and before the next bar.
pub(crate) static PUSHED_THREE_TIMES: Rhythm = Rhythm {
    key: "kick.pushed_three_times",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, P, L, P, N, P],
        added: None,
    }),
};

/// One and three, with a soft push before each.
pub(crate) static SOFT_PUSHES_TO_THREE_AND_ONE: Rhythm = Rhythm {
    key: "kick.soft_pushes_to_three_and_one",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, S, L, N, N, S],
        added: None,
    }),
};

/// One and three, with a push as loud as the beats before each.
pub(crate) static LOUD_PUSHES_TO_THREE_AND_ONE: Rhythm = Rhythm {
    key: "kick.loud_pushes_to_three_and_one",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, L, L, N, N, L],
        added: None,
    }),
};

/// One, then the pushes to three and to the next bar, three left out.
pub(crate) static PUSHES_WITHOUT_THREE: Rhythm = Rhythm {
    key: "kick.pushes_without_three",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, L, N, N, N, L],
        added: None,
    }),
};

/// One and three, with a kick after three.
pub(crate) static PUSHED_AFTER_THREE: Rhythm = Rhythm {
    key: "kick.pushed_after_three",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, N, L, P, N, N],
        added: None,
    }),
};

/// One and three, with a soft kick after three.
pub(crate) static SOFTLY_PUSHED_AFTER_THREE: Rhythm = Rhythm {
    key: "kick.softly_pushed_after_three",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[P, N, N, N, P, S, N, N],
        added: None,
    }),
};

/// One and three, with a soft push into the next bar.
pub(crate) static SOFT_PUSH_TO_ONE: Rhythm = Rhythm {
    key: "kick.soft_push_to_one",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, N, L, N, N, S],
        added: None,
    }),
};

/// On triplets, one and three, each with a push before the beat it leads to.
pub(crate) static TRIPLET_PUSHES: Rhythm = Rhythm {
    key: "kick.triplet_pushes",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, N, N, P, P, N, N, N, P, N],
        added: None,
    }),
};

/// The same on triplets, all soft but one.
pub(crate) static SOFT_TRIPLET_PUSHES: Rhythm = Rhythm {
    key: "kick.soft_triplet_pushes",
    of: &PUSHED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[P, N, N, N, N, S, S, N, N, N, S, N],
        added: None,
    }),
};

/// Every beat, all loud.
pub(crate) static FOUR_LOUD: Rhythm = Rhythm {
    key: "kick.four_loud",
    of: &FOUR_ON_THE_FLOOR,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, L, N, L, N, L, N],
        added: None,
    }),
};

/// Every beat, one and three leaned on.
pub(crate) static FOUR_LEANING_ON_ONE_AND_THREE: Rhythm = Rhythm {
    key: "kick.four_leaning_on_one_and_three",
    of: &FOUR_ON_THE_FLOOR,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, P, N, L, N, P, N],
        added: None,
    }),
};

/// Every beat, all alike.
pub(crate) static FOUR_EVEN: Rhythm = Rhythm {
    key: "kick.four_even",
    of: &FOUR_ON_THE_FLOOR,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[P, N, P, N, P, N, P, N],
        added: None,
    }),
};

/// Every beat lightly, two and four softer.
pub(crate) static FEATHERED_LEANING_ON_ONE_AND_THREE: Rhythm = Rhythm {
    key: "kick.feathered_leaning_on_one_and_three",
    of: &FEATHERED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[P, N, S, N, P, N, S, N],
        added: None,
    }),
};

/// Every beat softly.
pub(crate) static FEATHERED_ALL_SOFT: Rhythm = Rhythm {
    key: "kick.feathered_all_soft",
    of: &FEATHERED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[S, N, S, N, S, N, S, N],
        added: None,
    }),
};

/// One, then the last sixteenths of one and of two.
pub(crate) static OFF_THE_BEAT: Rhythm = Rhythm {
    key: "kick.off_the_beat",
    of: &SYNCOPATED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, P, N, N, N, P, N, N, N, N, N, N, N, N],
        added: None,
    }),
};

/// The same, answered late in three.
pub(crate) static OFF_THE_BEAT_BUSY: Rhythm = Rhythm {
    key: "kick.off_the_beat_busy",
    of: &SYNCOPATED,
    name: None,
    played: RhythmContent::Drum(DrumPart {
        piece: KitPieceKind::Kick,
        bar: &[L, N, N, P, N, N, N, P, N, N, P, P, N, N, N, N],
        added: None,
    }),
};
