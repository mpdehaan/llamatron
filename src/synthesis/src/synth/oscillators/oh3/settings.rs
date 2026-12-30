// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Oh3's settings as an object: its Wave, its Tuning in half steps, and its Fine.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{ACID_WAVE, TUNING};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::oscillators::detuning::{fine_cents, FINE};
use crate::synth::oscillators::{oscillators_layout, CompiledOscillators, OscillatorSettings};

/// Oh3's waves: the saw, or the square shaped from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AcidWave {
    Saw,
    Square,
}

impl ClosedSet for AcidWave {
    const ALL: &'static [AcidWave] = &[AcidWave::Saw, AcidWave::Square];
    const WORDS: &'static [&'static str] = &[spec::SAW, spec::SQUARE];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Oh3Oscillators {
    settings: Settings,
}

impl HasSettings for Oh3Oscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for Oh3Oscillators {
    fn of(settings: Settings) -> Oh3Oscillators {
        Oh3Oscillators { settings }
    }

    /// One column: its Wave, its Tuning and its Fine.
    fn layout() -> ObjectLayout<Oh3Oscillators> {
        oscillators_layout(vec![
            ObjectSetting::of(&ACID_WAVE),
            ObjectSetting::of(&TUNING),
            ObjectSetting::of(&FINE),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::OH3)
    }
}

impl OscillatorSettings for Oh3Oscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }

    fn tuning_cents(&self) -> f64 {
        fine_cents(self.get(&FINE))
    }
}
