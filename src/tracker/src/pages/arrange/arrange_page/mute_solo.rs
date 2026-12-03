// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Mutes and solos Arrange's tracks. Only one track is soloed at a time.

use llamatron_model::file::data::Data;
use llamatron_model::objects::song::Track;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_names::file_format::TrackSetting;

use super::ArrangePage;
use crate::fields::setting_specs::track::store_mute;
use crate::fields::settings_target::TrackRef;
use crate::page_core::app::App;

impl ArrangePage {
    pub(super) fn kind_of_track(app: &App, track: &str) -> TrackKind {
        let held = app.document.song().track(track);
        held.map_or(TrackKind::Normal, Track::kind)
    }

    pub(super) fn is_drum_track(app: &App, track: &str) -> bool {
        Self::kind_of_track(app, track).is_drum()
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
        let track = TrackRef {
            name: track.to_string(),
        };
        store_mute(app, &track, (!muted).then_some(Data::Bool(true)));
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
