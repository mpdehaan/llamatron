// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What holds the settings an Arrange page edits: a track by its name, a scene by its place, or a clip by its scene's
//! place and its track. Each reads and writes its settings in the current song the one way, whichever page asks.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::file_format::{ClipSlotSetting, SceneSetting, TrackSetting};

use crate::ui::app::App;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Holder {
    Track(String),
    Scene(usize),
    Clip(usize, String),
}

impl Holder {
    /// A setting as the holder writes it in a song, where it holds one.
    pub fn written<'a>(&self, song: &'a Song, setting: &str) -> Option<&'a Data> {
        match self {
            Holder::Track(name) => song.get_track(name)?.get_written(setting),
            Holder::Scene(index) => song.scenes().get(*index)?.get_written(setting),
            Holder::Clip(index, track) => song
                .scenes()
                .get(*index)?
                .get_clip_slot(track)?
                .get_written(setting),
        }
    }

    /// Write a setting of the holder in the current song, or take it out of the file with None, as one edit of the set.
    pub fn write(&self, app: &mut App, setting: &str, value: Option<Data>) {
        let song_name = app.document.get_current_song_name().to_string();
        app.document.change_set(|setlist| {
            let Some(song) = setlist.get_song_mut(&song_name) else {
                return;
            };
            match self {
                Holder::Track(name) => song.set_track_written(name, setting, value),
                Holder::Scene(index) => song.set_scene_written(*index, setting, value),
                Holder::Clip(index, track) => song.set_clip_written(*index, track, setting, value),
            }
        });
    }

    /// Whether the holder is still in a song, which an undo or a delete can take away.
    pub fn exists(&self, song: &Song) -> bool {
        match self {
            Holder::Track(name) => song.get_track(name).is_some(),
            Holder::Scene(index) => song.scenes().get(*index).is_some(),
            Holder::Clip(index, track) => song
                .scenes()
                .get(*index)
                .is_some_and(|scene| scene.get_clip_slot(track).is_some()),
        }
    }

    /// The setting the holder lists its generators by.
    pub fn chains_setting(&self) -> &'static str {
        match self {
            Holder::Track(_) => TrackSetting::CHAINS,
            Holder::Scene(_) => SceneSetting::CHAINS,
            Holder::Clip(..) => ClipSlotSetting::CHAINS,
        }
    }

    /// The setting the holder lists the draws it resets in, where it resets any: a scene and a clip, never a track.
    pub fn reset_setting(&self) -> Option<&'static str> {
        match self {
            Holder::Track(_) => None,
            Holder::Scene(_) => Some(SceneSetting::RESET_DRAWS),
            Holder::Clip(..) => Some(ClipSlotSetting::RESET_DRAWS),
        }
    }

    /// The setting the holder keeps its built-in generators in, where it has them: a track and a clip, never a scene.
    pub fn built_in_setting(&self) -> Option<&'static str> {
        match self {
            Holder::Track(_) => Some(TrackSetting::BUILT_IN),
            Holder::Scene(_) => None,
            Holder::Clip(..) => Some(ClipSlotSetting::BUILT_IN),
        }
    }
}
