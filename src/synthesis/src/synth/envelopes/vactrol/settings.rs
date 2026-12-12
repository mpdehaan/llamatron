// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Vactrol's settings as an object: its Trigger and a flash's length, and its cell's Response, Memory, Age and
//! Stability.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::{seconds_from_tenths, share};

use super::{vactrol, VactrolCell, AGE, MEMORY, RESPONSE, STABILITY, TRIGGER, TRIGGER_TIME};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::envelopes::{envelope_layout, CompiledEnvelope};
use crate::synth::photocell::CellLighting;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct VactrolEnvelope {
    settings: Settings,
}

impl VactrolEnvelope {
    /// The envelope as the voice plays it.
    pub(crate) fn compiled(&self) -> CompiledEnvelope {
        vactrol(VactrolCell {
            response: share(self.get(&RESPONSE)),
            age: share(self.get(&AGE)),
            stability: share(self.get(&STABILITY)),
            memory: share(self.get(&MEMORY)),
            lit: self.get(&TRIGGER),
            flash: seconds_from_tenths(self.get(&TRIGGER_TIME)),
        })
    }
}

impl HasSettings for VactrolEnvelope {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for VactrolEnvelope {
    fn of(settings: Settings) -> VactrolEnvelope {
        VactrolEnvelope { settings }
    }

    fn layout() -> ObjectLayout<VactrolEnvelope> {
        envelope_layout(vec![
            ObjectSetting::of(&TRIGGER),
            // A flash's length acts only while a flash lights the cell.
            ObjectSetting::of(&TRIGGER_TIME)
                .when(|vactrol: &VactrolEnvelope| vactrol.get(&TRIGGER) == CellLighting::ByFlash),
            ObjectSetting::of(&RESPONSE),
            ObjectSetting::of(&MEMORY),
            ObjectSetting::of(&AGE),
            ObjectSetting::of(&STABILITY),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::VACTROL)
    }
}
