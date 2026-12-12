// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID's settings as an object: its Wave, Pulse width, Ring and Sync, the Interval of its second oscillator, its
//! Arpeggio, and its Detune and Fine.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::text::fill;
use llamatron_strings::{messages, named};

use super::arpeggio::MOST_STEPS;
use super::{ARPEGGIO, INTERVAL, PULSE_WIDTH, RING_ON, SYNC_ON, WAVE};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::oscillators::{
    detuning, oscillators_layout, CompiledOscillators, OscillatorSettings, SidWave,
};

impl ClosedSet for SidWave {
    const ALL: &'static [SidWave] =
        &[SidWave::Triangle, SidWave::Saw, SidWave::Pulse, SidWave::Noise];
    const WORDS: &'static [&'static str] = &[spec::TRIANGLE, spec::SAW, spec::PULSE, spec::NOISE];
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SidOscillators {
    settings: Settings,
}

impl HasSettings for SidOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for SidOscillators {
    fn of(settings: Settings) -> SidOscillators {
        SidOscillators { settings }
    }

    /// One column: its Wave, Pulse width, Ring, Sync and Interval, its Arpeggio typed in a prompt, then its Detune and
    /// Fine.
    fn layout() -> ObjectLayout<SidOscillators> {
        let prompt = named(messages::MSG_ARPEGGIO_PROMPT, &[(fill::MOST, MOST_STEPS.into())]);
        let mut entries = vec![
            ObjectSetting::of(&WAVE),
            ObjectSetting::of(&PULSE_WIDTH),
            ObjectSetting::of(&RING_ON),
            ObjectSetting::of(&SYNC_ON),
            ObjectSetting::of(&INTERVAL),
            ObjectSetting::of(&ARPEGGIO).prompted(prompt),
        ];
        entries.extend(detuning::entries());
        oscillators_layout(entries)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::SID)
    }
}

impl OscillatorSettings for SidOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }

    fn tuning_cents(&self) -> f64 {
        detuning::cents(self)
    }
}
