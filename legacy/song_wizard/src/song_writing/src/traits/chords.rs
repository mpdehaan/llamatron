// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The traits of chords.

use llamatron_strings::traits::MSG_CLASH_NO_NEXT_CHORD;

use crate::traits::{bass, Clash, Subject, Trait, TraitRow, TraitShape};

/// I, IV and V as three-note chords.
pub static THREE_PLAIN_CHORDS: Trait = Trait {
    number: 164,
    key: "chords.three_plain_chords",
    shape: TraitShape::OneOf(TraitRow::Progression),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// A lowered seventh on every chord.
pub static SEVENTH_CHORDS: Trait = Trait {
    number: 165,
    key: "chords.seventh_chords",
    shape: TraitShape::OneOf(TraitRow::ChordNotes),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Sevenths with a ninth added, or pieces of such chords.
pub static NINTH_CHORDS: Trait = Trait {
    number: 166,
    key: "chords.ninth_chords",
    shape: TraitShape::OneOf(TraitRow::ChordNotes),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Minor chords with a seventh.
pub static MINOR_SEVENTH_CHORDS: Trait = Trait {
    number: 167,
    key: "chords.minor_seventh_chords",
    shape: TraitShape::OneOf(TraitRow::ChordNotes),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Major sevenths, a minor fourth chord, added notes, on one chord in five or so.
pub static RICH_CHORDS_ON_SOME_CHORDS: Trait = Trait {
    number: 168,
    key: "chords.rich_chords_on_some_chords",
    shape: TraitShape::OneOf(TraitRow::ChordNotes),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Chords on the lowered seventh, sixth and third.
pub static FLAT_SIDE_CHORDS: Trait = Trait {
    number: 169,
    key: "chords.flat_side_chords",
    shape: TraitShape::OneOf(TraitRow::Progression),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The second, third and sixth chords, the major second before the fifth.
pub static WRITERS_CHORDS: Trait = Trait {
    number: 170,
    key: "chords.writers_chords",
    shape: TraitShape::OneOf(TraitRow::Progression),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// I, V, vi, IV, and its other orders.
pub static FOUR_CHORD_LOOP: Trait = Trait {
    number: 171,
    key: "chords.four_chord_loop",
    shape: TraitShape::OneOf(TraitRow::Progression),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The fourth chord over the home note, suspensions, passing chords, a close from IV to I.
pub static CHURCH_COLOR: Trait = Trait {
    number: 172,
    key: "chords.church_color",
    shape: TraitShape::Switch(Subject::Chords),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Seventh chords on the sixth, second and fifth, each leading to the next.
pub static CHAIN_OF_DOMINANTS: Trait = Trait {
    number: 173,
    key: "chords.chain_of_dominants",
    shape: TraitShape::OneOf(TraitRow::Progression),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The fifth chord with a major third at the turn of a minor song.
pub static MAJOR_FIFTH_CHORD_IN_MINOR: Trait = Trait {
    number: 174,
    key: "chords.major_fifth_chord_in_minor",
    shape: TraitShape::Switch(Subject::Chords),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The same chord for the whole song or track.
pub static ONE_CHORD: Trait = Trait {
    number: 175,
    key: "chords.one_chord",
    shape: TraitShape::OneOf(TraitRow::Progression),
    offered: None,
    goes_with: &[],
    clashes: &[
        Clash { with: &bass::WALKING_BASS, reason: MSG_CLASH_NO_NEXT_CHORD },
        Clash { with: &bass::LEAD_IN_NOTES, reason: MSG_CLASH_NO_NEXT_CHORD },
    ],
};

/// Two minor chords, going back and forth, for the whole track.
pub static TWO_MINOR_CHORDS: Trait = Trait {
    number: 176,
    key: "chords.two_minor_chords",
    shape: TraitShape::OneOf(TraitRow::Progression),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The chord's third replaced by the fourth or second, then returned.
pub static SUSPENSIONS_PUT_BACK: Trait = Trait {
    number: 217,
    key: "chords.suspensions_put_back",
    shape: TraitShape::Switch(Subject::Chords),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// The same chord shape on another root, out of the scale.
pub static ONE_CHORD_SHAPE_MOVED: Trait = Trait {
    number: 227,
    key: "chords.one_chord_shape_moved",
    shape: TraitShape::Switch(Subject::Keyboard),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// One chord for a bar or two while the band plays sixteenths.
pub static SLOW_CHORDS_UNDER_A_FAST_PULSE: Trait = Trait {
    number: 233,
    key: "chords.slow_chords_under_a_fast_pulse",
    shape: TraitShape::HowMuch(Subject::Chords),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Four chords of the minor scale, round and round.
pub static FOUR_CHORD_MINOR_LOOP: Trait = Trait {
    number: 234,
    key: "chords.four_chord_minor_loop",
    shape: TraitShape::OneOf(TraitRow::Progression),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Full, soft chords with a seventh and often a ninth, in a bed.
pub static SOFT_SEVENTH_AND_NINTH_CHORDS: Trait = Trait {
    number: 240,
    key: "chords.soft_seventh_and_ninth_chords",
    shape: TraitShape::OneOf(TraitRow::ChordNotes),
    offered: None,
    goes_with: &[],
    clashes: &[],
};

/// Two to four chords of four bars or more that could follow one another in any order.
pub static SLOW_CHORDS_WITH_NO_PULL_HOME: Trait = Trait {
    number: 248,
    key: "chords.slow_chords_with_no_pull_home",
    shape: TraitShape::OneOf(TraitRow::Progression),
    offered: None,
    goes_with: &[],
    clashes: &[],
};
