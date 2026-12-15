// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes the scenes and tracks of the current song, as Arrange's edits make them.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::naming::new_name;
use llamatron_model::objects::song::Song;
use llamatron_model::objects::{scene, track};
use llamatron_strings::names;

use crate::document::Document;

impl Document {
    /// Changes the current song.
    fn change_song(&mut self, change: impl FnOnce(&mut Song)) {
        let song = self.current_song_name().to_string();
        self.change_set(|setlist| {
            if let Some(found) = setlist.song_mut(&song) {
                change(found);
            }
        });
    }

    /// A new scene's name, unlike every scene's own.
    fn new_scene_name(&self) -> String {
        let taken: Vec<String> =
            self.song().scenes().iter().filter_map(|scene| scene.own(&scene::NAME)).collect();
        new_name(names::MSG_NEW_SCENE_WORD, &taken)
    }

    /// Inserts a new scene at a place among the scenes, giving back its id.
    pub fn insert_scene(&mut self, index: usize) -> SceneId {
        let name = self.new_scene_name();
        let mut added = SceneId::default();
        self.change_song(|song| added = song.add_scene(index, &name));
        added
    }

    pub fn is_soloed(&self, id: TrackId) -> bool {
        self.song().track(id).is_some_and(|found| found.get(&track::SOLO))
    }

    /// Solos a track, unsoloing every other, as only one track is soloed at a time; or unsolos a soloed one.
    pub fn switch_solo(&mut self, id: TrackId) {
        let soloed = self.is_soloed(id);
        let tracks = self.song().track_ids();
        self.change_song(|song| {
            for each in tracks {
                // The solo switch is set where the track is soloed, and taken out where it is not.
                let solo = Some(!soloed && each == id).filter(|on| *on);
                if let Some(found) = song.track_mut(each) {
                    // The program's own value, soloed or not, so a refusal is not guarded against.
                    let _ = found.set(&track::SOLO, solo);
                }
            }
        });
    }
}
