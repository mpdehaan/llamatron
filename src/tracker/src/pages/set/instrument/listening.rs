// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Listening to an instrument from its page: its Listen button, and the preview page it opens.

use llamatron_model::objects::instrument_previews::preview_key;
use llamatron_names::spec;

use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::page_core::app::App;
use crate::page_core::page::Identity;
use crate::pages::listening::{listen_to_instrument, stop_listening_to_pattern, ListenKey};
use crate::pages::pattern::open_preview_pattern;
use crate::playback::instrument_sound::Sound;

impl InstrumentEditor {
    /// The Listen button, which listens to the instrument, or stops it while it plays.
    pub(super) fn listen_button(&self, app: &App) -> Field {
        let key = if self.is_listening(app) {
            ListenKey::Stop
        } else {
            ListenKey::Listen
        };
        crate::pages::listening::listen_button(key)
    }

    /// Whether the instrument's preview pattern is being listened to.
    pub(super) fn is_listening(&self, app: &App) -> bool {
        app.preview.playing_instrument() == Some(self.name.as_str())
    }

    /// L and the Listen button: listen to the instrument's preview pattern through it, or stop while it plays.
    pub(super) fn listen_or_stop(&self, app: &mut App) {
        if self.is_listening(app) {
            stop_listening_to_pattern(app);
            return;
        }
        listen_to_instrument(app, &self.name);
    }

    /// The Preview pattern button: open the pattern editor on the instrument's preview pattern, made first if it has none,
    /// with this page's crumbs before it, so that ESC comes back here.
    pub(super) fn open_preview(&self, app: &mut App) {
        let Some(instrument) = self.instrument(app) else {
            return;
        };
        if instrument.preview().is_none() {
            let sound = Sound::of(instrument);
            let drum = self.role(app, instrument, &sound) == spec::PERCUSSION;
            app.document.change_set(|setlist| {
                if let Some(instrument) = setlist.instrument_mut(&self.name) {
                    instrument.make_preview(drum);
                }
            });
        }
        let key = preview_key(&self.name);
        let crumbs = Identity::crumbs(self, app);
        app.show_page(open_preview_pattern(&key, crumbs));
    }
}
