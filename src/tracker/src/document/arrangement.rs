// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes the scenes, tracks and clips of the current song.

use llamatron_model::file::data::Data;
use llamatron_model::objects::edits;
use llamatron_model::objects::naming::copy_name;
use llamatron_model::objects::scene::Scene;
use llamatron_names::file_format::InstrumentKind;
use llamatron_strings::names;

use crate::document::new_instrument::new_instrument;
use crate::document::Document;

impl Document {
    pub fn fracture(&mut self) -> Result<Vec<String>, String> {
        let song = self.current_song_name().to_string();
        let (changed, copies) = edits::fractured(&self.setlist().to_data(), &song);
        if !copies.is_empty() {
            self.edit_data(|_| changed)?;
        }
        Ok(copies)
    }

    pub fn add_scene(&mut self, index: usize, name: &str) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        self.change_set(|setlist| {
            if let Some(held) = setlist.song_mut(&song) {
                held.add_scene(index, name);
            }
        });
        Ok(())
    }

    pub fn copy_scene(&mut self, index: usize) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let taken: Vec<String> = self
            .song()
            .scenes()
            .iter()
            .filter_map(Scene::name)
            .collect();
        let name = self
            .song()
            .scenes()
            .get(index)
            .and_then(Scene::name)
            .unwrap_or(names::MSG_SCENE_WITHOUT_A_NAME.to_string());
        let new = copy_name(&name, &taken);
        self.change_set(|setlist| {
            if let Some(held) = setlist.song_mut(&song) {
                held.copy_scene(index, &new);
            }
        });
        Ok(())
    }

    pub fn remove_scene(&mut self, index: usize) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        self.change_set(|setlist| {
            if let Some(held) = setlist.song_mut(&song) {
                held.remove_scene(index);
            }
        });
        Ok(())
    }

    pub fn add_track(&mut self, track: &edits::NewTrack<'_>) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let instrument = new_instrument(track.kind);
        self.edit_data(|data| edits::added_track(data, &song, track, Some(&instrument)))
    }

    /// Switch off the instrument of a track just copied, if FluidSynth has no channel for it. Returns whether it did.
    pub fn silence_past_fluidsynth(&mut self, track: &str) -> bool {
        if !self.song().exceeds_fluidsynth(track) {
            return false;
        }
        let song = self.current_song_name().to_string();
        self.change_set(|setlist| {
            let held = setlist.song_mut(&song);
            let instrument = held.and_then(|song| song.own_instrument_mut(track));
            if let Some(instrument) = instrument {
                // Off is one of the kinds an instrument takes.
                let _ = instrument.set_kind(Some(InstrumentKind::OFF.to_string()));
            }
        });
        true
    }

    pub fn put_clip(&mut self, index: usize, track: &str, clip: &Data) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let spot = edits::ClipSpot {
            song: &song,
            index,
            track,
        };
        self.edit_data(|data| edits::put_clip(data, &spot, clip))
    }

    pub fn remove_clip(&mut self, index: usize, track: &str) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        self.change_set(|setlist| {
            if let Some(held) = setlist.song_mut(&song) {
                held.take_clip(index, track);
            }
        });
        Ok(())
    }

    pub(super) fn clip_data(&self, index: usize, track: &str) -> Option<Data> {
        self.song()
            .scenes()
            .get(index)?
            .clip_slot(track)
            .map(|clip| clip.to_data())
    }
}
