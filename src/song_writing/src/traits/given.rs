// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rhythms a band is given, each with who plays it, its row and its level.

use crate::band::{Intensity, MemberStyle};
use crate::drums::DrumStyle;
use crate::traits::rhythm::Rhythm;
use crate::traits::row_levels::{HasTraitRows, RowLevel};
use crate::traits::TraitRow;

/// Who plays a rhythm: a player of the band, by its place in it, or the drummer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RhythmPlayer {
    Member(usize),
    Drummer,
}

/// A rhythm a band is given: who plays it, the row it is a way of, and the level it is for; None for one that holds at
/// every level.
#[derive(Clone, Copy, Debug)]
pub struct GivenRhythm {
    pub playing: RhythmPlayer,
    pub row: TraitRow,
    pub level: Option<Intensity>,
    pub rhythm: &'static Rhythm,
}

/// Every rhythm a band is given: each player's and the drummer's, each row at each of its levels.
pub fn given_rhythms<'b>(
    players: impl IntoIterator<Item = &'b MemberStyle>,
    drums: &DrumStyle,
) -> Vec<GivenRhythm> {
    let mut given = Vec::new();
    for (place, member) in players.into_iter().enumerate() {
        given.extend(rhythms_given(RhythmPlayer::Member(place), member));
    }
    given.extend(rhythms_given(RhythmPlayer::Drummer, drums));
    given
}

/// The rhythms one player of a band is given.
fn rhythms_given(playing: RhythmPlayer, player: &impl HasTraitRows) -> Vec<GivenRhythm> {
    let given = |level: &'static RowLevel| {
        let row = level.row_of(player)?;
        let rhythm = player.rhythms_of(row)?[level.index()];
        Some(GivenRhythm { playing, row, level: level.level, rhythm })
    };
    player.row_levels().iter().filter_map(given).collect()
}
