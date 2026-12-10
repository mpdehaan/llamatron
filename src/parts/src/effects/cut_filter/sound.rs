// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Cut Filter's sound: each side a Butterworth filter of state-variable sections, one for 12 dB an octave and two
//! for 24 dB, its frequency, its slope and whether it is on each gliding when an edit changes them, so that nothing
//! clicks.

use llamatron_core::data::Data;

use super::{constants, HIGH_SLOPE_START, HIGH_STEPS, LOW_SLOPE_START, LOW_STEPS};
use crate::dsp::smoother::{Smoother, GLIDE_SECONDS};
use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients, SvfOutputs};
use crate::dsp::{BUTTERWORTH_FOUR_Q, BUTTERWORTH_Q};
use crate::effects::frequency_steps::FrequencySteps;
use crate::values::number;

/// Which part of the sound a side keeps: what lies over its corner, as a low cut does, or under it, as a high cut does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keeps {
    Over,
    Under,
}

impl Keeps {
    /// The part of a section's outputs a side keeps.
    #[inline]
    fn of(self, outputs: SvfOutputs) -> f64 {
        match self {
            Keeps::Over => outputs.high,
            Keeps::Under => outputs.low,
        }
    }
}

/// One side of the Cut Filter, as its settings choose it: its steps, the part it keeps, and its keys and slope.
struct SideSettings {
    steps: FrequencySteps,
    keeps: Keeps,
    frequency_key: &'static str,
    slope_key: &'static str,
    slope_start: i64,
}

/// One side of the Cut Filter: its frequency's place across its steps, how far it is on and how far it is at the
/// steeper slope, each gliding, and its sections.
#[derive(Clone, Copy, Debug)]
struct CutSide {
    steps: FrequencySteps,
    keeps: Keeps,
    place: Smoother,
    on: Smoother,
    steep: Smoother,
    gentle: Svf,
    steep_pair: [Svf; STEEP_SECTIONS],
    gentle_coefficients: SvfCoefficients,
    steep_coefficients: [SvfCoefficients; STEEP_SECTIONS],
}

/// The steeper slope's word, which turns its side's two sections in, and how many sections it takes.
const STEEP_SLOPE: i64 = 24;
const STEEP_SECTIONS: usize = BUTTERWORTH_FOUR_Q.len();

impl CutSide {
    fn compiled(spec: &Data, settings: &SideSettings, rate: f64) -> CutSide {
        let steps = settings.steps;
        let hertz = steps.hertz_of(number(spec, settings.frequency_key, steps.start as f64) as i64);
        let start = steps.hertz_of(steps.start).unwrap_or(0.0);
        let place = steps.place_of(hertz.unwrap_or(start));
        let on = if hertz.is_some() { 1.0 } else { 0.0 };
        let steep = if number(spec, settings.slope_key, settings.slope_start as f64) as i64
            == STEEP_SLOPE
        {
            1.0
        } else {
            0.0
        };
        let mut side = CutSide {
            steps,
            keeps: settings.keeps,
            place: Smoother::at(place, GLIDE_SECONDS, rate),
            on: Smoother::at(on, GLIDE_SECONDS, rate),
            steep: Smoother::at(steep, GLIDE_SECONDS, rate),
            gentle: Svf::default(),
            steep_pair: [Svf::default(); STEEP_SECTIONS],
            gentle_coefficients: SvfCoefficients::default(),
            steep_coefficients: [SvfCoefficients::default(); STEEP_SECTIONS],
        };
        side.set_sections(rate);
        side
    }

    /// The sections' coefficients for where the frequency stands.
    fn set_sections(&mut self, rate: f64) {
        let gain = integrator_gain(self.steps.hertz_at(self.place.value()), rate);
        self.gentle_coefficients = SvfCoefficients::new(gain, 1.0 / BUTTERWORTH_Q);
        self.steep_coefficients =
            BUTTERWORTH_FOUR_Q.map(|quality| SvfCoefficients::new(gain, 1.0 / quality));
    }

    #[inline]
    fn process(&mut self, input: f64, rate: f64) -> f64 {
        if self.place.is_moving() {
            self.place.advance();
            self.set_sections(rate);
        }
        self.on.advance();
        self.steep.advance();
        let keeps = self.keeps;
        let gentle = keeps.of(self.gentle.process(input, &self.gentle_coefficients));
        let first = keeps.of(self.steep_pair[0].process(input, &self.steep_coefficients[0]));
        let steep = keeps.of(self.steep_pair[1].process(first, &self.steep_coefficients[1]));
        let filtered = gentle + (steep - gentle) * self.steep.value();
        input + (filtered - input) * self.on.value()
    }

    /// Go on from the side an edit replaces: its sections' memory, and its frequency, on and slope gliding from where
    /// they stood.
    fn carry(&mut self, from: &CutSide, rate: f64) {
        self.gentle = from.gentle;
        self.steep_pair = from.steep_pair;
        self.place.carry(&from.place);
        self.on.carry(&from.on);
        self.steep.carry(&from.steep);
        self.set_sections(rate);
    }

    fn reset(&mut self) {
        self.gentle.reset();
        for section in &mut self.steep_pair {
            section.reset();
        }
    }
}

/// The Cut Filter: its low cut, then its high cut.
pub struct CutFilter {
    low: CutSide,
    high: CutSide,
    rate: f64,
}

impl CutFilter {
    /// The Cut Filter from its spec, at a sample rate.
    pub fn compiled(spec: &Data, rate: f64) -> CutFilter {
        let low = SideSettings {
            steps: LOW_STEPS,
            keeps: Keeps::Over,
            frequency_key: constants::LOW_FREQ,
            slope_key: constants::LOW_SLOPE,
            slope_start: LOW_SLOPE_START,
        };
        let high = SideSettings {
            steps: HIGH_STEPS,
            keeps: Keeps::Under,
            frequency_key: constants::HIGH_FREQ,
            slope_key: constants::HIGH_SLOPE,
            slope_start: HIGH_SLOPE_START,
        };
        CutFilter {
            low: CutSide::compiled(spec, &low, rate),
            high: CutSide::compiled(spec, &high, rate),
            rate,
        }
    }

    /// One sample through the low cut and the high cut.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        let low_cut = self.low.process(input, self.rate);
        self.high.process(low_cut, self.rate)
    }

    /// Go on from the Cut Filter an edit replaces.
    pub fn carry(&mut self, from: &CutFilter) {
        self.low.carry(&from.low, self.rate);
        self.high.carry(&from.high, self.rate);
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        self.low.reset();
        self.high.reset();
    }
}
