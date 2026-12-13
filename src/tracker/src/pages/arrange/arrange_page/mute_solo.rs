// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Mutes and solos Arrange's tracks. Only one track is soloed at a time.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::track;
use llamatron_session::document::addresses::TrackRef;

use super::ArrangePage;
use crate::fields::settings_target::SettingsTarget as _;
use crate::prelude::*;

impl ArrangePage {
    pub(super) fn is_drum_track(app: &App, track: &str) -> bool {
        app.session.document.song().track_type(track).is_drum()
    }

    /// Whether a track is muted, by its name.
    pub(super) fn is_muted(app: &App, track: &str) -> bool {
        app.session.document.song().track(track).is_some_and(|held| held.get(&track::MUTE))
    }

    /// Whether a track is soloed, by its name.
    pub(super) fn is_soloed(app: &App, track: &str) -> bool {
        app.session.document.song().track(track).is_some_and(|held| held.get(&track::SOLO))
    }

    pub(super) fn is_silenced(app: &App, track: &str) -> bool {
        let soloing = Self::tracks(app).iter().any(|name| Self::is_soloed(app, name));
        Self::is_muted(app, track) || (soloing && !Self::is_soloed(app, track))
    }

    pub(super) fn toggle_mute(&self, app: &mut App, track: &str) {
        let muted = Self::is_muted(app, track);
        let track = TrackRef { name: track.to_string() };
        track.write(app, track::MUTE.id(), (!muted).then_some(Data::Bool(true)));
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
                    // The program's own value, soloed or not, so a refusal is not guarded against.
                    let _ = held.set(&track::SOLO, solo);
                }
            }
        });
    }
}
