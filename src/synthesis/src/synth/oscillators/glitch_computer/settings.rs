// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch Computer's settings as an object: its Tone, the tone it is Driven by, and its Grain.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::tones::{DRIVERS, LETTERS};
use super::{DRIVEN_BY, TONE};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::oscillators::grain::GRAIN;
use crate::synth::oscillators::{oscillators_layout, CompiledOscillators, OscillatorSettings};

/// The tones, from a square to noise, by their letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlitchTone {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
}

impl ClosedSet for GlitchTone {
    const ALL: &'static [GlitchTone] = &[
        GlitchTone::A,
        GlitchTone::B,
        GlitchTone::C,
        GlitchTone::D,
        GlitchTone::E,
        GlitchTone::F,
        GlitchTone::G,
        GlitchTone::H,
        GlitchTone::I,
        GlitchTone::J,
    ];
    const WORDS: &'static [&'static str] = &LETTERS;
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The tone that drives the register, by its letter, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Driver {
    Off,
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
}

impl ClosedSet for Driver {
    const ALL: &'static [Driver] = &[
        Driver::Off,
        Driver::A,
        Driver::B,
        Driver::C,
        Driver::D,
        Driver::E,
        Driver::F,
        Driver::G,
        Driver::H,
        Driver::I,
        Driver::J,
    ];
    const WORDS: &'static [&'static str] = &DRIVERS;
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GlitchComputerOscillators {
    settings: Settings,
}

impl HasSettings for GlitchComputerOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for GlitchComputerOscillators {
    fn of(settings: Settings) -> GlitchComputerOscillators {
        GlitchComputerOscillators { settings }
    }

    /// One column: its Tone, Driven by and Grain.
    fn layout() -> ObjectLayout<GlitchComputerOscillators> {
        oscillators_layout(vec![
            ObjectSetting::of(&TONE),
            ObjectSetting::of(&DRIVEN_BY),
            ObjectSetting::of(&GRAIN),
        ])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::GLITCH_COMPUTER)
    }
}

impl OscillatorSettings for GlitchComputerOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }
}
