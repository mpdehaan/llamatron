// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID ADSR's settings as an object: the steps of the chip's tables its Attack, Decay, Sustain and Release take.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;

use super::{
    SidAdsr, SidSteps, ATTACK, ATTACK_MILLISECONDS, DECAY, FALL_MILLISECONDS, RELEASE, SUSTAIN,
};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::envelopes::{envelope_layout, CompiledEnvelope};

/// The milliseconds a step of the chip's rate table takes, by the table of its stage.
fn time_of(milliseconds: &[i64], step: i64) -> f64 {
    let place = usize::try_from(step).unwrap_or_default();
    milliseconds.get(place).copied().unwrap_or_default() as f64
}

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
            ObjectSetting::of(&ATTACK).heard_by(|_, _, step| time_of(&ATTACK_MILLISECONDS, step)),
            ObjectSetting::of(&DECAY).heard_by(|_, _, step| time_of(&FALL_MILLISECONDS, step)),
            ObjectSetting::of(&SUSTAIN),
            ObjectSetting::of(&RELEASE).heard_by(|_, _, step| time_of(&FALL_MILLISECONDS, step)),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::SID_ADSR)
    }
}
