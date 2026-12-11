// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Modulators tab.

use llamatron_model::schema::tables::limits::LFO_COUNT;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::LFOS;
use llamatron_synthesis::synth::modulators;
use llamatron_synthesis::synth::sound::sorted_by_name;

use super::values::{text, type_choice};
use super::voice_part_settings::VoicePlace;
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::fields::field::Field;
use crate::fields::tab_box::{FieldTab, TabColumn};
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

impl InstrumentEditor {
    pub(super) fn slot_type_field(sound: &Sound, wiring: &mut Wiring, number: usize) -> Field {
        let label = named(synths::MSG_LFO_TYPE_LABEL, &[(fill::NUMBER, number.into())]);
        let current = text(&sound.lfo_setting(number, spec::TYPE));
        let field = type_choice(&label, modulator_types(), &current);
        wiring.connected(
            Write::Item(LFOS, number, spec::TYPE),
            field.with_label_override(labels::MSG_LFO_TYPE_SHOWN_LABEL),
        )
    }

    /// The Modulators tab: a boxed column for each slot, its type above the settings its type's object describes.
    pub(super) fn lfos_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> FieldTab {
        let mut columns = Vec::new();
        for number in 1..=LFO_COUNT as usize {
            let mut fields = vec![Self::slot_type_field(sound, wiring, number)];
            let place = VoicePlace::Item { list: LFOS, number };
            if Self::is_edited(sound, place) {
                fields.extend(self.edited_part_fields(app, wiring, place));
            }
            let heading = named(synths::MSG_LFO_LABEL, &[(fill::NUMBER, number.into())]);
            let mut column = TabColumn::new(Some(&heading), fields);
            column.boxed = true;
            columns.push(column);
        }
        FieldTab::new(synths::MSG_LFOS_TAB, columns)
    }
}

pub(super) fn modulator_types() -> Vec<(&'static str, String)> {
    sorted_by_name(modulators::offered())
}
