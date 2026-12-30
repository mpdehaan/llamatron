// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID's settings as an object: its Wave, Pulse width, Ring and Sync, the Interval of its second oscillator, its
//! Arpeggio, and its Tune and Fine.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{ARPEGGIO, ARPEGGIO_SPEED, FRAME_RATE, INTERVAL, PULSE_WIDTH, RING_ON, SYNC_ON, WAVE};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::oscillators::{
    oscillators_layout, tuning, CompiledOscillators, OscillatorSettings, SidWave,
};

impl ClosedSet for SidWave {
    const ALL: &'static [SidWave] =
        &[SidWave::Triangle, SidWave::Saw, SidWave::Pulse, SidWave::Noise];
    const WORDS: &'static [&'static str] = &[spec::TRIANGLE, spec::SAW, spec::PULSE, spec::NOISE];
    const ORDER: PickerOrder = PickerOrder::ByName;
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

    /// One column: its Wave, its Arpeggio edited on a page of its own with its Frame rate and Speed, its Pulse width, its
    /// Tune and Fine, then its Interval with the Ring and the Sync it is for.
    fn layout() -> ObjectLayout<SidOscillators> {
        let mut entries = vec![
            ObjectSetting::of(&WAVE),
            ObjectSetting::of(&PULSE_WIDTH),
            ObjectSetting::of(&RING_ON),
            ObjectSetting::of(&SYNC_ON),
            ObjectSetting::of(&INTERVAL),
            ObjectSetting::of(&ARPEGGIO),
            ObjectSetting::of(&ARPEGGIO_SPEED),
            ObjectSetting::of(&FRAME_RATE),
        ];
        entries.extend(tuning::entries());
        let arpeggio = [ARPEGGIO.id(), FRAME_RATE.id(), ARPEGGIO_SPEED.id()];
        oscillators_layout(entries)
            .with_first(&[&[WAVE.id()], &arpeggio[..]].concat())
            .with_last(&[INTERVAL.id(), RING_ON.id(), SYNC_ON.id()])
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
        tuning::cents(self, &tuning::TUNE, &tuning::FINE)
    }
}
