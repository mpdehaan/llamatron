// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Plays an instrument from its page, and opens its preview pattern.

use llamatron_model::objects::instrument_previews::{preview_key, PreviewKind};
use llamatron_model::objects::track_kind::TrackKind;

use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::page_core::app::App;
use crate::page_core::page::Identity;
use crate::pages::listening::{listen_to_instrument, stop_listening_to_pattern, ListenKey};
use crate::pages::pattern::open_preview_pattern;
use crate::playback::instrument_sound::Sound;

impl InstrumentEditor {
    pub(super) fn listen_button(&self, app: &App) -> Field {
        let key = if self.is_listening(app) {
            ListenKey::Stop
        } else {
            ListenKey::Listen
        };
        crate::pages::listening::listen_button(key)
    }

    pub(super) fn is_listening(&self, app: &App) -> bool {
        app.preview.playing_instrument() == Some(self.name.as_str())
    }

    pub(super) fn listen_or_stop(&self, app: &mut App) {
        if self.is_listening(app) {
            stop_listening_to_pattern(app);
            return;
        }
        listen_to_instrument(app, &self.name);
    }

    pub(super) fn open_preview(&self, app: &mut App) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        if instrument.preview().is_none() {
            let sound = Sound::of(instrument);
            let kind = match self.track_kind(app, instrument) {
                TrackKind::Kit => PreviewKind::Kit,
                TrackKind::Drum => PreviewKind::Drum,
                TrackKind::Normal => sound.preview_kind(instrument),
            };
            app.document.change_set(|setlist| {
                if let Some(instrument) = setlist.instrument_mut(&self.name) {
                    instrument.make_preview(kind);
                }
            });
        }
        let key = preview_key(&self.name);
        let crumbs = Identity::crumbs(self, app);
        app.show_page(open_preview_pattern(&key, crumbs));
    }
}
