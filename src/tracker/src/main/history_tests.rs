// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests undo when the step before holds a set that cannot be read.

use llamatron_model::file::data::Data;
use llamatron_names::file_format::ClipSlotSetting;
use llamatron_names::{fill, scenario};
use llamatron_strings::{errors, named};

use crate::keybindings::Page as PageKeys;
use crate::keys::shown::first_key;
use crate::main::tracker::Tracker;
use crate::testing::scenarios::Scenario;
use crate::testing::screen_reader::Screen;

const SCENE: usize = 0;
const PRESSES: usize = 2;

/// A pattern to morph to without a direction cannot be read, and no page can write it.
fn write_half_a_morph(tracker: &mut Tracker) {
    let document = &mut tracker.app.document;
    let song = document.current_song_name().to_string();
    document.change_set(|setlist| {
        let song = setlist.song_mut(&song).expect("the scenario's song");
        let other = Some(Data::text(scenario::OTHER));
        if let Some(clip) = song
            .scene_mut(SCENE)
            .and_then(|scene| scene.clip_slot_mut(scenario::LEAD))
        {
            clip.set_written(ClipSlotSetting::MORPH_TO, other);
        }
    });
    document.record_edit();
}

fn refusal_start() -> String {
    named(errors::ERR_CANNOT_UNDO, &[(fill::WHAT, "".into())])
}

#[test]
fn undo_refuses_a_step_whose_set_cannot_be_read_and_keeps_the_set() {
    let mut tracker = Scenario::REPEATING_CLIP.open();
    write_half_a_morph(&mut tracker);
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
