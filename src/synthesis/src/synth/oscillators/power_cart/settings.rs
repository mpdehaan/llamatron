// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! PowerCart's settings as an object: its chip's Voice, the pulse's Duty, the noise's length, the chip's tuning and the
//! console's tone, its Detune and Fine, and the pulse's sweep: its Pace, Direction, Step and Channel. Its file writes
//! the Voice, Duty and Noise, then the sweep, then the tuning, the tone, the Detune and the Fine; its page shows the
//! sweep in a column of its own.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::edited::SavedObject as _;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::synths;

use super::{text, CHANNEL, CHIP_TUNING, CONSOLE_TONE, DIRECTION, PACE, STEP, VOICE};
use crate::constants::spec;
use crate::registry::part_heading;
use crate::synth::oscillators::chip::{DUTY, NOISE};
use crate::synth::oscillators::{detuning, CompiledOscillators, OscillatorSettings};

/// The console chip's voices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CartChannel {
    Pulse,
    Triangle,
    Noise,
}

impl ClosedSet for CartChannel {
    const ALL: &'static [CartChannel] =
        &[CartChannel::Pulse, CartChannel::Triangle, CartChannel::Noise];
    const WORDS: &'static [&'static str] = &[spec::PULSE, spec::TRIANGLE, spec::NOISE];
}

/// Which of the chip's two pulse channels the sweep is: the first sweeps up a period further than the second.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    First,
    Second,
}

impl ClosedSet for Channel {
    const ALL: &'static [Channel] = &[Channel::First, Channel::Second];
    const WORDS: &'static [&'static str] = &[spec::FIRST, spec::SECOND];
}

#[derive(Clone, Debug, PartialEq)]
pub struct PowerCartOscillators {
    settings: Settings,
}

impl PowerCartOscillators {
    /// Whether the part's data plays the chip's triangle, which the chip sounds at one level, so that the Amp is
    /// disconnected while it plays.
    pub fn plays_a_triangle(part: &Data) -> bool {
        PowerCartOscillators::from_data(part).get(&VOICE) == CartChannel::Triangle
    }

    fn plays_pulse(&self) -> bool {
        self.get(&VOICE) == CartChannel::Pulse
    }

    fn plays_noise(&self) -> bool {
        self.get(&VOICE) == CartChannel::Noise
    }
}

impl HasSettings for PowerCartOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for PowerCartOscillators {
    fn of(settings: Settings) -> PowerCartOscillators {
        PowerCartOscillators { settings }
    }

    /// Two columns: the chip, its Duty only on the pulse and its Noise only on the noise; and the sweep, only on the
    /// pulse.
    fn layout() -> ObjectLayout<PowerCartOscillators> {
        type Cart = PowerCartOscillators;
        let voice = vec![
            ObjectSetting::of(&VOICE),
            ObjectSetting::of(&DUTY).when(Cart::plays_pulse),
            ObjectSetting::of(&NOISE).when(Cart::plays_noise),
        ];
        let sweep = vec![
            ObjectSetting::of(&PACE).when(Cart::plays_pulse),
            ObjectSetting::of(&DIRECTION).when(Cart::plays_pulse),
            ObjectSetting::of(&STEP).when(Cart::plays_pulse),
            ObjectSetting::of(&CHANNEL).when(Cart::plays_pulse),
        ];
        let mut tone = vec![ObjectSetting::of(&CHIP_TUNING), ObjectSetting::of(&CONSOLE_TONE)];
        tone.extend(detuning::entries());
        let ids = |entries: &[ObjectSetting<Cart>]| {
            entries.iter().map(ObjectSetting::id).collect::<Vec<_>>()
        };
        let columns = vec![
            (Some(text::MSG_CHIP_HEADING), [ids(&voice), ids(&tone)].concat()),
            (Some(text::MSG_SWEEP_HEADING), ids(&sweep)),
        ];
        let filed = [voice, sweep, tone].into_iter().flatten().collect();
        ObjectLayout::filed(filed).tab(synths::MSG_OSCILLATORS_TAB, columns)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::POWER_CART)
    }
}

impl OscillatorSettings for PowerCartOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        super::compiled(self, rate)
    }

    fn tuning_cents(&self) -> f64 {
        detuning::cents(self)
    }
}
