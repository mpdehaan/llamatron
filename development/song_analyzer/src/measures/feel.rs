// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's feel, from where its notes start against the beat: straight, swung (offbeats late), triplets, or
//! twelve-eight (triplets in a bar of twelve).

use crate::grid::{is_offbeat_eighth, is_swung_place, is_triplet_place, onset_place};
use crate::heard::HeardSong;
use crate::measures::part::share;
use crate::names::{STRAIGHT, SWUNG, SWUNG_FEEL, TRIPLETS, TRIPLET_FEEL, TWELVE_EIGHT};

/// The beats of a bar of twelve-eight.
const TWELVE: i64 = 12;

/// How a song's beats are divided.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Feel {
    Straight,
    Swung,
    Triplets,
    TwelveEight,
}

impl Feel {
    pub(crate) fn of(song: &HeardSong) -> Feel {
        if song.time_signature_beats == TWELVE {
            return Feel::TwelveEight;
        }
        let places = onset_places(song);
        let triplets = count_where(&places, is_triplet_place);
        if share(triplets, places.len()) >= TRIPLET_FEEL {
            Feel::Triplets
        } else if share(
            count_where(&places, is_swung_place),
            count_where(&places, is_offbeat_eighth),
        ) >= SWUNG_FEEL
        {
            Feel::Swung
        } else {
            Feel::Straight
        }
    }
}

/// Where in its beat each note of the song starts.
fn onset_places(song: &HeardSong) -> Vec<usize> {
    song.parts
        .iter()
        .flat_map(|part| part.notes.iter())
        .map(|note| onset_place(note.start, song.beat))
        .collect()
}

/// How many of the places are of a kind.
fn count_where(places: &[usize], is_kind: fn(usize) -> bool) -> usize {
    places.iter().filter(|place| is_kind(**place)).count()
}

impl Feel {
    pub(crate) fn text(self) -> &'static str {
        match self {
            Feel::Straight => STRAIGHT,
            Feel::Swung => SWUNG,
            Feel::Triplets => TRIPLETS,
            Feel::TwelveEight => TWELVE_EIGHT,
        }
    }
}
