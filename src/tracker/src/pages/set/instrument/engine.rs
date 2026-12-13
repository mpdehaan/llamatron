// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Settings tab, which chooses what plays the instrument and shows what that adds, and FluidSynth's Voice tab, each
//! as the instrument's layout places its settings.

use llamatron_core::editing::described::{HasLayout as _, HasSettings as _};
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::{Instrument, SOUND_ENGINE};
use llamatron_strings::synths;
use llamatron_synthesis::synth::sound::settings::FILTER_SHARING;

use super::wiring::Wiring;
use super::InstrumentEditor;
use crate::fields::field_builder::{build_tab, TargetContext};
use crate::fields::layout::TabLayout;
use crate::fields::tab_box::FieldTab;
use crate::prelude::*;

/// The lines the Engine's column takes: its heading and MIDI's five settings, the most an Engine adds, so that changing
/// the Engine never changes the tab's height.
const ENGINE_COLUMN_LINES: usize = 6;

impl InstrumentEditor {
    /// The Settings tab: the Engine above two columns, the settings every instrument has and beside them, under the
    /// Engine's heading, what the Engine adds, a built-in synth's with its sound's Filter. An instrument used from another
    /// track has only its Engine and its Track.
    pub(super) fn settings_tab(
        &self,
        app: &App,
        instrument: &Instrument,
        wiring: &mut Wiring,
    ) -> FieldTab {
        let mut tab = self.declared_tab(app, synths::MSG_INSTRUMENT_SETTINGS_TAB);
        let engine = instrument.get(&SOUND_ENGINE);
        if let Some(column) = tab.columns.last_mut() {
            column.heading = engine.heading().map(str::to_string);
            if engine == SoundEngine::Synth {
                column.fields.extend(self.sound_fields(app, &[FILTER_SHARING.id()], wiring));
            }
            column.reserved_lines = ENGINE_COLUMN_LINES;
        }
        tab.columns.retain(|column| column.reserved_lines > 0 || !column.fields.is_empty());
        tab.top = vec![self.declared_field(app, SOUND_ENGINE.id())];
        tab
    }

    /// FluidSynth's Voice tab: the General MIDI sound that plays the instrument, which a drum track leaves to its kit,
    /// and the channel it plays on.
    pub(super) fn voice_tab(&self, app: &App) -> FieldTab {
        self.declared_tab(app, synths::MSG_VOICE_TAB)
    }

    /// The instrument's tab of a label, its settings as its layout places them and as the instrument shows them now.
    fn declared_tab(&self, app: &App, label: &str) -> FieldTab {
        let placed =
            Instrument::layout().tab_placements().into_iter().find(|tab| tab.label == label);
        let context = TargetContext { app, target: &self.target() };
        placed.map_or_else(
            || FieldTab::new(label, Vec::new()),
            |tab| build_tab(TabLayout::placed(tab), &context),
        )
    }
}
