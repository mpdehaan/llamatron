// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch1's settings as an object: its tone (Mode, Source, Harmonics, Spread, Morph, Fold and Grain) and its hit
//! (Attack, Hold, Decay, Curve, and while it is bent its Bend and Bend time).

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::synths;

use super::waves::WaveSource;
use super::{
    text, ATTACK, BEND, BEND_TIME, CURVE, DECAY, FOLD, HARMONICS, HOLD, MODE, MORPH, SOURCE, SPREAD,
};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::oscillators::grain::GRAIN;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};

/// How the hit plays: its pitch bent down, its tones pushed into metal, or plain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlitchDrumMode {
    Bent,
    Metal,
    Normal,
}

impl ClosedSet for GlitchDrumMode {
    const ALL: &'static [GlitchDrumMode] =
        &[GlitchDrumMode::Bent, GlitchDrumMode::Metal, GlitchDrumMode::Normal];
    const WORDS: &'static [&'static str] = &[spec::BENT, spec::METAL, spec::NORMAL];
}

impl ClosedSet for WaveSource {
    const ALL: &'static [WaveSource] =
        &[WaveSource::Waves, WaveSource::Pulses, WaveSource::Bits, WaveSource::Folds];
    const WORDS: &'static [&'static str] = &[spec::WAVES, spec::PULSES, spec::BITS, spec::FOLDS];
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GlitchDrumOscillators {
    settings: Settings,
}

impl GlitchDrumOscillators {
    fn is_bent(&self) -> bool {
        self.get(&MODE) == GlitchDrumMode::Bent
    }
}

impl HasSettings for GlitchDrumOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for GlitchDrumOscillators {
    fn of(settings: Settings) -> GlitchDrumOscillators {
        GlitchDrumOscillators { settings }
    }

    /// Two columns: the tone, and the hit, its Bend and Bend time only while it is bent.
    fn layout() -> ObjectLayout<GlitchDrumOscillators> {
        let tone = vec![
            ObjectSetting::of(&MODE),
            ObjectSetting::of(&SOURCE),
            ObjectSetting::of(&HARMONICS),
            ObjectSetting::of(&SPREAD),
            ObjectSetting::of(&MORPH),
            ObjectSetting::of(&FOLD),
            ObjectSetting::of(&GRAIN),
        ];
        let hit = vec![
            ObjectSetting::of(&ATTACK),
            ObjectSetting::of(&HOLD),
            ObjectSetting::of(&DECAY),
            ObjectSetting::of(&CURVE),
            ObjectSetting::of(&BEND).when(GlitchDrumOscillators::is_bent),
            ObjectSetting::of(&BEND_TIME).when(GlitchDrumOscillators::is_bent),
        ];
        ObjectLayout::columns(
            synths::MSG_OSCILLATORS_TAB,
            vec![(Some(text::MSG_TONE_HEADING), tone), (Some(text::MSG_HIT_HEADING), hit)],
        )
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::GLITCH_DRUM)
    }
}

impl OscillatorSettings for GlitchDrumOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }
}
