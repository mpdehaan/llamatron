// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Mute and solo on Arrange, for the cursor's track.

use super::{App, ArrangePage, Data, KeyItem, Keys, TrackSetting};

impl ArrangePage {
    /// Whether a track is a drum track.
    pub(super) fn is_drum_track(app: &App, track: &str) -> bool {
        app.document
            .song()
            .get_track(track)
            .is_some_and(|held| held.is_drum())
    }

    /// Whether a track is muted, or soloed.
    pub(super) fn track_flag(app: &App, track: &str, setting: &str) -> bool {
        app.document
            .song()
            .get_track(track)
            .is_some_and(|held| held.get_written(setting).is_some_and(Data::is_true))
    }

    /// Whether a track is silent: muted, or another track soloed.
    pub(super) fn is_silenced(app: &App, track: &str) -> bool {
        let soloing = Self::tracks(app)
            .iter()
            .any(|name| Self::track_flag(app, name, TrackSetting::SOLO));
        Self::track_flag(app, track, TrackSetting::MUTE)
            || (soloing && !Self::track_flag(app, track, TrackSetting::SOLO))
    }

    /// Mute or unmute the track of the cursor's column, the same Mute as its track editor's.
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

    /// Solo the track of the cursor's column, lifting any other track's solo, since one track is soloed at a time; or lift
    /// its solo.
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

    /// The mute and solo keys for the track of the cursor's column, saying what each would do.
    pub(super) fn mute_keys(&self, app: &App) -> Vec<KeyItem> {
        let Some(track) = self.column_track(app) else {
            return Vec::new();
        };
        let mute = if Self::track_flag(app, &track, TrackSetting::MUTE) {
            &Keys::UNMUTE_TRACK
        } else {
            &Keys::MUTE_TRACK
        };
        let solo = if Self::track_flag(app, &track, TrackSetting::SOLO) {
            &Keys::UNSOLO_TRACK
        } else {
            &Keys::SOLO_TRACK
        };
        vec![Self::bind(mute), Self::bind(solo)]
    }
}
