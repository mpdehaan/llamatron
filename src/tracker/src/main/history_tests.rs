// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo where the step before holds a set that cannot be read: the status line refuses, and the set stays.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::ClipSlotSetting;
use llamatron_names::{fill, scenario};
use llamatron_strings::{errors, named};

use crate::keybindings::Page as PageKeys;
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::Screen;

/// The scenario's scene, by its place in the song.
const SCENE: usize = 0;
/// How many times Undo is pressed: the step stays, so the second press is refused as the first is.
const PRESSES: usize = 2;

/// Give the scenario's clip a pattern to morph to and no direction, which no page writes and no file may hold, as
/// one step of the history.
fn write_half_a_morph(tracker: &mut Tracker) {
    let document = &mut tracker.app.document;
    let song = document.get_current_song_name().to_string();
    document.change_set(|setlist| {
        let song = setlist.get_song_mut(&song).expect("the scenario's song");
        let other = Some(Data::text(scenario::OTHER));
        song.set_clip_written(SCENE, scenario::LEAD, ClipSlotSetting::MORPH_TO, other);
    });
    document.record_edit();
}

/// What the status line says before the words for what a step changed.
fn refusal_start() -> String {
    named(errors::ERR_CANNOT_UNDO, &[(fill::WHAT, "".into())])
}

#[test]
fn undo_refuses_a_step_whose_set_cannot_be_read_and_keeps_the_set() {
    let mut tracker = Scenario::REPEATING_CLIP.open();
    write_half_a_morph(&mut tracker);
    let once = None;
    let document = &mut tracker.app.document;
    document.set_clip_repeat(SCENE, scenario::LEAD, once);
    document.record_edit();
    let before = tracker.app.document.get_setlist().to_data();
    let undo = first_key(&PageKeys::UNDO);
    for _ in 0..PRESSES {
        tracker.press(undo);
        let status = Screen::of(&tracker).status();
        assert!(status.starts_with(&refusal_start()), "{status}");
        assert!(tracker.app.document.get_setlist().to_data() == before);
    }
}
