// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Filter tab: the filter's type over its settings, which a filter type's object describes, or, for the low-pass
//! gate, its description.

use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::synths;
use llamatron_synthesis::constants::file_format::SoundWords;

use super::voice_part_settings::VoicePlace;
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::prelude::*;

impl InstrumentEditor {
    pub(super) fn filter_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> FieldTab {
        let top = self.type_fields(app, SoundWords::FILTER, wiring);
        // An empty slot has no settings: its tab keeps one empty column under its type.
        let place = VoicePlace::Part(SoundWords::FILTER);
        let columns = if Self::is_edited(sound, place) {
            self.edited_columns(app, wiring, place)
        } else {
            vec![TabColumn::new(None, Vec::new())]
        };
        let mut tab = FieldTab::new(synths::MSG_FILTER_TAB, columns);
        tab.top = top;
        tab
    }
}
