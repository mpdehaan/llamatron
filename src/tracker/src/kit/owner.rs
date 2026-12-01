// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An owner of settings in the current song: a track by its name, a scene by its place, or a clip by its scene's place
//! and its track. Each reads and writes its settings the one way, whichever page asks, and knows the schema's
//! description of each.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::Song;
use llamatron_model::schema::tables::file_format::{ClipSlotSetting, SceneSetting, TrackSetting};
use llamatron_model::schema::tables::settings::{Described, CLIP_SLOT, SCENE, TRACK};

use crate::ui::app::App;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Owner {
    Track(String),
    Scene(usize),
    Clip(usize, String),
}

impl Owner {
    /// The schema's description of one of the owner's settings: its kind, its range, its choices and its default.
    pub fn described(&self, setting: &str) -> Option<&'static Described> {
        let table = match self {
            Owner::Track(_) => TRACK,
            Owner::Scene(_) => SCENE,
            Owner::Clip(..) => CLIP_SLOT,
        };
        let found = table.iter().find(|each| each.name == setting)?;
        Some(&found.described)
    }

    /// A setting as the holder writes it in a song, where it holds one.
    pub fn written<'a>(&self, song: &'a Song, setting: &str) -> Option<&'a Data> {
        match self {
            Owner::Track(name) => song.get_track(name)?.get_written(setting),
            Owner::Scene(index) => song.scenes().get(*index)?.get_written(setting),
            Owner::Clip(index, track) => song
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
                Owner::Track(name) => song.set_track_written(name, setting, value),
                Owner::Scene(index) => song.set_scene_written(*index, setting, value),
                Owner::Clip(index, track) => song.set_clip_written(*index, track, setting, value),
            }
        });
    }

    /// Whether the holder is still in a song, which an undo or a delete can take away.
    pub fn exists(&self, song: &Song) -> bool {
        match self {
            Owner::Track(name) => song.get_track(name).is_some(),
            Owner::Scene(index) => song.scenes().get(*index).is_some(),
            Owner::Clip(index, track) => song
                .scenes()
                .get(*index)
                .is_some_and(|scene| scene.get_clip_slot(track).is_some()),
        }
    }

    /// The setting the holder lists its generators by.
    pub fn chains_setting(&self) -> &'static str {
        match self {
            Owner::Track(_) => TrackSetting::CHAINS,
            Owner::Scene(_) => SceneSetting::CHAINS,
            Owner::Clip(..) => ClipSlotSetting::CHAINS,
        }
    }

    /// The setting the holder lists the draws it resets in, where it resets any: a scene and a clip, never a track.
    pub fn reset_setting(&self) -> Option<&'static str> {
        match self {
            Owner::Track(_) => None,
            Owner::Scene(_) => Some(SceneSetting::RESET_DRAWS),
            Owner::Clip(..) => Some(ClipSlotSetting::RESET_DRAWS),
        }
    }

    /// The setting the holder keeps its built-in generators in, where it has them: a track and a clip, never a scene.
    pub fn built_in_setting(&self) -> Option<&'static str> {
        match self {
            Owner::Track(_) => Some(TrackSetting::BUILT_IN),
            Owner::Scene(_) => None,
            Owner::Clip(..) => Some(ClipSlotSetting::BUILT_IN),
        }
    }
}
