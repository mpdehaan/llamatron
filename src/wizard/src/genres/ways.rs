// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Ways of playing that several subgenres share, each a bar over the home chord: the guitar's, the bass's and the
//! keyboard's. A subgenre's file picks among these for each player's states and writes its own where none fits.
//! Every way is a recipe, judgment until it is measured.

use crate::band::{hit, Tone, Way};
use crate::touch::Touch;

/// Eighth-note places in a bar.
const ONE: usize = 0;
const ONE_AND: usize = 1;
const TWO: usize = 2;
const TWO_AND: usize = 3;
const THREE: usize = 4;
const THREE_AND: usize = 5;
const FOUR: usize = 6;
const FOUR_AND: usize = 7;
/// Lengths in eighths.
const EIGHTH: usize = 1;
const QUARTER: usize = 2;
const DOTTED_QUARTER: usize = 3;
const HALF: usize = 4;
const WHOLE: usize = 8;

/// A power chord struck once and left to ring through the bar.
pub static POWER_RINGING: Way = Way {
    hits: &[hit(ONE, WHOLE, Tone::Power, Touch::Accent)],
};

/// Palm-muted power chords on every eighth, the first accented: the verse's chug.
pub static POWER_MUTED_EIGHTHS: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, Tone::Power, Touch::Accent),
        hit(ONE_AND, EIGHTH, Tone::Power, Touch::Muted),
        hit(TWO, EIGHTH, Tone::Power, Touch::Muted),
        hit(TWO_AND, EIGHTH, Tone::Power, Touch::Muted),
        hit(THREE, EIGHTH, Tone::Power, Touch::Muted),
        hit(THREE_AND, EIGHTH, Tone::Power, Touch::Muted),
        hit(FOUR, EIGHTH, Tone::Power, Touch::Muted),
        hit(FOUR_AND, EIGHTH, Tone::Power, Touch::Muted),
    ],
};

/// Open power chords on every beat, ringing into the next: downstrokes.
pub static POWER_QUARTERS: Way = Way {
    hits: &[
        hit(ONE, QUARTER, Tone::Power, Touch::Accent),
        hit(TWO, QUARTER, Tone::Power, Touch::Plain),
        hit(THREE, QUARTER, Tone::Power, Touch::Accent),
        hit(FOUR, QUARTER, Tone::Power, Touch::Plain),
    ],
};

/// Open power chords pushed: the first held, the and of two pushed ahead of three, the last half rung out.
pub static POWER_PUSHED: Way = Way {
    hits: &[
        hit(ONE, DOTTED_QUARTER, Tone::Power, Touch::Accent),
        hit(TWO_AND, DOTTED_QUARTER, Tone::Power, Touch::Accent),
        hit(FOUR, QUARTER, Tone::Power, Touch::Plain),
    ],
};

/// A chord held through the bar.
pub static TRIAD_HELD: Way = Way {
    hits: &[hit(ONE, WHOLE, Tone::Triad, Touch::Plain)],
};

/// A chord an octave up held through the bar, struck harder.
pub static HIGH_TRIAD_HELD: Way = Way {
    hits: &[hit(ONE, WHOLE, Tone::HighTriad, Touch::Accent)],
};

/// A chord held for half the bar and struck again on three.
pub static TRIAD_HALVES: Way = Way {
    hits: &[
        hit(ONE, HALF, Tone::Triad, Touch::Accent),
        hit(THREE, HALF, Tone::Triad, Touch::Plain),
    ],
};

/// The root held through the bar.
pub static ROOT_HELD: Way = Way {
    hits: &[hit(ONE, WHOLE, Tone::Root, Touch::Plain)],
};

/// The root on the kick's places, one, the and of two and three: locked with the kick.
pub static ROOT_WITH_THE_KICK: Way = Way {
    hits: &[
        hit(ONE, DOTTED_QUARTER, Tone::Root, Touch::Accent),
        hit(TWO_AND, EIGHTH, Tone::Root, Touch::Plain),
        hit(THREE, HALF, Tone::Root, Touch::Plain),
    ],
};

/// The root on every eighth, pumping.
pub static ROOT_EIGHTHS: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, Tone::Root, Touch::Accent),
        hit(ONE_AND, EIGHTH, Tone::Root, Touch::Plain),
        hit(TWO, EIGHTH, Tone::Root, Touch::Plain),
        hit(TWO_AND, EIGHTH, Tone::Root, Touch::Plain),
        hit(THREE, EIGHTH, Tone::Root, Touch::Accent),
        hit(THREE_AND, EIGHTH, Tone::Root, Touch::Plain),
        hit(FOUR, EIGHTH, Tone::Root, Touch::Plain),
        hit(FOUR_AND, EIGHTH, Tone::Root, Touch::Plain),
    ],
};

/// The root pumping in eighths, jumping to the octave on four.
pub static ROOT_EIGHTHS_TO_OCTAVE: Way = Way {
    hits: &[
        hit(ONE, EIGHTH, Tone::Root, Touch::Accent),
        hit(ONE_AND, EIGHTH, Tone::Root, Touch::Plain),
        hit(TWO, EIGHTH, Tone::Root, Touch::Plain),
        hit(TWO_AND, EIGHTH, Tone::Root, Touch::Plain),
        hit(THREE, EIGHTH, Tone::Root, Touch::Accent),
        hit(THREE_AND, EIGHTH, Tone::Root, Touch::Plain),
        hit(FOUR, EIGHTH, Tone::Octave, Touch::Accent),
        hit(FOUR_AND, EIGHTH, Tone::Root, Touch::Plain),
    ],
};

/// A held note at the bar's end, where the tune has landed: the lead's answer.
pub static ANSWER_AT_THE_END: Way = Way {
    hits: &[hit(FOUR, QUARTER, Tone::Octave, Touch::Plain)],
};

/// The fifth then the octave, rising into the next bar: a fuller answer.
pub static ANSWER_RISING: Way = Way {
    hits: &[
        hit(THREE, QUARTER, Tone::Fifth, Touch::Plain),
        hit(FOUR, QUARTER, Tone::Octave, Touch::Accent),
    ],
};
