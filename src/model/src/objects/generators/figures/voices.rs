// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a figure is written with: places and lengths in a bar, the notes of a chord, and how hard each strike is.

/// Sixteenths and triplet eighths are both whole numbers of these ticks.
pub const TICKS_A_WHOLE_NOTE: i64 = 48;

pub const SIXTEENTH: i64 = 3;
pub const TRIPLET: i64 = 4;
pub const EIGHTH: i64 = 6;
pub const QUARTER: i64 = 12;
pub const DOTTED_QUARTER: i64 = 18;
pub const HALF: i64 = 24;
pub const WHOLE: i64 = TICKS_A_WHOLE_NOTE;
pub const BAR: i64 = TICKS_A_WHOLE_NOTE;

/// The eighths of a bar of four beats, in ticks from the start of the bar.
pub const ONE: i64 = 0;
pub const ONE_AND: i64 = 6;
pub const TWO: i64 = 12;
pub const TWO_AND: i64 = 18;
pub const THREE: i64 = 24;
pub const THREE_AND: i64 = 30;
pub const FOUR: i64 = 36;
pub const FOUR_AND: i64 = 42;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordTone {
    Root,
    Third,
    Fourth,
    Fifth,
    Sixth,
    Seventh,
    Ninth,
}

/// Octaves are counted from the chord's root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FigureTone {
    pub tone: ChordTone,
    pub octaves: i64,
}

/// How hard a strike is, compared with the chord it replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrikeTouch {
    Full,
    Plain,
    Soft,
}

const PLAIN_SHARE: (i64, i64) = (7, 8);
const SOFT_SHARE: (i64, i64) = (5, 7);

impl StrikeTouch {
    pub fn loudness(self, chord: i64) -> i64 {
        let (part, of) = match self {
            StrikeTouch::Full => return chord,
            StrikeTouch::Plain => PLAIN_SHARE,
            StrikeTouch::Soft => SOFT_SHARE,
        };
        (chord * part / of).max(1)
    }
}

/// `at` is in ticks from the start of the figure, which can be longer than a bar.
#[derive(Clone, Copy, Debug)]
pub struct FigureStrike {
    pub at: i64,
    pub lasts: i64,
    pub voices: &'static [FigureTone],
    pub touch: StrikeTouch,
}

impl FigureStrike {
    pub(super) const fn touched(self, touch: StrikeTouch) -> FigureStrike {
        FigureStrike { touch, ..self }
    }
}

pub(super) const fn strike(at: i64, lasts: i64, voices: &'static [FigureTone]) -> FigureStrike {
    FigureStrike { at, lasts, voices, touch: StrikeTouch::Full }
}

pub(super) const fn plain(at: i64, lasts: i64, voices: &'static [FigureTone]) -> FigureStrike {
    strike(at, lasts, voices).touched(StrikeTouch::Plain)
}

pub(super) const fn soft(at: i64, lasts: i64, voices: &'static [FigureTone]) -> FigureStrike {
    strike(at, lasts, voices).touched(StrikeTouch::Soft)
}

/// Strikes one after another, each lasting until the next.
pub(super) const fn evenly<const COUNT: usize>(
    lasts: i64,
    touch: StrikeTouch,
    voices: [&'static [FigureTone]; COUNT],
) -> [FigureStrike; COUNT] {
    let mut strikes = [strike(ONE, lasts, REST); COUNT];
    let mut place = 0;
    while place < COUNT {
        strikes[place] = strike(place as i64 * lasts, lasts, voices[place]).touched(touch);
        place += 1;
    }
    strikes
}

/// Strikes one after another, the first of every group of `every` louder than the rest.
pub(super) const fn accented<const COUNT: usize>(
    lasts: i64,
    every: usize,
    voices: [&'static [FigureTone]; COUNT],
) -> [FigureStrike; COUNT] {
    let mut strikes = evenly(lasts, StrikeTouch::Plain, voices);
    let mut place = 0;
    while place < COUNT {
        strikes[place] = strikes[place].touched(StrikeTouch::Full);
        place += every;
    }
    strikes
}

const fn tone(tone: ChordTone, octaves: i64) -> FigureTone {
    FigureTone { tone, octaves }
}

const ROOT: FigureTone = tone(ChordTone::Root, 0);
const THIRD: FigureTone = tone(ChordTone::Third, 0);
const FOURTH: FigureTone = tone(ChordTone::Fourth, 0);
const FIFTH: FigureTone = tone(ChordTone::Fifth, 0);
const SIXTH: FigureTone = tone(ChordTone::Sixth, 0);
const SEVENTH: FigureTone = tone(ChordTone::Seventh, 0);
const OCTAVE: FigureTone = tone(ChordTone::Root, 1);
const TENTH: FigureTone = tone(ChordTone::Third, 1);
const HIGH_FIFTH: FigureTone = tone(ChordTone::Fifth, 1);
const LOW_ROOT: FigureTone = tone(ChordTone::Root, -1);
const LOW_FIFTH: FigureTone = tone(ChordTone::Fifth, -1);
const LOWEST_ROOT: FigureTone = tone(ChordTone::Root, -2);
const LOWEST_FIFTH: FigureTone = tone(ChordTone::Fifth, -2);

pub(super) const REST: &[FigureTone] = &[];
pub(super) const TRIAD: &[FigureTone] = &[ROOT, THIRD, FIFTH];
pub(super) const TRIAD_AND_OCTAVE: &[FigureTone] = &[ROOT, THIRD, FIFTH, OCTAVE];
pub(super) const TRIAD_OVER_LOW_ROOT: &[FigureTone] = &[LOW_ROOT, ROOT, THIRD, FIFTH];
pub(super) const HIGH_TRIAD: &[FigureTone] = &[OCTAVE, TENTH, HIGH_FIFTH];
pub(super) const LOWER_PAIR: &[FigureTone] = &[ROOT, THIRD];
pub(super) const LOWER_PAIR_OVER_LOW_ROOT: &[FigureTone] = &[LOW_ROOT, ROOT, THIRD];
pub(super) const LOWER_PAIR_OVER_LOW_FIFTH: &[FigureTone] = &[LOW_FIFTH, ROOT, THIRD];
pub(super) const LOW_OCTAVE_ROOTS: &[FigureTone] = &[LOWEST_ROOT, LOW_ROOT];
pub(super) const LOW_OCTAVE_FIFTHS: &[FigureTone] = &[LOWEST_FIFTH, LOW_FIFTH];
pub(super) const SHELL: &[FigureTone] = &[ROOT, THIRD, SEVENTH];
pub(super) const ROOT_AND_FIFTH: &[FigureTone] = &[ROOT, FIFTH];
pub(super) const ROOT_AND_SIXTH: &[FigureTone] = &[ROOT, SIXTH];
pub(super) const FOURTH_CHORD: &[FigureTone] = &[ROOT, FOURTH, FIFTH];
pub(super) const NEIGHBOR_OVER_LOW_ROOT: &[FigureTone] = &[LOW_ROOT, ROOT, FOURTH, SIXTH];
pub(super) const THIRD_AND_SEVENTH: &[FigureTone] = &[THIRD, SEVENTH];
pub(super) const HIGH_OCTAVE_ROOTS: &[FigureTone] = &[OCTAVE, tone(ChordTone::Root, 2)];

pub(super) const ROOT_ALONE: &[FigureTone] = &[ROOT];
pub(super) const THIRD_ALONE: &[FigureTone] = &[THIRD];
pub(super) const FIFTH_ALONE: &[FigureTone] = &[FIFTH];
pub(super) const SIXTH_ALONE: &[FigureTone] = &[SIXTH];
pub(super) const SEVENTH_ALONE: &[FigureTone] = &[SEVENTH];
pub(super) const OCTAVE_ALONE: &[FigureTone] = &[OCTAVE];
pub(super) const TENTH_ALONE: &[FigureTone] = &[TENTH];
pub(super) const HIGH_FIFTH_ALONE: &[FigureTone] = &[HIGH_FIFTH];
pub(super) const HIGH_SIXTH_ALONE: &[FigureTone] = &[tone(ChordTone::Sixth, 1)];
pub(super) const HIGH_SEVENTH_ALONE: &[FigureTone] = &[tone(ChordTone::Seventh, 1)];
pub(super) const LOW_ROOT_ALONE: &[FigureTone] = &[LOW_ROOT];
pub(super) const LOW_FIFTH_ALONE: &[FigureTone] = &[LOW_FIFTH];
pub(super) const HIGHEST_ROOT_ALONE: &[FigureTone] = &[tone(ChordTone::Root, 2)];
