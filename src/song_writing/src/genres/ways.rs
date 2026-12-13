// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ways of playing that several subgenres share, each a bar over the home chord: the guitar's, the bass's and the
//! keyboard's. A subgenre's file picks among these for each player's states and writes its own where none fits.
//! Every way is a recipe, judgment until it is measured.

use crate::band::{hit, HitTone, Way};
use crate::touch::Touch;

/// Eighth-note places in a bar, which a subgenre's own ways are written with too.
pub(crate) const ONE: usize = 0;
pub(crate) const ONE_AND: usize = 1;
pub(crate) const TWO: usize = 2;
pub(crate) const TWO_AND: usize = 3;
pub(crate) const THREE: usize = 4;
pub(crate) const THREE_AND: usize = 5;
pub(crate) const FOUR: usize = 6;
pub(crate) const FOUR_AND: usize = 7;
/// Lengths in eighths.
pub(crate) const EIGHTH: usize = 1;
pub(crate) const QUARTER: usize = 2;
pub(crate) const DOTTED_QUARTER: usize = 3;
pub(crate) const HALF: usize = 4;
pub(crate) const WHOLE: usize = 8;

/// A power chord struck once and left to ring through the bar.
pub(crate) static POWER_RINGING: Way =
    Way { hits: &[hit(ONE, WHOLE, HitTone::Power, Touch::Accent)] };

/// A chord held through the bar.
pub(crate) static TRIAD_HELD: Way = Way { hits: &[hit(ONE, WHOLE, HitTone::Triad, Touch::Plain)] };

/// A chord an octave up held through the bar, struck harder.
pub(crate) static HIGH_TRIAD_HELD: Way =
    Way { hits: &[hit(ONE, WHOLE, HitTone::HighTriad, Touch::Accent)] };

/// A chord held for half the bar and struck again on three.
pub(crate) static TRIAD_HALVES: Way = Way {
    hits: &[
        hit(ONE, HALF, HitTone::Triad, Touch::Accent),
        hit(THREE, HALF, HitTone::Triad, Touch::Plain),
    ],
};

/// The root held through the bar.
pub(crate) static ROOT_HELD: Way = Way { hits: &[hit(ONE, WHOLE, HitTone::Root, Touch::Plain)] };

/// The root on the kick's places, one, the and of two and three: locked with the kick.
pub(crate) static ROOT_WITH_THE_KICK: Way = Way {
    hits: &[
        hit(ONE, DOTTED_QUARTER, HitTone::Root, Touch::Accent),
        hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Plain),
        hit(THREE, HALF, HitTone::Root, Touch::Plain),
    ],
};

/// The root on every eighth, pumping.
pub(crate) static ROOT_EIGHTHS: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
        hit(ONE_AND, EIGHTH, HitTone::Root, Touch::Plain),
        hit(TWO, EIGHTH, HitTone::Root, Touch::Plain),
        hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Plain),
        hit(THREE, EIGHTH, HitTone::Root, Touch::Accent),
        hit(THREE_AND, EIGHTH, HitTone::Root, Touch::Plain),
        hit(FOUR, EIGHTH, HitTone::Root, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Root, Touch::Plain),
    ],
};

/// The root pumping in eighths, jumping to the octave on four.
pub(crate) static ROOT_EIGHTHS_TO_OCTAVE: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
        hit(ONE_AND, EIGHTH, HitTone::Root, Touch::Plain),
        hit(TWO, EIGHTH, HitTone::Root, Touch::Plain),
        hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Plain),
        hit(THREE, EIGHTH, HitTone::Root, Touch::Accent),
        hit(THREE_AND, EIGHTH, HitTone::Root, Touch::Plain),
        hit(FOUR, EIGHTH, HitTone::Octave, Touch::Accent),
        hit(FOUR_AND, EIGHTH, HitTone::Root, Touch::Plain),
    ],
};

/// A held note at the bar's end, where the tune has landed: the lead's answer.
pub(crate) static ANSWER_AT_THE_END: Way =
    Way { hits: &[hit(FOUR, QUARTER, HitTone::Octave, Touch::Plain)] };

/// The fifth then the octave, rising into the next bar: a fuller answer.
pub(crate) static ANSWER_RISING: Way = Way {
    hits: &[
        hit(THREE, QUARTER, HitTone::Fifth, Touch::Plain),
        hit(FOUR, QUARTER, HitTone::Octave, Touch::Accent),
    ],
};

/// The octave then the fifth, falling back toward the tune: an answer that settles.
pub(crate) static ANSWER_FALLING: Way = Way {
    hits: &[
        hit(THREE, QUARTER, HitTone::Octave, Touch::Accent),
        hit(FOUR, QUARTER, HitTone::Fifth, Touch::Plain),
    ],
};

/// The fifth, the sixth and the octave run up in the bar's second half: the retired sixties template's flute figure.
pub(crate) static LITTLE_RUN_UP: Way = Way {
    hits: &[
        hit(THREE, EIGHTH, HitTone::Fifth, Touch::Soft),
        hit(THREE_AND, EIGHTH, HitTone::Sixth, Touch::Plain),
        hit(FOUR, QUARTER, HitTone::Octave, Touch::Accent),
    ],
};

/// The chord on every beat: the retired templates' "organ held", which strikes it in quarters.
pub(crate) static TRIAD_QUARTERS: Way = Way {
    hits: &[
        hit(ONE, QUARTER, HitTone::Triad, Touch::Accent),
        hit(TWO, QUARTER, HitTone::Triad, Touch::Plain),
        hit(THREE, QUARTER, HitTone::Triad, Touch::Accent),
        hit(FOUR, QUARTER, HitTone::Triad, Touch::Plain),
    ],
};

/// The chord on every eighth, the beats leaned on: a piano pounding.
pub(crate) static TRIAD_EIGHTHS: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, HitTone::Triad, Touch::Accent),
        hit(ONE_AND, EIGHTH, HitTone::Triad, Touch::Soft),
        hit(TWO, EIGHTH, HitTone::Triad, Touch::Plain),
        hit(TWO_AND, EIGHTH, HitTone::Triad, Touch::Soft),
        hit(THREE, EIGHTH, HitTone::Triad, Touch::Accent),
        hit(THREE_AND, EIGHTH, HitTone::Triad, Touch::Soft),
        hit(FOUR, EIGHTH, HitTone::Triad, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Triad, Touch::Soft),
    ],
};

/// The chord an octave up on every eighth, every one struck hard: the pounding at its fullest.
pub(crate) static HIGH_TRIAD_EIGHTHS: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, HitTone::HighTriad, Touch::Accent),
        hit(ONE_AND, EIGHTH, HitTone::HighTriad, Touch::Plain),
        hit(TWO, EIGHTH, HitTone::HighTriad, Touch::Accent),
        hit(TWO_AND, EIGHTH, HitTone::HighTriad, Touch::Plain),
        hit(THREE, EIGHTH, HitTone::HighTriad, Touch::Accent),
        hit(THREE_AND, EIGHTH, HitTone::HighTriad, Touch::Plain),
        hit(FOUR, EIGHTH, HitTone::HighTriad, Touch::Accent),
        hit(FOUR_AND, EIGHTH, HitTone::HighTriad, Touch::Plain),
    ],
};

/// The chord short on every and, the beats left to the drums: the retired sixties template's "organ stabs".
pub(crate) static TRIAD_OFFBEATS: Way = Way {
    hits: &[
        hit(ONE_AND, EIGHTH, HitTone::Triad, Touch::Plain),
        hit(TWO_AND, EIGHTH, HitTone::Triad, Touch::Plain),
        hit(THREE_AND, EIGHTH, HitTone::Triad, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Triad, Touch::Accent),
    ],
};

/// A short chord on the and of two and a longer one on three: the retired templates' horns answering.
pub(crate) static HORN_PUSH_TO_THREE: Way = Way {
    hits: &[
        hit(TWO_AND, EIGHTH, HitTone::Triad, Touch::Accent),
        hit(THREE, QUARTER, HitTone::Triad, Touch::Plain),
    ],
};

/// One short chord on the first beat, the rest of the bar left open: a stab.
pub(crate) static HORN_STAB_ON_ONE: Way =
    Way { hits: &[hit(ONE, EIGHTH, HitTone::Triad, Touch::Accent)] };

/// A short chord on the and of three and a held one on four, answering the line before.
pub(crate) static HORN_ANSWER_LATE: Way = Way {
    hits: &[
        hit(THREE_AND, EIGHTH, HitTone::HighTriad, Touch::Accent),
        hit(FOUR, QUARTER, HitTone::HighTriad, Touch::Plain),
    ],
};

/// The voices answering in the bar's second half, two short chords and a held one: the retired templates'
/// "answering" voices.
pub(crate) static VOICES_ANSWER: Way = Way {
    hits: &[
        hit(THREE, EIGHTH, HitTone::Triad, Touch::Plain),
        hit(THREE_AND, EIGHTH, HitTone::Triad, Touch::Plain),
        hit(FOUR, QUARTER, HitTone::Triad, Touch::Accent),
    ],
};

/// The root on every beat.
pub(crate) static ROOT_QUARTERS: Way = Way {
    hits: &[
        hit(ONE, QUARTER, HitTone::Root, Touch::Accent),
        hit(TWO, QUARTER, HitTone::Root, Touch::Plain),
        hit(THREE, QUARTER, HitTone::Root, Touch::Accent),
        hit(FOUR, QUARTER, HitTone::Root, Touch::Plain),
    ],
};

/// The root held for half the bar and the fifth for the other half.
pub(crate) static ROOT_AND_FIFTH_HALVES: Way = Way {
    hits: &[
        hit(ONE, HALF, HitTone::Root, Touch::Accent),
        hit(THREE, HALF, HitTone::Fifth, Touch::Plain),
    ],
};

/// The root and the fifth, each a dotted quarter with a pickup of its own: the retired templates' "roots and fifths".
pub(crate) static ROOT_AND_FIFTH: Way = Way {
    hits: &[
        hit(ONE, DOTTED_QUARTER, HitTone::Root, Touch::Accent),
        hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Soft),
        hit(THREE, DOTTED_QUARTER, HitTone::Fifth, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Soft),
    ],
};

/// The root and the fifth with a rest after each: the verse's roots and fifths, leaving space.
pub(crate) static ROOT_AND_FIFTH_SPACED: Way = Way {
    hits: &[
        hit(ONE, DOTTED_QUARTER, HitTone::Root, Touch::Accent),
        hit(THREE, DOTTED_QUARTER, HitTone::Fifth, Touch::Plain),
    ],
};

/// The root and the fifth, jumping to the octave at the bar's end: the chorus's roots and fifths.
pub(crate) static ROOT_FIFTH_TO_OCTAVE: Way = Way {
    hits: &[
        hit(ONE, DOTTED_QUARTER, HitTone::Root, Touch::Accent),
        hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Soft),
        hit(THREE, QUARTER, HitTone::Fifth, Touch::Plain),
        hit(FOUR, EIGHTH, HitTone::Fifth, Touch::Soft),
        hit(FOUR_AND, EIGHTH, HitTone::Octave, Touch::Accent),
    ],
};

/// The root, third, fifth and sixth, one a beat: the boogie's walk.
pub(crate) static BOOGIE_WALK: Way = Way {
    hits: &[
        hit(ONE, QUARTER, HitTone::Root, Touch::Accent),
        hit(TWO, QUARTER, HitTone::Third, Touch::Plain),
        hit(THREE, QUARTER, HitTone::Fifth, Touch::Accent),
        hit(FOUR, QUARTER, HitTone::Sixth, Touch::Plain),
    ],
};

/// The boogie's walk with each note struck twice, in eighths.
pub(crate) static BOOGIE_EIGHTHS: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
        hit(ONE_AND, EIGHTH, HitTone::Root, Touch::Soft),
        hit(TWO, EIGHTH, HitTone::Third, Touch::Plain),
        hit(TWO_AND, EIGHTH, HitTone::Third, Touch::Soft),
        hit(THREE, EIGHTH, HitTone::Fifth, Touch::Accent),
        hit(THREE_AND, EIGHTH, HitTone::Fifth, Touch::Soft),
        hit(FOUR, EIGHTH, HitTone::Sixth, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Sixth, Touch::Soft),
    ],
};

/// The boogie up to the octave and back down in eighths: the retired templates' "walking boogie" in one bar.
pub(crate) static BOOGIE_UP_AND_BACK: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, HitTone::Root, Touch::Accent),
        hit(ONE_AND, EIGHTH, HitTone::Third, Touch::Plain),
        hit(TWO, EIGHTH, HitTone::Fifth, Touch::Plain),
        hit(TWO_AND, EIGHTH, HitTone::Sixth, Touch::Plain),
        hit(THREE, EIGHTH, HitTone::Octave, Touch::Accent),
        hit(THREE_AND, EIGHTH, HitTone::Sixth, Touch::Plain),
        hit(FOUR, EIGHTH, HitTone::Fifth, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Third, Touch::Plain),
    ],
};

/// The octave, seventh, sixth and fifth, one a beat: the retired sixties template's "walking down".
pub(crate) static WALKING_DOWN: Way = Way {
    hits: &[
        hit(ONE, QUARTER, HitTone::Octave, Touch::Accent),
        hit(TWO, QUARTER, HitTone::Seventh, Touch::Plain),
        hit(THREE, QUARTER, HitTone::Sixth, Touch::Plain),
        hit(FOUR, QUARTER, HitTone::Fifth, Touch::Plain),
    ],
};

/// The root held, then the third, the fifth and back through the sixth: the retired templates' "melodic and busy".
pub(crate) static MELODIC_BUSY: Way = Way {
    hits: &[
        hit(ONE, QUARTER, HitTone::Root, Touch::Accent),
        hit(TWO, EIGHTH, HitTone::Root, Touch::Soft),
        hit(TWO_AND, EIGHTH, HitTone::Third, Touch::Plain),
        hit(THREE, QUARTER, HitTone::Fifth, Touch::Accent),
        hit(FOUR, EIGHTH, HitTone::Sixth, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Soft),
    ],
};

/// The busy melodic line reaching up to the octave and falling back.
pub(crate) static MELODIC_BUSY_HIGH: Way = Way {
    hits: &[
        hit(ONE, QUARTER, HitTone::Root, Touch::Accent),
        hit(TWO, EIGHTH, HitTone::Fifth, Touch::Plain),
        hit(TWO_AND, EIGHTH, HitTone::Sixth, Touch::Plain),
        hit(THREE, QUARTER, HitTone::Octave, Touch::Accent),
        hit(FOUR, EIGHTH, HitTone::Sixth, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Soft),
    ],
};

/// The root long with a pickup, then the fifth, the sixth and the fifth: the retired blues template's "slow walk".
pub(crate) static SLOW_WALK: Way = Way {
    hits: &[
        hit(ONE, DOTTED_QUARTER, HitTone::Root, Touch::Accent),
        hit(TWO_AND, EIGHTH, HitTone::Root, Touch::Soft),
        hit(THREE, QUARTER, HitTone::Fifth, Touch::Plain),
        hit(FOUR, EIGHTH, HitTone::Sixth, Touch::Plain),
        hit(FOUR_AND, EIGHTH, HitTone::Fifth, Touch::Soft),
    ],
};
