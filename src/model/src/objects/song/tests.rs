// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The song's own behavior beyond one setting: its genre and subgenre are stored together, a subgenre kept only where
//! it belongs to the genre, and a rename or a track taken out is followed through every name the song's settings hold.

use super::*;
use crate::objects::setlist::Setlist;
use crate::schema::tables::constants::genres;

/// The tempo of the made-up song.
const BEATS: i64 = 120;

/// The made-up song's track, and the name it is renamed to.
mod test_names {
    pub(super) const LEAD: &str = "lead";
    pub(super) const PIANO: &str = "piano";
}
use test_names::{LEAD, PIANO};

#[test]
fn a_subgenre_that_does_not_fit_its_genre_is_dropped() {
    let mut song = Song::at_tempo(BEATS);
    song.set_genre(Some(genres::ROCK));
    song.set_subgenre(Some(genres::PUNK));
    assert_eq!(song.own(&SUBGENRE).as_deref(), Some(genres::PUNK));
    song.set_genre(Some(genres::POP));
    assert_eq!(song.own(&GENRE).as_deref(), Some(genres::POP));
    assert_eq!(song.own(&SUBGENRE), None);
    song.set_subgenre(Some(genres::PUNK));
    assert_eq!(song.own(&SUBGENRE), None);
}

#[test]
fn a_genre_written_as_a_mashup_is_read_as_the_mashup_genre_and_its_subgenre() {
    let written = format!("{}{MASHUP_SUFFIX}", genres::ROCK.to_lowercase());
    let data = Data::map_of(vec![(GENRE.name(), Data::text(&written))]);
    let set = Setlist::empty().expect("an empty set");
    let song = Song::from_data(&data, &set).expect("a song of a genre reads");
    assert_eq!(song.own(&GENRE).as_deref(), Some(MASHUP));
    assert_eq!(song.own(&SUBGENRE).as_deref(), Some(genres::ROCK));
}

#[test]
fn a_renamed_track_is_followed_by_the_preview_instrument_and_a_track_taken_out_forgotten() {
    let mut song = Song::at_tempo(BEATS);
    let lead = NewTrack { name: LEAD, place: None, kind: TrackKind::Normal };
    song.add_track(&lead, Instrument::off());
    assert!(song.set(&PREVIEW_INSTRUMENT, Some(LEAD.to_string())).is_ok());
    song.rename_track(LEAD, PIANO);
    assert_eq!(song.own(&PREVIEW_INSTRUMENT).as_deref(), Some(PIANO));
    song.remove_track(PIANO);
    assert_eq!(song.own(&PREVIEW_INSTRUMENT), None);
}
