// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A loose musician's timing: each start of a clip's notes moved a little early or late, by chance from the play's seed,
//! after every generator has run.

use llamatron_math::{MersenneTwister, Rational, Seed};

use crate::units::milliseconds_as_whole_notes;

/// The furthest each step of looseness moves a start, in milliseconds.
const LOOSE_MILLISECONDS: i64 = 4;
/// What sets the seed of the starts' moves apart from the seed of the same musician's loudness and of every other
/// generator's.
const LOOSE_TIMING_SEED_OFFSET: i128 = 1 << 40;

/// How far each start of a clip's notes moves, later or earlier, in the order they start.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LooseTiming {
    moves: Vec<(Rational, Rational)>,
}

impl LooseTiming {
    /// The moves a looseness gives some starts, in order, at a tempo, drawn from a musician's seed.
    pub(crate) fn of(
        looseness: i64,
        starts: &[Rational],
        tempo: Rational,
        seed: i128,
    ) -> LooseTiming {
        let mut dice = MersenneTwister::new(Seed::Whole(seed + LOOSE_TIMING_SEED_OFFSET));
        let reach = i128::from(looseness * LOOSE_MILLISECONDS);
        let mut drawn = || milliseconds_as_whole_notes(dice.randint(-reach, reach) as i64, tempo);
        LooseTiming { moves: starts.iter().map(|start| (*start, drawn())).collect() }
    }

    /// How much later a note starting at a time plays, early being less than nothing.
    pub(crate) fn moved(&self, time: Rational) -> Rational {
        let found = self.moves.binary_search_by_key(&time, |(start, _)| *start);
        found.map_or(Rational::ZERO, |place| self.moves[place].1)
    }
}
