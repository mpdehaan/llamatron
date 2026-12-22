// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Another song of the set chosen, which Arrange then shows.

use llamatron_strings::text::labels::PageName;

use crate::addresses::listed_item::ListedItem;
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{Outcome, ProgramRequest};

/// Turn to a song of the set, by its name: the set is unchanged, and the pages of the song before close.
pub static TURN_TO_SONG: Operation =
    Operation::immediate(PageName::SONGS, Change::Request(turn_to_song)).closing_pages();

/// The song the request names turned to; nothing for a request of anything else.
fn turn_to_song(request: &Request) -> Outcome {
    match &request.target {
        Target::Listed { item: ListedItem::Named { name, .. }, .. } => {
            Outcome::requesting(ProgramRequest::TurnToSong(name.clone()))
        }
        _ => Outcome::default(),
    }
}
