// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The seeds of plays: one drawn fresh for every play, so that each makes random choices of its own.

use llamatron_engine::realizer::draw_seed;
use llamatron_math::mersenne_twister::MersenneTwister;
#[cfg(feature = "testing")]
use llamatron_math::mersenne_twister::Seed;

/// What each new play's seed is drawn from, seeded from the clock at the first play unless a test seeds it.
#[derive(Default)]
pub(crate) struct PlaySeeds {
    source: Option<MersenneTwister>,
}

impl PlaySeeds {
    /// A new play's seed.
    pub(crate) fn draw(&mut self) -> i64 {
        draw_seed(self.source.get_or_insert_with(MersenneTwister::unseeded))
    }

    /// Draw every seed from now on from one seed, so that a test of a random outcome plays the same each time.
    #[cfg(feature = "testing")]
    pub(crate) fn draw_from(&mut self, seed: i64) {
        self.source = Some(MersenneTwister::new(Seed::Whole(seed.into())));
    }
}
