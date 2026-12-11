// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Oscillators tab: the type, Voices and Glide over the oscillators' settings, which their type's object describes,
//! or, for a kit, its voices.
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec;

use super::voice_part_settings::VoicePlace;
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::tab_box::FieldTab;
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

impl InstrumentEditor {
    pub(super) fn oscillators_tab(
        &self,
        app: &App,
        sound: &Sound,
        wiring: &mut Wiring,
    ) -> FieldTab {
        let mut top = vec![Self::type_field(sound, spec::OSCILLATORS, wiring)];
        top.extend(Self::voices_field(sound, wiring));
        top.extend(Self::glide_fields(sound, wiring));
        let mut columns = self.kit_columns(app, sound, wiring);
        let place = VoicePlace::Part(spec::OSCILLATORS);
        if Self::is_edited(sound, place) {
            columns.extend(self.edited_columns(app, wiring, place));
        }
        let mut tab = FieldTab::new(synths::MSG_OSCILLATORS_TAB, columns);
        tab.top = top;
        tab
    }
}
