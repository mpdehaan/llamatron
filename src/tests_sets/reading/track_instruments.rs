// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The instruments tracks hold: a track plays its own or another track's, and renaming, copying and deleting tracks keep
//! every track playing the sound it played.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::instrument::GM_SOUND;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song::{self, Song};
use llamatron_playback::constants::spec;
use llamatron_tests_sets::test_names::LEAD;
use llamatron_tests_sets::{set_text, track_id};

/// The sound the lead holds, which the echo and the answer play through.
const LEADS_SOUND: i128 = 12;
const ECHO: &str = "echo track";
const ANSWER: &str = "answer track";
const RENAMED: &str = "new lead";

fn three_tracks_on_one_instrument() -> Setlist {
    let text = set_text("reading/track_instruments.yml");
    Setlist::read_text(&text).expect("the scenario's set is valid")
}

/// The scenario's song.
fn song_of(setlist: &Setlist) -> &Song {
    setlist.song(spec::SONG).expect("the scenario's song")
}

/// A track of the scenario's song taken out.
fn remove_track(setlist: &mut Setlist, track: &str) {
    let track = track_id(song_of(setlist), track);
    if let Some(song) = setlist.song_mut(spec::SONG) {
        song.remove_track(track);
    }
}

/// A copy of a track of the scenario's song added under a new name.
fn copy_track(setlist: &mut Setlist, track: &str, new: &str) {
    let track = track_id(song_of(setlist), track);
    if let Some(song) = setlist.song_mut(spec::SONG) {
        song.copy_track(track, new);
    }
}

/// A track of the scenario's song renamed.
fn rename_track(setlist: &mut Setlist, track: &str, new: &str) {
    let track = track_id(song_of(setlist), track);
    setlist.rename_track(spec::SONG, track, new).expect("the track renamed");
}

/// The scenario with a change made through the set's own methods.
fn changed(change: impl FnOnce(&mut Setlist)) -> Setlist {
    let mut setlist = three_tracks_on_one_instrument();
    change(&mut setlist);
    setlist
}

fn sound_of(setlist: &Setlist, track: &str) -> Option<i128> {
    let song = song_of(setlist);
    song.track_instrument(track_id(song, track))?.own(&GM_SOUND).map(i128::from)
}

/// The track whose instrument a track plays through, by its name, or None where it holds a sound of its own.
fn used_by(setlist: &Setlist, track: &str) -> Option<String> {
    let song = song_of(setlist);
    let used = song.track(track_id(song, track))?.own_instrument().other_track()?;
    Some(song.track_name(used))
}

/// The track the song's Preview instrument field chooses, by its name.
fn previewed(setlist: &Setlist) -> Option<String> {
    let song = song_of(setlist);
    song.own(&song::PREVIEW_INSTRUMENT).map(|track| song.track_name(track))
}

#[test]
fn the_preview_instrument_follows_its_track() {
    let renamed = changed(|setlist| rename_track(setlist, LEAD, RENAMED));
    assert_eq!(previewed(&renamed).as_deref(), Some(RENAMED));
    let deleted = changed(|setlist| remove_track(setlist, LEAD));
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
    let setlist = changed(|setlist| rename_track(setlist, LEAD, RENAMED));
    for track in [RENAMED, ECHO, ANSWER] {
        assert_eq!(sound_of(&setlist, track), Some(LEADS_SOUND), "{track}");
    }
}

#[test]
fn the_first_user_takes_over_a_deleted_tracks_instrument() {
    let setlist = changed(|setlist| remove_track(setlist, LEAD));
    assert_eq!(used_by(&setlist, ECHO), None);
    assert_eq!(used_by(&setlist, ANSWER), Some(ECHO.to_string()));
    for track in [ECHO, ANSWER] {
        assert_eq!(sound_of(&setlist, track), Some(LEADS_SOUND), "{track}");
    }
}

#[test]
fn a_copied_track_holds_an_instrument_of_its_own() {
    let setlist = changed(|setlist| copy_track(setlist, LEAD, RENAMED));
    assert_eq!(used_by(&setlist, RENAMED), None);
    assert_eq!(sound_of(&setlist, RENAMED), Some(LEADS_SOUND));
}
