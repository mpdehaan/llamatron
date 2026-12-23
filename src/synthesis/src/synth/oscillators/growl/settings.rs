// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Growl's settings as an object, in three columns: the oscillators (each one's wave and octave, Detune, FM and Duo),
//! the mixer (the two levels and Noise) and the character (Uneven and Drift).

use llamatron_core::data::Data;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_core::units::share;

use super::wave::GrowlWave;
use super::{
    constants, oscillator_units, text, Growl, DETUNE, DRIFT, DUO, FM, HUNDREDTHS, LEVEL1, LEVEL2,
    NOISE, OSC1_OCTAVE, OSC1_WAVE, OSC2_OCTAVE, OSC2_WAVE, UNEVEN,
};
use crate::constants::tabs;
use crate::registry::part_heading;
use crate::synth::oscillators::{footage_octaves, CompiledOscillators, OscillatorSettings};

impl ClosedSet for GrowlWave {
    const ALL: &'static [GrowlWave] = &[
        GrowlWave::Triangle,
        GrowlWave::Saw,
        GrowlWave::Square,
        GrowlWave::Pulse,
        GrowlWave::Narrow,
    ];
    const WORDS: &'static [&'static str] = &[
        constants::TRIANGLE,
        constants::SAW,
        constants::SQUARE,
        constants::PULSE,
        constants::NARROW,
    ];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GrowlOscillators {
    settings: Settings,
}

impl GrowlOscillators {
    /// The voice as its settings set it, at a sample rate.
    fn growl(&self, rate: f64) -> Growl {
        let uneven = share(self.get(&UNEVEN));
        // The parts of seed 0 until the instrument seeds its own.
        let units = oscillator_units(0);
        Growl {
            waves: [self.get(&OSC1_WAVE), self.get(&OSC2_WAVE)],
            octaves: [
                footage_octaves(self.get(&OSC1_OCTAVE)),
                footage_octaves(self.get(&OSC2_OCTAVE)),
            ],
            detune: self.get(&DETUNE) as f64 / HUNDREDTHS,
            fm: share(self.get(&FM)),
            is_duo: self.get(&DUO),
            levels: [share(self.get(&LEVEL1)), share(self.get(&LEVEL2))],
            noise: share(self.get(&NOISE)),
            uneven,
            units,
            shapes: units.map(|unit| unit.shape(uneven)),
            drift: share(self.get(&DRIFT)),
            seed: 0,
            rate,
        }
    }
}

impl HasSettings for GrowlOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for GrowlOscillators {
    fn of(settings: Settings) -> GrowlOscillators {
        GrowlOscillators { settings }
    }

    /// Three columns in the order the sound flows: the oscillators, the mixer, and the character.
    fn layout() -> ObjectLayout<GrowlOscillators> {
        let oscillators = vec![
            ObjectSetting::of(&OSC1_WAVE),
            ObjectSetting::of(&OSC1_OCTAVE),
            ObjectSetting::of(&OSC2_WAVE),
            ObjectSetting::of(&OSC2_OCTAVE),
            ObjectSetting::of(&DETUNE),
            ObjectSetting::of(&FM),
            ObjectSetting::of(&DUO),
        ];
        let mixer =
            vec![ObjectSetting::of(&LEVEL1), ObjectSetting::of(&LEVEL2), ObjectSetting::of(&NOISE)];
        let character = vec![ObjectSetting::of(&UNEVEN), ObjectSetting::of(&DRIFT)];
        let ids = |entries: &[ObjectSetting<GrowlOscillators>]| {
            entries.iter().map(ObjectSetting::id).collect::<Vec<_>>()
        };
        let tab = SettingsTab::new(
            tabs::OSCILLATORS,
            vec![
                (Some(text::MSG_OSCILLATORS_HEADING), ids(&oscillators)),
                (Some(text::MSG_MIXER_HEADING), ids(&mixer)),
                (Some(text::MSG_CHARACTER_HEADING), ids(&character)),
            ],
        );
        let filed = [oscillators, mixer, character].into_iter().flatten().collect();
        ObjectLayout::filed(filed).with_tab(tab)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}

impl OscillatorSettings for GrowlOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        CompiledOscillators::Growl(Box::new(self.growl(rate)))
    }
}
