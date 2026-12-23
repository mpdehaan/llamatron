// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of the band playing together.

use llamatron_strings::traits::MSG_CLASH_THREE_PLACES;

use crate::traits::{bass, feel, kick, Clash, Subject, Trait, TraitRow, TraitShape};

/// An eighth and two sixteenths on each beat, damped, on the low home note, by the guitars and the bass
/// together, the chords changing on top (the kick echoes it, or drives straight; reversed; the triplet gallop).
pub static GALLOP: Trait = Trait {
    number: 73,
    key: "together.gallop",
    shape: TraitShape::OneOf(TraitRow::Together),
    offered: None,
    goes_with: &[&bass::BASS_DOUBLES_THE_RIFF, &kick::KICK_WITH_THE_RIFF],
    clashes: &[
        Clash { with: &feel::SWING, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::SHUFFLE, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::TWELVE_EIGHT, reason: MSG_CLASH_THREE_PLACES },
    ],
};

/// A stream of fast damped sixteenths on the low home note or the chord's root, by the guitars and the bass
/// together (the kick with them, or a fast two-step).
pub static MUTED_SIXTEENTHS: Trait = Trait {
    number: 74,
    key: "together.muted_sixteenths",
    shape: TraitShape::OneOf(TraitRow::Together),
    offered: None,
    goes_with: &[&bass::BASS_DOUBLES_THE_RIFF, &kick::KICK_WITH_THE_RIFF],
    clashes: &[
        Clash { with: &feel::SWING, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::SHUFFLE, reason: MSG_CLASH_THREE_PLACES },
        Clash { with: &feel::TWELVE_EIGHT, reason: MSG_CLASH_THREE_PLACES },
    ],
};

/// The guitars and the bass play the riff on the same notes, the bass an octave lower (the kick on its loud
/// notes, on every note, or straight).
pub static RIFF_IN_UNISON: Trait = Trait {
    number: 106,
    key: "together.riff_in_unison",
    shape: TraitShape::OneOf(TraitRow::Together),
    offered: None,
    goes_with: &[&bass::BASS_DOUBLES_THE_RIFF, &kick::KICK_WITH_THE_RIFF],
    clashes: &[],
};

/// A damped riff on one to three pitches whose silences weigh as much as its notes, the bass and the kick on
/// every one of its notes.
pub static POWER_GROOVE: Trait = Trait {
    number: 108,
    key: "together.power_groove",
    shape: TraitShape::OneOf(TraitRow::Together),
    offered: None,
    goes_with: &[&bass::BASS_DOUBLES_THE_RIFF, &kick::KICK_WITH_THE_RIFF],
    clashes: &[],
};

/// Each player has a short part that repeats exactly, and few sixteenths are struck by two players.
pub static PARTS_IN_EACH_OTHERS_GAPS: Trait = Trait {
    number: 203,
    key: "together.parts_in_each_others_gaps",
    shape: TraitShape::OneOf(TraitRow::Together),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Every player hits beat 1 hard, then they scatter.
pub static EVERYONE_ON_BEAT_ONE: Trait = Trait {
    number: 204,
    key: "together.everyone_on_beat_one",
    shape: TraitShape::OneOf(TraitRow::Together),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The chord parts stand under and over the tune, never on its notes.
pub static TUNES_OCTAVE_LEFT_CLEAR: Trait = Trait {
    number: 205,
    key: "together.tunes_octave_left_clear",
    shape: TraitShape::Switch(Subject::Band),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// No drum or percussion part at all.
pub static NO_DRUMS: Trait = Trait {
    number: 206,
    key: "together.no_drums",
    shape: TraitShape::Switch(Subject::Drums),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The same riff from both sides.
pub static TWO_RHYTHM_GUITARS_LEFT_AND_RIGHT: Trait = Trait {
    number: 237,
    key: "together.two_rhythm_guitars_left_and_right",
    shape: TraitShape::Switch(Subject::Guitar),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Never more than three or four parts at once, the drums counted as one part.
pub static LIMIT_ON_HOW_MANY_PARTS_PLAY: Trait = Trait {
    number: 242,
    key: "together.limit_on_how_many_parts_play",
    shape: TraitShape::OneOf(TraitRow::PartsAtOnce),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Each layer repeats after its own number of bars, so the layers never meet the same way twice.
pub static LOOPS_OF_UNEQUAL_LENGTH: Trait = Trait {
    number: 249,
    key: "together.loops_of_unequal_length",
    shape: TraitShape::OneOf(TraitRow::Loop),
    offered: None,
    goes_with: &[],
    clashes: &[],
};
