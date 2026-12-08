// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Mutes and solos Arrange's tracks. Only one track is soloed at a time.

use llamatron_model::file::data::Data;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_kind::TrackKind;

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

    /// Whether a track is muted, by its name.
    pub(super) fn is_muted(app: &App, track: &str) -> bool {
        app.document
            .song()
            .track(track)
            .is_some_and(Track::is_muted)
    }

    /// Whether a track is soloed, by its name.
    pub(super) fn is_soloed(app: &App, track: &str) -> bool {
        app.document
            .song()
            .track(track)
            .is_some_and(Track::is_soloed)
    }

    pub(super) fn is_silenced(app: &App, track: &str) -> bool {
        let soloing = Self::tracks(app)
            .iter()
            .any(|name| Self::is_soloed(app, name));
        Self::is_muted(app, track) || (soloing && !Self::is_soloed(app, track))
    }

    pub(super) fn toggle_mute(&self, app: &mut App, track: &str) {
        let muted = Self::is_muted(app, track);
        let track = TrackRef {
            name: track.to_string(),
        };
        store_mute(app, &track, (!muted).then_some(Data::Bool(true)));
    }

    pub(super) fn toggle_solo(&self, app: &mut App, track: &str) {
        let soloed = Self::is_soloed(app, track);
        let names = Self::tracks(app);
        let track = track.to_string();
        Self::change_song(app, |song| {
            for name in &names {
                let on = !soloed && *name == track;
                // The solo switch is set where the track is soloed, and taken out where it is not.
                let solo = Some(on).filter(|soloed| *soloed);
                if let Some(held) = song.track_mut(name) {
                    // Soloed or not, a track's solo switch takes either.
                    let _ = held.set_solo(solo);
                }
            }
        });
    }
}
