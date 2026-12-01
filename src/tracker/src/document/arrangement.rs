// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The document's edits of the current song's scenes, tracks and clips, as Arrange makes them.

use llamatron_model::file::data::Data;
use llamatron_model::objects::edits;
use llamatron_model::objects::naming::{copy_name, unique_name};
use llamatron_model::objects::setlist::Item;
use llamatron_model::schema::tables::file_format::Section;
use llamatron_names::file_format;
use llamatron_strings::names;

use crate::document::named::with_item;
use crate::document::Document;

impl Document {
    /// Give every clip of the current song a pattern of its own, and return the names of the copies made.
    pub fn fracture(&mut self) -> Result<Vec<String>, String> {
        let song = self.get_current_song_name().to_string();
        let (changed, copies) = edits::fractured(&self.get_setlist().to_data(), &song);
        if !copies.is_empty() {
            self.edit_data(|_| changed)?;
        }
        Ok(copies)
    }

    /// Put a new scene of no clips at a place in the current song, under a name.
    pub fn add_scene(&mut self, index: usize, name: &str) -> Result<(), String> {
        let song = self.get_current_song_name().to_string();
        self.edit_data(|data| edits::added_scene(data, &song, index, name))
    }

    /// Put a copy of a scene, with its clips, right after it, named after it.
    pub fn copy_scene(&mut self, index: usize) -> Result<(), String> {
        let song = self.get_current_song_name().to_string();
        let taken: Vec<String> = self
            .song()
            .scenes()
            .iter()
            .filter_map(|scene| {
                scene
                    .get_written(file_format::FileLayout::NAME)
                    .and_then(Data::as_str)
                    .map(str::to_string)
            })
            .collect();
        let name = self
            .song()
            .scenes()
            .get(index)
            .and_then(|scene| scene.get_written(file_format::FileLayout::NAME))
            .and_then(Data::as_str)
            .unwrap_or(names::MSG_SCENE_WITHOUT_A_NAME)
            .to_string();
        let new = copy_name(&name, &taken);
        self.edit_data(|data| edits::copied_scene(data, &song, index, &new))
    }

    /// Take a scene out of the current song, with its clips.
    pub fn remove_scene(&mut self, index: usize) -> Result<(), String> {
        let song = self.get_current_song_name().to_string();
        self.edit_data(|data| edits::removed_scene(data, &song, index))
    }

    /// Add a track of no clips to the current song with an instrument of its own, named after the track or counted up
    /// from its name where that is taken, as one step to undo. Hands back the instrument's name.
    pub fn add_track_with_instrument(
        &mut self,
        track: &edits::NewTrack<'_>,
        instrument: Data,
    ) -> Result<String, String> {
        let song = self.get_current_song_name().to_string();
        let taken = self.names_of(Section::INSTRUMENTS);
        let instrument_name = unique_name(track.name, &taken);
        self.edit_data(|data| {
            let with_track = edits::added_track(data, &song, track, Some(&instrument_name));
            with_item(
                &with_track,
                Section::INSTRUMENTS,
                &instrument_name,
                instrument,
            )
        })?;
        Ok(instrument_name)
    }

    /// Give a track a copy of its instrument, named after the track or counted up, as one step to undo; nothing for a
    /// track with no instrument.
    pub fn give_track_own_instrument(&mut self, track: &str) -> Result<(), String> {
        use llamatron_model::schema::tables::file_format::TrackSetting;
        let Some(instrument) = self
            .song()
            .get_track(track)
            .and_then(|held| held.get_instrument_name())
        else {
            return Ok(());
        };
        let Some(held) = self.get_setlist().get_instrument(&instrument).cloned() else {
            return Ok(());
        };
        let copy = unique_name(track, &self.names_of(Section::INSTRUMENTS));
        let song = self.get_current_song_name().to_string();
        let track = track.to_string();
        self.change_set(|setlist| {
            setlist.add_item(Section::INSTRUMENTS, &copy, Item::Instrument(held));
            if let Some(song) = setlist.get_song_mut(&song) {
                song.set_track_written(&track, TrackSetting::INSTRUMENT, Some(Data::text(&copy)));
            }
        });
        Ok(())
    }

    /// Put a clip, as its data, on a track in a scene of the current song, in place of any there.
    pub fn put_clip(&mut self, index: usize, track: &str, clip: &Data) -> Result<(), String> {
        let song = self.get_current_song_name().to_string();
        let spot = edits::ClipSpot {
            song: &song,
            index,
            track,
        };
        self.edit_data(|data| edits::put_clip(data, &spot, clip))
    }

    /// Take the clip on a track in a scene of the current song out of it.
    pub fn remove_clip(&mut self, index: usize, track: &str) -> Result<(), String> {
        let song = self.get_current_song_name().to_string();
        self.edit_data(|data| edits::removed_clip(data, &song, index, track))
    }

    /// The data of the clip on a track in a scene of the current song.
    pub(super) fn clip_data(&self, index: usize, track: &str) -> Option<Data> {
        self.song()
            .scenes()
            .get(index)?
            .get_clip_slot(track)
            .map(|clip| clip.to_data())
    }
}
