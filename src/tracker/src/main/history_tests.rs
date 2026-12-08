// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests undo when the step before holds a set that cannot be read.

use llamatron_model::file::data::Data;
use llamatron_model::file::layout::OBJECT_SCENE_TRACKS;
use llamatron_names::file_format::{ClipSlotSetting, Section};
use llamatron_names::{fill, scenario};
use llamatron_strings::{errors, named};

use crate::keybindings::Page as PageKeys;
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::Screen;

const SCENE: usize = 0;
const PRESSES: usize = 2;

/// A pattern to morph to without a direction cannot be read, and no object holds it; the set's data with one written
/// stands for a damaged step of the history.
fn record_half_a_morph(tracker: &mut Tracker) {
    let document = &mut tracker.app.document;
    let mut set = document.setlist().to_data();
    let song_name = document.current_song_name().to_string();
    let mut songs = set.get(Section::SONGS).cloned().unwrap_or(Data::Null);
    let mut song = songs.get(&song_name).cloned().unwrap_or(Data::Null);
    let mut scenes = song
        .get(Section::SCENES)
        .and_then(Data::as_list)
        .map(<[Data]>::to_vec)
        .unwrap_or_default();
    let mut scene = scenes[SCENE].clone();
    let mut tracks = scene
        .get(OBJECT_SCENE_TRACKS)
        .cloned()
        .unwrap_or(Data::Null);
    let mut clip = tracks.get(scenario::LEAD).cloned().unwrap_or(Data::Null);
    clip.set(ClipSlotSetting::MORPH_TO, Data::text(scenario::OTHER));
    tracks.set(scenario::LEAD, clip);
    scene.set(OBJECT_SCENE_TRACKS, tracks);
    scenes[SCENE] = scene;
    song.set(Section::SCENES, Data::List(scenes));
    songs.set(&song_name, song);
    set.set(Section::SONGS, songs);
    document.record_step_of(set);
}

fn refusal_start() -> String {
    named(errors::ERR_CANNOT_UNDO, &[(fill::WHAT, "".into())])
}

#[test]
fn undo_refuses_a_step_whose_set_cannot_be_read_and_keeps_the_set() {
    let mut tracker = Scenario::REPEATING_CLIP.open();
    record_half_a_morph(&mut tracker);
    let no_repeat = None;
    let document = &mut tracker.app.document;
    document.set_clip_repeat(SCENE, scenario::LEAD, no_repeat);
    document.record_edit();
    let before = tracker.app.document.setlist().to_data();
    let undo = first_key(&PageKeys::UNDO);
    for _ in 0..PRESSES {
        tracker.press(undo);
        let status = Screen::of(&tracker).status();
        assert!(status.starts_with(&refusal_start()), "{status}");
        assert!(tracker.app.document.setlist().to_data() == before);
    }
}
