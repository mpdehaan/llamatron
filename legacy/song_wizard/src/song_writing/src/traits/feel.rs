// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the feel, which every player shares.

use llamatron_strings::traits::MSG_CLASH_THREE_PLACES;

use crate::traits::{
    bass, cymbals, fills, guitar, keyboard, together, tune, Clash, Subject, Trait, TraitRow,
    TraitShape,
};

/// Two even notes to a beat.
pub static STRAIGHT_EIGHTHS: Trait = Trait {
    number: 177,
    key: "feel.straight_eighths",
    shape: TraitShape::OneOf(TraitRow::Feel),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Four even notes to a beat.
pub static STRAIGHT_SIXTEENTHS: Trait = Trait {
    number: 178,
    key: "feel.straight_sixteenths",
    shape: TraitShape::OneOf(TraitRow::Feel),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Each pair of eighths long then short, the ride and the walking bass leading (light, heavy).
pub static SWING: Trait = Trait {
    number: 179,
    key: "feel.swing",
    shape: TraitShape::OneOf(TraitRow::Feel),
    offered: None,
    goes_with: &[&cymbals::SWING_RIDE, &bass::WALKING_BASS],
    clashes: &[
        Clash { with: &cymbals::SIXTEENTH_NOTE_HI_HAT, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &bass::FUNK, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &bass::SIXTEENTHS_ON_THE_ROOT, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &together::GALLOP, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &together::MUTED_SIXTEENTHS, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &guitar::SIXTEENTH_NOTE_SCRATCH, reason: MSG_CLASH_THREE_PLACES },
    ],
};

/// Every player chugs the long-short pair on every beat.
pub static SHUFFLE: Trait = Trait {
    number: 180,
    key: "feel.shuffle",
    shape: TraitShape::OneOf(TraitRow::Feel),
    offered: None,
    goes_with: &[&guitar::BLUES_RHYTHM],
    clashes: &[
        Clash { with: &cymbals::SIXTEENTH_NOTE_HI_HAT, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &bass::FUNK, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &bass::SIXTEENTHS_ON_THE_ROOT, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &together::GALLOP, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &together::MUTED_SIXTEENTHS, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &guitar::SIXTEENTH_NOTE_SCRATCH, reason: MSG_CLASH_THREE_PLACES },
    ],
};

/// The second and fourth sixteenth of each beat a little late.
pub static LIGHT_SWING_ON_THE_SIXTEENTHS: Trait = Trait {
    number: 181,
    key: "feel.light_swing_on_the_sixteenths",
    shape: TraitShape::OneOf(TraitRow::Feel),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Every beat in three; twelve triplet notes a bar somewhere in the band.
pub static TWELVE_EIGHT: Trait = Trait {
    number: 182,
    key: "feel.twelve_eight",
    shape: TraitShape::OneOf(TraitRow::Feel),
    offered: None,
    goes_with: &[
        &bass::TWELVE_EIGHT_BASS,
        &keyboard::TWELVE_TRIPLET_CHORDS,
        &fills::FILLS_IN_TRIPLETS,
        &tune::TRIPLET_TUNE_WITH_TURNS,
    ],
    clashes: &[
        Clash { with: &cymbals::SIXTEENTH_NOTE_HI_HAT, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &bass::FUNK, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &bass::SIXTEENTHS_ON_THE_ROOT, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &together::GALLOP, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &together::MUTED_SIXTEENTHS, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &guitar::SIXTEENTH_NOTE_SCRATCH, reason: MSG_CLASH_THREE_PLACES },
    ],
};

/// A light lilt on the eighths, less than a swing.
pub static BOUNCE: Trait = Trait {
    number: 183,
    key: "feel.bounce",
    shape: TraitShape::OneOf(TraitRow::Feel),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// No player early or late.
pub static TIGHT_ON_THE_GRID: Trait = Trait {
    number: 184,
    key: "feel.tight_on_the_grid",
    shape: TraitShape::OneOf(TraitRow::Lean),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Everything a little late, lazily.
pub static WHOLE_BAND_BEHIND_THE_BEAT: Trait = Trait {
    number: 185,
    key: "feel.whole_band_behind_the_beat",
    shape: TraitShape::OneOf(TraitRow::Lean),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The band's pulse feels half as fast as the tempo says.
pub static HALF_TIME_FEEL: Trait = Trait {
    number: 186,
    key: "feel.half_time_feel",
    shape: TraitShape::Switch(Subject::Band),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The first and third beats are the heavy ones.
pub static BEAT_LEANS_ON_ONE_AND_THREE: Trait = Trait {
    number: 209,
    key: "feel.beat_leans_on_one_and_three",
    shape: TraitShape::Switch(Subject::Band),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A bar that is loose inside, as a drummer played it, and the same every time round.
pub static PLAYED_BAR_REPEATED_EXACTLY: Trait = Trait {
    number: 239,
    key: "feel.played_bar_repeated_exactly",
    shape: TraitShape::OneOf(TraitRow::PlayedBy),
    offered: None,
    goes_with: &[],
    clashes: &[],
};
