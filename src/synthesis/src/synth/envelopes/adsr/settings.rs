// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ADSR's settings as an object: its Attack and the attack's curve, Hold, Decay, Snap, Sustain and Release.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::{seconds, share};

use super::{compiled, EnvelopeStages, Stages, DECAY, HOLD, SNAP, SUSTAIN};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::envelopes::{envelope_layout, CompiledEnvelope, ATTACK, ATTACK_CURVE, RELEASE};

#[derive(Clone, Debug, PartialEq)]
pub struct AdsrEnvelope {
    settings: Settings,
}

impl AdsrEnvelope {
    /// The envelope as the voice plays it.
    pub(crate) fn compiled(&self) -> CompiledEnvelope {
        let stages = Stages {
            attack: seconds(self.get(&ATTACK)),
            curve: self.get(&ATTACK_CURVE) as f64,
            hold: seconds(self.get(&HOLD)),
            decay: seconds(self.get(&DECAY)),
            snap: share(self.get(&SNAP)),
            sustain: share(self.get(&SUSTAIN)),
            release: seconds(self.get(&RELEASE)),
        };
        compiled(stages, EnvelopeStages::EveryStage)
    }
}

impl HasSettings for AdsrEnvelope {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for AdsrEnvelope {
    fn of(settings: Settings) -> AdsrEnvelope {
        AdsrEnvelope { settings }
    }

    fn layout() -> ObjectLayout<AdsrEnvelope> {
        envelope_layout(vec![
            ObjectSetting::of(&ATTACK),
            ObjectSetting::of(&ATTACK_CURVE),
            ObjectSetting::of(&HOLD),
            ObjectSetting::of(&DECAY),
            ObjectSetting::of(&SNAP),
            ObjectSetting::of(&SUSTAIN),
            ObjectSetting::of(&RELEASE),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::ADSR)
    }
}
