// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Changes the scenes, tracks and clips of the current song.

use llamatron_model::file::data::Data;
use llamatron_model::objects::edits;
use llamatron_model::objects::naming::{copy_name, unique_name};
use llamatron_model::objects::setlist::Item;
use llamatron_names::file_format;
use llamatron_names::file_format::{InstrumentKind, InstrumentRole, InstrumentSetting, Section};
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
        self.edit_data(|data| edits::added_scene(data, &song, index, name))
    }

    pub fn copy_scene(&mut self, index: usize) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let taken: Vec<String> = self
            .song()
            .scenes()
            .iter()
            .filter_map(|scene| {
                scene
                    .stored_value(file_format::FileLayout::NAME)
                    .and_then(Data::as_str)
                    .map(str::to_string)
            })
            .collect();
        let name = self
            .song()
            .scenes()
            .get(index)
            .and_then(|scene| scene.stored_value(file_format::FileLayout::NAME))
            .and_then(Data::as_str)
            .unwrap_or(names::MSG_SCENE_WITHOUT_A_NAME)
            .to_string();
        let new = copy_name(&name, &taken);
        self.edit_data(|data| edits::copied_scene(data, &song, index, &new))
    }

    pub fn remove_scene(&mut self, index: usize) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        self.edit_data(|data| edits::removed_scene(data, &song, index))
    }

    pub fn add_track(&mut self, track: &edits::NewTrack<'_>) -> Result<(), String> {
        let song = self.current_song_name().to_string();
        let instrument = new_instrument(if track.drum {
            InstrumentRole::PERCUSSION
        } else {
            InstrumentRole::NORMAL
        });
        self.edit_data(|data| edits::added_track(data, &song, track, Some(&instrument)))
    }

    /// Switch off the instrument of a track just copied, if FluidSynth has no channel for it. Returns whether it did.
    pub fn silence_past_fluidsynth(&mut self, track: &str) -> bool {
        if !self.song().exceeds_fluidsynth(track, self.setlist()) {
            return false;
        }
        let song = self.current_song_name().to_string();
        let off = Data::text(InstrumentKind::OFF);
        self.change_set(|setlist| {
            let held = setlist.song_mut(&song);
            let instrument = held.and_then(|song| song.own_instrument_mut(track));
            if let Some(instrument) = instrument {
                instrument.set_written(InstrumentSetting::KIND, Some(off));
            }
        });
        true
    }

    pub fn give_track_own_instrument(&mut self, track: &str) -> Result<(), String> {
        use llamatron_names::file_format::TrackSetting;
        let Some(instrument) = self
            .song()
            .track(track)
            .and_then(|held| held.instrument_name())
        else {
            return Ok(());
        };
        let Some(held) = self.setlist().instrument(&instrument).cloned() else {
            return Ok(());
        };
        let copy = unique_name(track, &self.names_of(Section::INSTRUMENTS));
        let song = self.current_song_name().to_string();
        let track = track.to_string();
        self.change_set(|setlist| {
            setlist.add_item(Section::INSTRUMENTS, &copy, Item::Instrument(held));
            if let Some(song) = setlist.song_mut(&song) {
                song.set_track_written(&track, TrackSetting::INSTRUMENT, Some(Data::text(&copy)));
            }
        });
        Ok(())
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
        self.edit_data(|data| edits::removed_clip(data, &song, index, track))
    }

    pub(super) fn clip_data(&self, index: usize, track: &str) -> Option<Data> {
        self.song()
            .scenes()
            .get(index)?
            .clip_slot(track)
            .map(|clip| clip.to_data())
    }
}
