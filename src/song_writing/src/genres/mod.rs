// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The subgenres the song wizard writes, a folder a genre and a file a subgenre, registered here once (WIZ-1.8). No
//! writer names a genre: each reads the presets it is given.

pub(crate) mod blues;
pub(crate) mod keys;
pub(crate) mod pop;
pub(crate) mod rock;
pub(crate) mod soul_funk;
pub(crate) mod strokes;
pub(crate) mod ways;

use crate::subgenre::Subgenre;

/// Every subgenre the wizard writes, in the order its page lists them.
pub static SUBGENRES: [&Subgenre; 26] = [
    &rock::arena_rock::ARENA_ROCK_PRESETS,
    &rock::rock_and_roll::ROCK_AND_ROLL_PRESETS,
    &rock::british_invasion::BRITISH_INVASION_PRESETS,
    &rock::folk_rock::FOLK_ROCK_PRESETS,
    &rock::hard_rock::HARD_ROCK_PRESETS,
    &rock::punk::PUNK_PRESETS,
    &rock::new_wave::NEW_WAVE_PRESETS,
    &rock::rock_ballad::ROCK_BALLAD_PRESETS,
    &blues::shuffle::SHUFFLE_PRESETS,
    &blues::texas_shuffle::TEXAS_SHUFFLE_PRESETS,
    &blues::driving_shuffle::DRIVING_SHUFFLE_PRESETS,
    &blues::slow_blues::SLOW_BLUES_PRESETS,
    &blues::minor_blues::MINOR_BLUES_PRESETS,
    &blues::jump_blues::JUMP_BLUES_PRESETS,
    &pop::sunshine::SUNSHINE_PRESETS,
    &pop::baroque::BAROQUE_PRESETS,
    &pop::soul_pop::SOUL_POP_PRESETS,
    &pop::big_studio::BIG_STUDIO_PRESETS,
    &pop::bubblegum::BUBBLEGUM_PRESETS,
    &pop::folk_pop::FOLK_POP_PRESETS,
    &soul_funk::sixties_soul::SIXTIES_SOUL_PRESETS,
    &soul_funk::southern_soul::SOUTHERN_SOUL_PRESETS,
    &soul_funk::soul_ballad::SOUL_BALLAD_PRESETS,
    &soul_funk::new_orleans::NEW_ORLEANS_PRESETS,
    &soul_funk::funk::FUNK_PRESETS,
    &soul_funk::disco::DISCO_PRESETS,
];

/// The presets of a genre's subgenre, by their names, or None where the wizard does not write it.
pub fn presets_of(genre: &str, subgenre: &str) -> Option<&'static Subgenre> {
    SUBGENRES.iter().copied().find(|presets| presets.genre == genre && presets.name == subgenre)
}
