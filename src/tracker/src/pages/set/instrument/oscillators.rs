// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Oscillators tab: the type, Voices and Glide over the oscillators' settings, which their type's object describes,
//! or, for a drum or a kit, its description.
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::text::MSG_PART_HEADINGS;

use super::oscillator_settings::OscillatorsRef;
use super::wiring::{Wiring, Write};
use super::InstrumentEditor;
use crate::document::settings::named_in;
use crate::fields::field_builder::{setting_field, TargetContext};
use crate::fields::tab_box::{Tab, TabColumn};
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

impl InstrumentEditor {
    pub(super) fn oscillators_tab(&self, app: &App, sound: &Sound, wiring: &mut Wiring) -> Tab {
        let mut top = vec![Self::type_field(sound, spec::OSCILLATORS, wiring)];
        top.extend(Self::voices_field(sound, wiring));
        top.extend(Self::glide_fields(sound, wiring));
        let mut columns = Self::kit_columns(app, sound, wiring);
        if oscillators::editor(&sound.part_type(spec::OSCILLATORS)).is_some() {
            columns.extend(self.edited_columns(app, wiring));
        } else {
            columns.extend(Self::described_oscillators(sound, wiring));
        }
        let mut tab = Tab::new(synths::MSG_OSCILLATORS_TAB, columns);
        tab.top = top;
        tab
    }

    /// The columns of the oscillators' settings as their type's object describes them, each field putting the
    /// oscillators back as their type starts with the reset key.
    fn edited_columns(&self, app: &App, wiring: &mut Wiring) -> Vec<TabColumn> {
        let target = OscillatorsRef { instrument: self.name.clone() };
        let context = TargetContext { app, target: &target };
        let reset = Write::PartType(spec::OSCILLATORS);
        let mut columns = Vec::new();
        for column in target.columns(&app.document) {
            let fields = column
                .rows
                .iter()
                .map(|row| wiring.with_reset(reset, setting_field(row.key, &context)))
                .collect();
            columns.push(TabColumn::new(column.heading.as_deref(), fields));
        }
        columns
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
