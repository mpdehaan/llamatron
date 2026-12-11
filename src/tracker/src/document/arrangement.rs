// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes the scenes, tracks and clips of the current song.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::InstrumentKind;
use llamatron_model::objects::clip::ClipSlot;
use llamatron_model::objects::instrument::{Instrument, KIND};
use llamatron_model::objects::naming::copy_name;
use llamatron_model::objects::scene;
use llamatron_model::objects::song::NewTrack;
use llamatron_strings::names;

use crate::document::new_instrument::new_instrument;
use crate::document::Document;

impl Document {
    pub fn fracture(&mut self) -> Result<Vec<String>, String> {
        let song = self.current_song_name().to_string();
        let mut changed = self.setlist().clone();
        let copies = changed.fracture(&song);
        if !copies.is_empty() {
            self.change_set(|setlist| *setlist = changed);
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
        let taken: Vec<String> =
            self.song().scenes().iter().filter_map(|scene| scene.own(&scene::NAME)).collect();
        let name = self
            .song()
            .scenes()
            .get(index)
            .and_then(|scene| scene.own(&scene::NAME))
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

    pub fn add_track(&mut self, track: &NewTrack<'_>) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let instrument = Instrument::from_data(&new_instrument(track.kind))
            .map_err(|problem| problem.refusal.into_message())?;
        let mut changed = self.setlist().clone();
        if let Some(held) = changed.song_mut(&song) {
            held.add_track(track, instrument);
        }
        changed.check_references()?;
        self.change_set(|setlist| *setlist = changed);
        Ok(())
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
                let _ = instrument.set(&KIND, Some(InstrumentKind::OFF));
            }
        });
        true
    }

    /// Puts a clip in a cell in place of the one there, or after the scene's others where there is none; refused, and
    /// nothing changed, where the clip names something the set does not hold.
    pub fn put_clip(&mut self, index: usize, track: &str, clip: ClipSlot) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let mut changed = self.setlist().clone();
        if let Some(held) = changed.song_mut(&song) {
            held.replace_or_add_clip(index, track, clip);
        }
        changed.check_references()?;
        self.change_set(|setlist| *setlist = changed);
        Ok(())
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

    pub(super) fn clip(&self, index: usize, track: &str) -> Option<ClipSlot> {
        self.song().scenes().get(index)?.clip_slot(track).cloned()
    }
}
