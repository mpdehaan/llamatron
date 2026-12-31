// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Pocket's settings as an object: its chip's Voice, the pulse's Duty, the wave channel's Shape, the noise's
//! length, the sweep's Pace, Direction and Step, and its Tune and Fine.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{CHIP_VOICE, SWEEP_DIRECTION, SWEEP_PACE, SWEEP_STEP, WAVE_SHAPE};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::oscillators::chip::{DUTY, NOISE};
use crate::synth::oscillators::{
    oscillators_layout, tuning, ChipChannel, CompiledOscillators, OscillatorSettings,
};

impl ClosedSet for ChipChannel {
    const ALL: &'static [ChipChannel] =
        &[ChipChannel::Pulse, ChipChannel::Wave, ChipChannel::Noise];
    const WORDS: &'static [&'static str] = &[spec::PULSE, spec::WAVE, spec::NOISE];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// The shapes the wave channel's table is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WaveShape {
    Triangle,
    Saw,
    Square,
    Sine,
    Organ,
}

impl ClosedSet for WaveShape {
    const ALL: &'static [WaveShape] = &[
        WaveShape::Triangle,
        WaveShape::Saw,
        WaveShape::Square,
        WaveShape::Sine,
        WaveShape::Organ,
    ];
    const WORDS: &'static [&'static str] =
        &[spec::TRIANGLE, spec::SAW, spec::SQUARE, spec::SINE, spec::ORGAN];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PocketOscillators {
    settings: Settings,
}

impl PocketOscillators {
    fn plays_pulse(&self) -> bool {
        self.get(&CHIP_VOICE) == ChipChannel::Pulse
    }

    fn plays_wave(&self) -> bool {
        self.get(&CHIP_VOICE) == ChipChannel::Wave
    }

    fn plays_noise(&self) -> bool {
        self.get(&CHIP_VOICE) == ChipChannel::Noise
    }
}

impl HasSettings for PocketOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for PocketOscillators {
    fn of(settings: Settings) -> PocketOscillators {
        PocketOscillators { settings }
    }

    fn layout() -> ObjectLayout<PocketOscillators> {
        let mut entries = vec![
            ObjectSetting::of(&CHIP_VOICE),
            ObjectSetting::of(&DUTY).used_while(PocketOscillators::plays_pulse),
            ObjectSetting::of(&WAVE_SHAPE).used_while(PocketOscillators::plays_wave),
            ObjectSetting::of(&NOISE).used_while(PocketOscillators::plays_noise),
            ObjectSetting::of(&SWEEP_PACE),
            ObjectSetting::of(&SWEEP_DIRECTION),
            ObjectSetting::of(&SWEEP_STEP),
        ];
        entries.extend(tuning::entries());
        let wave = [CHIP_VOICE.id(), DUTY.id(), WAVE_SHAPE.id(), NOISE.id()];
        oscillators_layout(entries).with_first(&[&wave[..], &[SWEEP_DIRECTION.id()]].concat())
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::POCKET)
    }
}

impl OscillatorSettings for PocketOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }

    fn tuning_cents(&self) -> f64 {
        tuning::cents(self, &tuning::TUNE, &tuning::FINE)
    }
}
