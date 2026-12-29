// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a new song that have settings of their own, each told apart as a pending object's part is.

use llamatron_model::addresses::pending_rows::PendingPart;

use crate::band::RhythmPlayer;
use crate::choices::composition::{TuneNode, TUNE_NODES};
use crate::constants::wizard::SongPartWord;
use crate::traits::row_levels::PLAYER_ROWS;

/// The most players of a band with its drummer, by which a section and a player's place in it make one place.
const MOST_PLAYERS: usize = 32;

/// A part of a new song: its own choices, its name, a section by its place, a player's switch in a section, the drummer's
/// after the band's, a player of its band by its place, its drummer, a row of a player's or the drummer's traits by its
/// place in the table of their rows, or a node of the chain its tunes are written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SongPart {
    Choices,
    Name,
    Section(usize),
    SectionPlayer { section: usize, player: usize },
    Player(usize),
    Drummer,
    Traits(RhythmPlayer, usize),
    Tune(TuneNode),
}

impl SongPart {
    /// The part as a pending object's.
    pub(super) fn to_part(self) -> PendingPart {
        let (kind, place) = match self {
            SongPart::Choices => (SongPartWord::CHOICES, 0),
            SongPart::Name => (SongPartWord::NAME, 0),
            SongPart::Section(place) => (SongPartWord::SECTION, place),
            SongPart::SectionPlayer { section, player } => {
                (SongPartWord::SECTION_PLAYER, section * MOST_PLAYERS + player)
            }
            SongPart::Player(place) => (SongPartWord::PLAYER, place),
            SongPart::Drummer => (SongPartWord::DRUMMER, 0),
            SongPart::Traits(RhythmPlayer::Member(player), row) => {
                (SongPartWord::PLAYER_TRAITS, player * PLAYER_ROWS.len() + row)
            }
            SongPart::Traits(RhythmPlayer::Drummer, row) => (SongPartWord::DRUMMER_TRAITS, row),
            SongPart::Tune(node) => (SongPartWord::TUNE, node.index()),
        };
        PendingPart { kind, place }
    }

    /// The part a pending object's is; none for a part no song has.
    pub(super) fn from_part(part: PendingPart) -> Option<SongPart> {
        Some(match part.kind {
            SongPartWord::CHOICES => SongPart::Choices,
            SongPartWord::NAME => SongPart::Name,
            SongPartWord::SECTION => SongPart::Section(part.place),
            SongPartWord::SECTION_PLAYER => SongPart::SectionPlayer {
                section: part.place / MOST_PLAYERS,
                player: part.place % MOST_PLAYERS,
            },
            SongPartWord::PLAYER => SongPart::Player(part.place),
            SongPartWord::DRUMMER => SongPart::Drummer,
            SongPartWord::PLAYER_TRAITS => {
                let player = RhythmPlayer::Member(part.place / PLAYER_ROWS.len());
                SongPart::Traits(player, part.place % PLAYER_ROWS.len())
            }
            SongPartWord::DRUMMER_TRAITS => SongPart::Traits(RhythmPlayer::Drummer, part.place),
            SongPartWord::TUNE => SongPart::Tune(*TUNE_NODES.get(part.place)?),
            _ => return None,
        })
    }
}
