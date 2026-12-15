// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object saves only what differs from what it plays with nothing written: a setting at its fixed default is left
//! out, a setting whose value comes from above when it is left out stays written at any value, and an empty list is left
//! out.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{
    ClipSlotWords, FileLayout, SetSectionWords, TrackWords,
};
use llamatron_model::objects::clip::{self, ClipSlot};
use llamatron_model::objects::setlist::Setlist;

const PATTERN: &str = test_names::HOOK;
const PLAYED_ONCE: i64 = 1;
const PLAYED_TWICE: i64 = 2;
const FULL_VELOCITY: i64 = 100;
const SONG: &str = test_names::DAWN;
const TEMPO: i64 = 90;
const FIRST: usize = 0;

#[test]
fn a_clips_repeat_at_its_default_is_left_out_and_any_other_is_written() {
    let mut clip = ClipSlot::playing(PATTERN).expect("a clip plays a pattern");
    clip.set_repeat(Some(PLAYED_ONCE)).expect("played once");
    assert!(clip.to_data().get(ClipSlotWords::REPEAT).is_none());
    assert_eq!(clip.get(&clip::REPEAT), PLAYED_ONCE);
    clip.set_repeat(Some(PLAYED_TWICE)).expect("played twice");
    assert!(clip.to_data().get(ClipSlotWords::REPEAT).is_some());
}

#[test]
fn a_clips_velocity_from_above_stays_written_at_any_value() {
    let mut clip = ClipSlot::playing(PATTERN).expect("a clip plays a pattern");
    clip.set(&clip::VELOCITY, Some(FULL_VELOCITY)).expect("full velocity");
    assert!(clip.to_data().get(TrackWords::VELOCITY).is_some());
}

#[test]
fn an_empty_song_writes_no_empty_lists_and_still_takes_its_first_scene() {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_song(SONG, TEMPO).expect("the song");
    let saved = set.to_data();
    let song = saved
        .get(SetSectionWords::SONGS)
        .and_then(|songs| songs.get(SONG))
        .expect("the saved song");
    assert!(song.get(SetSectionWords::TRACKS).is_none());
    assert!(song.get(SetSectionWords::SCENES).is_none());
    let mut read = Setlist::from_data(&saved).expect("the set reads back");
    let held = read.song_mut(SONG).expect("the song read back");
    held.add_scene(FIRST, test_names::ONE);
    assert_eq!(held.scenes().len(), 1);
}

#[test]
fn a_song_whose_scene_has_no_clips_writes_no_clip_list() {
    let mut set = Setlist::empty().expect("an empty set");
    set.add_song(SONG, TEMPO).expect("the song");
    let song = set.song_mut(SONG).expect("the song");
    song.add_scene(FIRST, test_names::ONE);
    let saved = set.to_data();
    let song = saved
        .get(SetSectionWords::SONGS)
        .and_then(|songs| songs.get(SONG))
        .expect("the saved song");
    assert!(song.get(SetSectionWords::SCENES).is_some());
    assert!(song.get(FileLayout::CLIPS).is_none());
}

/// The made-up names this file's tests give what they make.
mod test_names {
    pub(crate) const DAWN: &str = "dawn";
    pub(crate) const HOOK: &str = "hook";
    pub(crate) const ONE: &str = "one";
}
