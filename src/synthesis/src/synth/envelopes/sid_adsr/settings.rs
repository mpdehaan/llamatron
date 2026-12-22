// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID ADSR's settings as an object: the steps of the chip's tables its Attack, Decay, Sustain and Release take.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;

use super::{SidAdsr, SidSteps, ATTACK, DECAY, RELEASE, SUSTAIN};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::envelopes::{envelope_layout, CompiledEnvelope};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SidAdsrEnvelope {
    settings: Settings,
}

impl SidAdsrEnvelope {
    /// The envelope as the voice plays it: each stage a step of the chip's rate table, its sustain a level.
    pub(crate) fn compiled(&self) -> CompiledEnvelope {
        CompiledEnvelope::SidAdsr(SidAdsr::new(SidSteps {
            attack: self.get(&ATTACK) as f64,
            decay: self.get(&DECAY) as f64,
            sustain: self.get(&SUSTAIN) as f64,
            release: self.get(&RELEASE) as f64,
        }))
    }
}

impl HasSettings for SidAdsrEnvelope {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for SidAdsrEnvelope {
    fn of(settings: Settings) -> SidAdsrEnvelope {
        SidAdsrEnvelope { settings }
    }

    fn layout() -> ObjectLayout<SidAdsrEnvelope> {
        envelope_layout(vec![
            ObjectSetting::of(&ATTACK),
            ObjectSetting::of(&DECAY),
            ObjectSetting::of(&SUSTAIN),
            ObjectSetting::of(&RELEASE),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::SID_ADSR)
    }
}
