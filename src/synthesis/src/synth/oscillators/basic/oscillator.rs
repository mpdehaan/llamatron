// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of Basic's oscillators as its object holds it, written once for all of them: its Wave, off where it is left out,
//! its Detune and Fine, and its Level, each labeled by the number of the oscillator the page shows.

use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{DETUNE, FINE, LEVEL, SHOWN_NUMBER, WAVEFORM};
use crate::constants::{spec, tabs};
use crate::synth::oscillators::tables::Waveform;

/// An oscillator's Wave, or Off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OscillatorWave {
    Off,
    Square,
    Saw,
    Sine,
    Triangle,
    Pulse,
}

impl ClosedSet for OscillatorWave {
    const ALL: &'static [OscillatorWave] = &[
        OscillatorWave::Off,
        OscillatorWave::Square,
        OscillatorWave::Saw,
        OscillatorWave::Sine,
        OscillatorWave::Triangle,
        OscillatorWave::Pulse,
    ];
    const WORDS: &'static [&'static str] =
        &[spec::OFF, spec::SQUARE, spec::SAW, spec::SINE, spec::TRIANGLE, spec::PULSE];
    const ORDER: PickerOrder = PickerOrder::ByNameAfter(spec::OFF);
}

impl OscillatorWave {
    /// The waveform it plays; None where it is off.
    pub(crate) fn waveform(self) -> Option<Waveform> {
        match self {
            OscillatorWave::Off => None,
            OscillatorWave::Square => Some(Waveform::Square),
            OscillatorWave::Saw => Some(Waveform::Saw),
            OscillatorWave::Sine => Some(Waveform::Sine),
            OscillatorWave::Triangle => Some(Waveform::Triangle),
            OscillatorWave::Pulse => Some(Waveform::Pulse),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BasicOscillator {
    settings: Settings,
}

impl HasSettings for BasicOscillator {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for BasicOscillator {
    fn of(settings: Settings) -> BasicOscillator {
        BasicOscillator { settings }
    }

    /// One column: its Wave, Detune, Fine and Level.
    fn layout() -> ObjectLayout<BasicOscillator> {
        let entries = vec![
            ObjectSetting::of(&WAVEFORM),
            ObjectSetting::of(&DETUNE),
            ObjectSetting::of(&FINE),
            ObjectSetting::of(&LEVEL),
        ];
        let numbered = entries.into_iter().map(|entry| entry.numbered(SHOWN_NUMBER));
        ObjectLayout::column(tabs::OSCILLATORS, numbered.collect())
    }
}
