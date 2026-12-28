// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch1's settings as an object: its tone (Mode, Wave, Harmonics, Spread, Fold and Grain) and its hit (Attack,
//! Decay, Body, and while it is bent its Bend and Bend time).

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{text, ATTACK, BEND, BEND_TIME, BODY, DECAY, FOLD, HARMONICS, MODE, SPREAD, WAVE};
use crate::constants::{spec, tabs};
use crate::registry::part_heading;
use crate::synth::oscillators::grain::GRAIN;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};

/// How the hit plays: its pitch bent down, its tones pushed into metal, plain, or its tones struck one after another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlitchDrumMode {
    Bent,
    Metal,
    Normal,
    Roll,
}

impl ClosedSet for GlitchDrumMode {
    const ALL: &'static [GlitchDrumMode] = &[
        GlitchDrumMode::Bent,
        GlitchDrumMode::Metal,
        GlitchDrumMode::Normal,
        GlitchDrumMode::Roll,
    ];
    const WORDS: &'static [&'static str] = &[spec::BENT, spec::METAL, spec::NORMAL, spec::ROLL];
    const ORDER: PickerOrder = PickerOrder::ByName;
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
            ObjectSetting::of(&WAVE),
            ObjectSetting::of(&HARMONICS),
            ObjectSetting::of(&SPREAD),
            ObjectSetting::of(&FOLD),
            ObjectSetting::of(&GRAIN),
        ];
        let hit = vec![
            ObjectSetting::of(&ATTACK),
            ObjectSetting::of(&DECAY),
            ObjectSetting::of(&BODY),
            ObjectSetting::of(&BEND).when(GlitchDrumOscillators::is_bent),
            ObjectSetting::of(&BEND_TIME).when(GlitchDrumOscillators::is_bent),
        ];
        ObjectLayout::columns(
            tabs::OSCILLATORS,
            vec![(text::MSG_TONE_HEADING, tone), (text::MSG_HIT_HEADING, hit)],
        )
        .with_first(&[MODE.id(), GRAIN.id()])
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
