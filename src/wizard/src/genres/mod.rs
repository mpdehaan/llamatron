// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The subgenres the song wizard writes, a folder a genre and a file a subgenre, registered here once (WIZ-1.8). No
//! writer names a genre: each reads the presets it is given.

pub mod rock;
pub mod ways;

use crate::subgenre::Subgenre;

/// Every subgenre the wizard writes, in the order its page lists them.
pub static SUBGENRES: [&Subgenre; 1] = [&rock::arena_rock::ARENA_ROCK_PRESETS];

/// The presets of a genre's subgenre, by their names, or None where the wizard does not write it.
pub fn presets_of(genre: &str, subgenre: &str) -> Option<&'static Subgenre> {
    SUBGENRES
        .iter()
        .copied()
        .find(|presets| presets.genre == genre && presets.name == subgenre)
}
