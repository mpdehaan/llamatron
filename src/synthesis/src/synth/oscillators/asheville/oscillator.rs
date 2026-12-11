// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of Asheville's three oscillators as its object holds it, written once for all three: its Speed, its Rate at an
//! LFO's speed or its Range at the Audio speed, its Wave or its Shape, its Tune and Fine, its Mix, its Sub and whether
//! it is on. Each takes its settings' descriptions, keys and labels by its number, and Osc 3 offers waves and a range of
//! its own.

use llamatron_core::data::Data;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::shown::Visibility;
use llamatron_core::editing::word::ClosedSet;

use super::sound::{Wave, OSCILLATOR_COUNT};
use super::{
    OSC1_FINE, OSC1_MIX, OSC1_ON, OSC1_RANGE, OSC1_RATE, OSC1_SHAPE, OSC1_SPEED, OSC1_SUB,
    OSC1_TUNE, OSC1_WAVE, OSC2_FINE, OSC2_MIX, OSC2_ON, OSC2_RANGE, OSC2_RATE, OSC2_SHAPE,
    OSC2_SPEED, OSC2_SUB, OSC2_TUNE, OSC2_WAVE, OSC3_FINE, OSC3_MIX, OSC3_ON, OSC3_RANGE,
    OSC3_RATE, OSC3_SHAPE, OSC3_SPEED, OSC3_SUB, OSC3_TUNE, OSC3_WAVE,
};
use crate::constants::spec;
use crate::settings::{Chosen, Flag, Whole, Written};
use crate::synth::constants::part_values;
use crate::synth::speeds as lfo_speed;
use crate::Setting;

/// How fast an oscillator runs: at the note, or at one of an LFO's speeds whatever the note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AshevilleSpeed {
    Audio,
    Low,
    Medium,
    High,
}

impl ClosedSet for AshevilleSpeed {
    const ALL: &'static [AshevilleSpeed] =
        &[AshevilleSpeed::Audio, AshevilleSpeed::Low, AshevilleSpeed::Medium, AshevilleSpeed::High];
    const WORDS: &'static [&'static str] =
        &[part_values::AUDIO, spec::LOW, spec::MEDIUM, spec::HIGH];
}

impl ClosedSet for Wave {
    const ALL: &'static [Wave] = &[
        Wave::Triangle,
        Wave::SharkTooth,
        Wave::Saw,
        Wave::ReverseSaw,
        Wave::Square,
        Wave::WidePulse,
        Wave::NarrowPulse,
    ];
    const WORDS: &'static [&'static str] = &[
        spec::TRIANGLE,
        spec::SHARK,
        spec::SAW,
        spec::REVERSE_SAW,
        spec::SQUARE,
        spec::WIDE,
        spec::NARROW,
    ];
}

/// The descriptions of one oscillator's settings.
struct Descriptions {
    speed: &'static Setting,
    rate: &'static Setting,
    range: &'static Setting,
    wave: &'static Setting,
    shape: &'static Setting,
    tune: &'static Setting,
    fine: &'static Setting,
    mix: &'static Setting,
    sub: &'static Setting,
    on: &'static Setting,
}

/// Each oscillator's descriptions, Osc 1 to Osc 3.
static DESCRIPTIONS: [Descriptions; OSCILLATOR_COUNT] = [
    Descriptions {
        speed: &OSC1_SPEED,
        rate: &OSC1_RATE,
        range: &OSC1_RANGE,
        wave: &OSC1_WAVE,
        shape: &OSC1_SHAPE,
        tune: &OSC1_TUNE,
        fine: &OSC1_FINE,
        mix: &OSC1_MIX,
        sub: &OSC1_SUB,
        on: &OSC1_ON,
    },
    Descriptions {
        speed: &OSC2_SPEED,
        rate: &OSC2_RATE,
        range: &OSC2_RANGE,
        wave: &OSC2_WAVE,
        shape: &OSC2_SHAPE,
        tune: &OSC2_TUNE,
        fine: &OSC2_FINE,
        mix: &OSC2_MIX,
        sub: &OSC2_SUB,
        on: &OSC2_ON,
    },
    Descriptions {
        speed: &OSC3_SPEED,
        rate: &OSC3_RATE,
        range: &OSC3_RANGE,
        wave: &OSC3_WAVE,
        shape: &OSC3_SHAPE,
        tune: &OSC3_TUNE,
        fine: &OSC3_FINE,
        mix: &OSC3_MIX,
        sub: &OSC3_SUB,
        on: &OSC3_ON,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AshevilleOscillator {
    speed: Chosen<AshevilleSpeed>,
    rate: Whole,
    range: Whole,
    wave: Chosen<Wave>,
    shape: Whole,
    tune: Whole,
    fine: Whole,
    mix: Whole,
    sub: Whole,
    on: Flag,
}

impl AshevilleOscillator {
    /// The oscillator of a place, from 0, as the part's data holds it.
    pub fn read(place: usize, data: &Data) -> AshevilleOscillator {
        let described = &DESCRIPTIONS[place];
        AshevilleOscillator {
            speed: Chosen::read(described.speed, data),
            rate: Whole::read(described.rate, data),
            range: Whole::read(described.range, data),
            wave: Chosen::read(described.wave, data),
            shape: Whole::read(described.shape, data),
            tune: Whole::read(described.tune, data),
            fine: Whole::read(described.fine, data),
            mix: Whole::read(described.mix, data),
            sub: Whole::read(described.sub, data),
            on: Flag::read(described.on, data),
        }
    }

    pub fn speed(&self) -> AshevilleSpeed {
        self.speed.played()
    }

    pub fn set_speed(&mut self, speed: Option<AshevilleSpeed>) -> Result<(), Refusal> {
        self.speed.set(speed)
    }

    /// Its Rate at an LFO's speed, in percent of the speed's span.
    pub fn rate(&self) -> i64 {
        self.rate.played()
    }

    pub fn set_rate(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.rate.set(percent)
    }

    /// The hertz its Rate gives at its Speed.
    pub fn rate_hertz(&self) -> f64 {
        lfo_speed::hertz(self.speed().word(), self.rate() as f64)
    }

    /// Its Range at the Audio speed, as an organ pipe's footage, 0 for Osc 3's low range.
    pub fn range(&self) -> i64 {
        self.range.played()
    }

    pub fn set_range(&mut self, feet: Option<i64>) -> Result<(), Refusal> {
        self.range.set(feet)
    }

    pub fn wave(&self) -> Wave {
        self.wave.played()
    }

    pub fn set_wave(&mut self, wave: Option<Wave>) -> Result<(), Refusal> {
        self.wave.set(wave)
    }

    /// Its Shape in the Continuous model, in percent from triangle to a narrow pulse.
    pub fn shape(&self) -> i64 {
        self.shape.played()
    }

    pub fn set_shape(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.shape.set(percent)
    }

    /// Its Tune, in cents.
    pub fn tune(&self) -> i64 {
        self.tune.played()
    }

    pub fn set_tune(&mut self, cents: Option<i64>) -> Result<(), Refusal> {
        self.tune.set(cents)
    }

    /// Its Fine, in tenths of a cent.
    pub fn fine(&self) -> i64 {
        self.fine.played()
    }

    pub fn set_fine(&mut self, tenths: Option<i64>) -> Result<(), Refusal> {
        self.fine.set(tenths)
    }

    /// Its level in the mix, in percent.
    pub fn mix(&self) -> i64 {
        self.mix.played()
    }

    pub fn set_mix(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.mix.set(percent)
    }

    /// How many octaves its sub falls under it, 0 for none.
    pub fn sub(&self) -> i64 {
        self.sub.played()
    }

    pub fn set_sub(&mut self, octaves: Option<i64>) -> Result<(), Refusal> {
        self.sub.set(octaves)
    }

    pub fn is_on(&self) -> bool {
        self.on.played()
    }

    pub fn set_on(&mut self, on: Option<bool>) {
        self.on.set(on);
    }

    /// Whether it runs at an LFO's speed, at its Rate, rather than at the note.
    pub fn runs_as_lfo(&self) -> bool {
        self.speed() != AshevilleSpeed::Audio
    }

    pub fn write(&self, written: &mut Written) {
        self.speed.write(written);
        self.rate.write(written);
        self.range.write(written);
        self.wave.write(written);
        self.shape.write(written);
        self.tune.write(written);
        self.fine.write(written);
        self.mix.write(written);
        self.sub.write(written);
        self.on.write(written);
    }

    /// Its rows, reaching it in its object through `get` and `get_mut`: the Rate only at an LFO's speed and the Range
    /// only at the Audio speed, and the Wave only where the object is not `continuous` and the Shape only where it is.
    pub fn rows<O: 'static>(
        &self,
        get: impl Fn(&O) -> &AshevilleOscillator + Copy + 'static,
        get_mut: impl Fn(&mut O) -> &mut AshevilleOscillator + Copy + 'static,
        continuous: fn(&O) -> bool,
    ) -> Vec<SettingRow<O, ()>> {
        let mut rate = self.rate.row(move |o| &get(o).rate, move |o, v| get_mut(o).set_rate(v));
        rate.shown = Visibility::when(move |o| get(o).runs_as_lfo());
        rate.measured = Some(Box::new(move |o| get(o).rate_hertz()));
        let mut range = self.range.row(move |o| &get(o).range, move |o, v| get_mut(o).set_range(v));
        range.shown = Visibility::when(move |o| !get(o).runs_as_lfo());
        let mut wave = self.wave.row(move |o| &get(o).wave, move |o, v| get_mut(o).set_wave(v));
        wave.shown = Visibility::when(move |o| !continuous(o));
        let mut shape = self.shape.row(move |o| &get(o).shape, move |o, v| get_mut(o).set_shape(v));
        shape.shown = Visibility::when(continuous);
        vec![
            self.speed.row(move |o| &get(o).speed, move |o, v| get_mut(o).set_speed(v)),
            rate,
            range,
            wave,
            shape,
            self.tune.row(move |o| &get(o).tune, move |o, v| get_mut(o).set_tune(v)),
            self.fine.row(move |o| &get(o).fine, move |o, v| get_mut(o).set_fine(v)),
            self.mix.row(move |o| &get(o).mix, move |o, v| get_mut(o).set_mix(v)),
            self.sub.row(move |o| &get(o).sub, move |o, v| get_mut(o).set_sub(v)),
            self.on.row(move |o| &get(o).on, move |o, v| get_mut(o).set_on(v)),
        ]
    }
}
