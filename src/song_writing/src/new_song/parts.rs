// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts of a new song that have settings of their own, each told apart as a pending object's part is.

use llamatron_model::addresses::pending_rows::PendingPart;

use crate::choices::composition::{TuneNode, TUNE_NODES};
use crate::constants::wizard::SongPartWord;

/// A part of a new song: its own choices, its name, a player of its band by its place, its drummer, or a node of the
/// chain its tunes are written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SongPart {
    Choices,
    Name,
    Player(usize),
    Drummer,
    Tune(TuneNode),
}

impl SongPart {
    /// The part as a pending object's.
    pub(super) fn to_part(self) -> PendingPart {
        let (kind, place) = match self {
            SongPart::Choices => (SongPartWord::CHOICES, 0),
            SongPart::Name => (SongPartWord::NAME, 0),
            SongPart::Player(place) => (SongPartWord::PLAYER, place),
            SongPart::Drummer => (SongPartWord::DRUMMER, 0),
            SongPart::Tune(node) => (SongPartWord::TUNE, node.index()),
        };
        PendingPart { kind, place }
    }

    /// The part a pending object's is; none for a part no song has.
    pub(super) fn from_part(part: PendingPart) -> Option<SongPart> {
        Some(match part.kind {
            SongPartWord::CHOICES => SongPart::Choices,
            SongPartWord::NAME => SongPart::Name,
            SongPartWord::PLAYER => SongPart::Player(part.place),
            SongPartWord::DRUMMER => SongPart::Drummer,
            SongPartWord::TUNE => SongPart::Tune(*TUNE_NODES.get(part.place)?),
            _ => return None,
        })
    }
}
