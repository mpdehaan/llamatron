// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Oscillators tab: the type, Voices and Glide over the oscillators' settings, which their type's object describes,
//! or, for a kit, its voices.
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::sound::settings::{GLIDE, GLIDES, GLIDE_SHAPE, VOICES};

use super::voice_part_settings::VoicePlace;
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::tab_box::FieldTab;
use crate::prelude::*;

impl InstrumentEditor {
    pub(super) fn oscillators_tab(
        &self,
        app: &App,
        sound: &Sound,
        wiring: &mut Wiring,
    ) -> FieldTab {
        let mut top = self.type_fields(app, spec::OSCILLATORS, wiring);
        let playing = [VOICES.id(), GLIDES.id(), GLIDE.id(), GLIDE_SHAPE.id()];
        top.extend(self.sound_fields(app, &playing, wiring));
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
