// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A subgenre whose guitarists strum wider than the Accompaniment takes, so that no song can be made of it.

use crate::subgenre::Subgenre;
use crate::traits::guitar;
use crate::traits::rhythm::{Rhythm, RhythmContent, Strum};

/// Milliseconds across its strings, more than the Accompaniment's Spread takes.
pub const REFUSED_SPREAD: i64 = 1_000;

/// A strum the Accompaniment refuses.
static REFUSED_STRUM: Rhythm = Rhythm {
    key: "strums too wide",
    of: &guitar::TIGHT,
    name: None,
    played: RhythmContent::Strum(Strum { spread: REFUSED_SPREAD, loose_timing: 0 }),
};

/// A subgenre with the refused strum for each of its guitarists.
pub fn with_refused_strums(style: &Subgenre) -> &'static Subgenre {
    let mut players = style.players.to_vec();
    for guitar in players.iter_mut().filter_map(|player| player.guitar.as_mut()) {
        guitar.strum = &REFUSED_STRUM;
    }
    Box::leak(Box::new(Subgenre { players: Vec::leak(players), ..style.clone() }))
}
