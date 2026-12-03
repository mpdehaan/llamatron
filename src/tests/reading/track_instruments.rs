// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The instruments tracks hold: a track plays its own or another track's, and renaming, copying and deleting tracks keep
//! every track playing the sound it played.

use llamatron_model::file::data::Data;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::edits;
use llamatron_model::objects::setlist::Setlist;
use llamatron_names::file_format::{InstrumentSetting, SongSetting};
use llamatron_names::scenario::LEAD;
use llamatron_names::spec;
use llamatron_tests::set_text;

/// The sound the lead holds, which the echo and the answer play through.
const LEADS_SOUND: i128 = 12;
const ECHO: &str = "echo track";
const ANSWER: &str = "answer track";
const RENAMED: &str = "new lead";

fn three_tracks_on_one_instrument() -> Setlist {
    let text = set_text("reading/track_instruments.yml");
    Setlist::read_text(&text).expect("the scenario's set is valid")
}

fn edited(data: &Data) -> Setlist {
    Setlist::from_data(data).expect("an edited set is valid")
}

fn sound_of(setlist: &Setlist, track: &str) -> Option<i128> {
    setlist
        .song(spec::SONG)?
        .track_instrument(track, setlist)?
        .stored_value(InstrumentSetting::GM_SOUND)?
        .as_whole()
}

/// The track whose instrument a track plays through, or None where it holds a sound of its own.
fn used_by(setlist: &Setlist, track: &str) -> Option<String> {
    let held = setlist.song(spec::SONG)?.track(track)?;
    held.own_instrument()?.other_track().map(str::to_string)
}

/// The track the song's Preview instrument field chooses.
fn previewed(setlist: &Setlist) -> Option<String> {
    let song = setlist.song(spec::SONG)?;
    song.stored_value(SongSetting::PREVIEW_INSTRUMENT)?
        .as_text()
}

#[test]
fn the_preview_instrument_follows_its_track() {
    let data = three_tracks_on_one_instrument().to_data();
    let renamed = edited(&edits::renamed_track(&data, spec::SONG, LEAD, RENAMED));
    assert_eq!(previewed(&renamed).as_deref(), Some(RENAMED));
    let deleted = edited(&edits::removed_track(&data, spec::SONG, LEAD));
    assert_eq!(previewed(&deleted), None);
}

#[test]
fn a_track_plays_its_own_instrument_or_another_tracks() {
    let setlist = three_tracks_on_one_instrument();
    for track in [LEAD, ECHO, ANSWER] {
        assert_eq!(sound_of(&setlist, track), Some(LEADS_SOUND), "{track}");
    }
}

#[test]
fn a_saved_set_keeps_the_instruments_its_tracks_hold() {
    let setlist = three_tracks_on_one_instrument();
    let written = dump_file_layout(&as_file_layout(&setlist.to_data()));
    let read = Setlist::read_text(&written).expect("a saved set reads");
    assert_eq!(read, setlist);
}

#[test]
fn a_renamed_track_is_followed_by_the_tracks_that_use_its_instrument() {
    let data = three_tracks_on_one_instrument().to_data();
    let setlist = edited(&edits::renamed_track(&data, spec::SONG, LEAD, RENAMED));
    for track in [RENAMED, ECHO, ANSWER] {
        assert_eq!(sound_of(&setlist, track), Some(LEADS_SOUND), "{track}");
    }
}

#[test]
fn the_first_user_takes_over_a_deleted_tracks_instrument() {
    let data = three_tracks_on_one_instrument().to_data();
    let setlist = edited(&edits::removed_track(&data, spec::SONG, LEAD));
    assert_eq!(used_by(&setlist, ECHO), None);
    assert_eq!(used_by(&setlist, ANSWER), Some(ECHO.to_string()));
    for track in [ECHO, ANSWER] {
        assert_eq!(sound_of(&setlist, track), Some(LEADS_SOUND), "{track}");
    }
}

#[test]
fn a_copied_track_holds_an_instrument_of_its_own() {
    let data = three_tracks_on_one_instrument().to_data();
    let setlist = edited(&edits::copied_track(&data, spec::SONG, LEAD, RENAMED));
    assert_eq!(used_by(&setlist, RENAMED), None);
    assert_eq!(sound_of(&setlist, RENAMED), Some(LEADS_SOUND));
}
