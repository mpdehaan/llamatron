// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Mutes and solos Arrange's tracks. Only one track is soloed at a time.

use llamatron_model::file::data::Data;
use llamatron_names::file_format::TrackSetting;

use super::ArrangePage;
use crate::page_core::app::App;

impl ArrangePage {
    pub(super) fn is_drum_track(app: &App, track: &str) -> bool {
        app.document
            .song()
            .track(track)
            .is_some_and(|held| held.is_drum())
    }

    pub(super) fn track_flag(app: &App, track: &str, setting: &str) -> bool {
        app.document
            .song()
            .track(track)
            .is_some_and(|held| held.stored_value(setting).is_some_and(Data::is_true))
    }

    pub(super) fn is_silenced(app: &App, track: &str) -> bool {
        let soloing = Self::tracks(app)
            .iter()
            .any(|name| Self::track_flag(app, name, TrackSetting::SOLO));
        Self::track_flag(app, track, TrackSetting::MUTE)
            || (soloing && !Self::track_flag(app, track, TrackSetting::SOLO))
    }

    pub(super) fn toggle_mute(&self, app: &mut App, track: &str) {
        let muted = Self::track_flag(app, track, TrackSetting::MUTE);
        let track = track.to_string();
        Self::change_song(app, |song| {
            song.set_track_written(
                &track,
                TrackSetting::MUTE,
                (!muted).then_some(Data::Bool(true)),
            );
        });
    }

    pub(super) fn toggle_solo(&self, app: &mut App, track: &str) {
        let soloed = Self::track_flag(app, track, TrackSetting::SOLO);
        let names = Self::tracks(app);
        let track = track.to_string();
        Self::change_song(app, |song| {
            for name in &names {
                let on = !soloed && *name == track;
                song.set_track_written(name, TrackSetting::SOLO, on.then_some(Data::Bool(true)));
            }
        });
    }
}
