// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Oscillators tab: the type, Voices and Glide over the oscillators' settings, which their type's object describes,
//! or, for a drum or a kit, its description.
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::text::MSG_PART_HEADINGS;

use super::voice_part_settings::VoicePlace;
use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::document::settings::named_in;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

impl InstrumentEditor {
    pub(super) fn oscillators_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> Tab {
        let mut top = vec![Self::type_field(sound, spec::OSCILLATORS, wiring)];
        top.extend(Self::voices_field(sound, wiring));
        top.extend(Self::glide_fields(sound, wiring));
        let mut columns = Self::kit_columns(app, sound, wiring);
        let place = VoicePlace::Part(spec::OSCILLATORS);
        if Self::is_edited(sound, place) {
            columns.extend(self.edited_columns(app, wiring, place));
        } else {
            columns.extend(Self::described_oscillators(sound, wiring));
        }
        let mut tab = Tab::new(synths::MSG_OSCILLATORS_TAB, columns);
        tab.top = top;
        tab
    }

    /// The oscillators' settings of a drum, as its description lays them out.
    fn described_oscillators(sound: &Sound, wiring: &mut Wiring) -> Vec<TabColumn> {
        let own = Self::setting_fields(sound, spec::OSCILLATORS, wiring);
        if own.is_empty() {
            return Vec::new();
        }
        vec![TabColumn::new(Some(&named_in(MSG_PART_HEADINGS, spec::OSCILLATORS)), own)]
    }
}
