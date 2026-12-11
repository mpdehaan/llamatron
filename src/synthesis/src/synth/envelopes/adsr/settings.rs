// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The ADSR's settings as an object: its Attack and the attack's curve, Hold, Decay, Snap, Sustain and Release.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{Described, Entry, Layout};
use llamatron_core::editing::settings::Settings;
use llamatron_core::units::{seconds, share};

use super::{compiled, Shape, Stages, DECAY, HOLD, SNAP, SUSTAIN};
use crate::constants::spec;
use crate::settings::part_heading;
use crate::synth::envelopes::{envelope_layout, EnvelopePart, ATTACK, ATTACK_CURVE, RELEASE};

#[derive(Clone, Debug, PartialEq)]
pub struct AdsrEnvelope {
    settings: Settings,
}

impl AdsrEnvelope {
    /// The envelope as the voice plays it.
    pub fn compiled(&self) -> EnvelopePart {
        let stages = Stages {
            attack: seconds(self.get(&ATTACK)),
            curve: self.get(&ATTACK_CURVE) as f64,
            hold: seconds(self.get(&HOLD)),
            decay: seconds(self.get(&DECAY)),
            snap: share(self.get(&SNAP)),
            sustain: share(self.get(&SUSTAIN)),
            release: seconds(self.get(&RELEASE)),
        };
        compiled(stages, Shape::EveryStage)
    }
}

impl Described for AdsrEnvelope {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    fn of(settings: Settings) -> AdsrEnvelope {
        AdsrEnvelope { settings }
    }

    fn layout() -> Layout<AdsrEnvelope> {
        envelope_layout(vec![
            Entry::of(&ATTACK),
            Entry::of(&ATTACK_CURVE),
            Entry::of(&HOLD),
            Entry::of(&DECAY),
            Entry::of(&SNAP),
            Entry::of(&SUSTAIN),
            Entry::of(&RELEASE),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::ADSR)
    }
}
