// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Cut Filter's sound: each side a Butterworth filter of state-variable sections, one for 12 dB an octave and two
//! for 24 dB, its frequency, its slope and whether it is on each gliding when an edit changes them, so that nothing
//! clicks.

use llamatron_core::editing::described::HasSettings;

use super::settings::CutFilterEffect;
use super::{HIGH_FREQ, HIGH_SLOPE, HIGH_STEPS, LOW_FREQ, LOW_SLOPE, LOW_STEPS};
use crate::dsp::response::{Response, UNCHANGED};
use crate::dsp::smoother::{Smoother, GLIDE_SECONDS};
use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients, SvfOutputs, SvfResponse};
use crate::dsp::{BUTTERWORTH_FOUR_Q, BUTTERWORTH_Q};
use crate::effects::frequency_steps::FrequencySteps;

/// Which part of the sound a side keeps: what lies over its corner, as a low cut does, or under it, as a high cut does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeptBand {
    Over,
    Under,
}

impl KeptBand {
    /// The part of a section's outputs a side keeps.
    #[inline]
    fn of(self, outputs: SvfOutputs) -> f64 {
        match self {
            KeptBand::Over => outputs.high,
            KeptBand::Under => outputs.low,
        }
    }

    /// The same part of a section's responses.
    fn of_response(self, response: SvfResponse) -> Response {
        match self {
            KeptBand::Over => response.high,
            KeptBand::Under => response.low,
        }
    }
}

/// One side of the Cut Filter, as its settings choose it: its steps, the part it keeps, its frequency in hertz and its
/// slope in decibels an octave.
struct CompiledCutEdge {
    steps: FrequencySteps,
    keeps: KeptBand,
    frequency: i64,
    slope: i64,
}

/// One side of the Cut Filter: its frequency's place across its steps, how far it is on and how far it is at the
/// steeper slope, each gliding, and its sections.
#[derive(Clone, Copy, Debug)]
struct CutEdge {
    steps: FrequencySteps,
    keeps: KeptBand,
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

impl CutEdge {
    fn compiled(settings: &CompiledCutEdge, rate: f64) -> CutEdge {
        let steps = settings.steps;
        let hertz = steps.hertz_of(settings.frequency);
        let start = steps.hertz_of(steps.start).unwrap_or(0.0);
        let place = steps.place_of(hertz.unwrap_or(start));
        let on = if hertz.is_some() { 1.0 } else { 0.0 };
        let steep = if settings.slope == STEEP_SLOPE { 1.0 } else { 0.0 };
        let mut side = CutEdge {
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

    /// What the side does to a steady sine of a frequency.
    fn response(&self, hertz: f64, rate: f64) -> Response {
        let kept =
            |section: &SvfCoefficients| self.keeps.of_response(section.response(hertz, rate));
        let gentle = kept(&self.gentle_coefficients);
        let [first, second] = &self.steep_coefficients;
        let steep = kept(first) * kept(second);
        let filtered = gentle + (steep - gentle) * self.steep.value();
        UNCHANGED + (filtered - UNCHANGED) * self.on.value()
    }

    /// Go on from the side an edit replaces: its sections' memory, and its frequency, on and slope gliding from where
    /// they stood.
    fn carry(&mut self, from: &CutEdge, rate: f64) {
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
pub(crate) struct CutFilter {
    low: CutEdge,
    high: CutEdge,
    rate: f64,
}

impl CutFilter {
    /// What the effect does to a steady sine of a frequency.
    pub(crate) fn response(&self, hertz: f64) -> Response {
        self.low.response(hertz, self.rate) * self.high.response(hertz, self.rate)
    }

    /// The Cut Filter from its object, at a sample rate.
    pub(crate) fn compiled(effect: &CutFilterEffect, rate: f64) -> CutFilter {
        let low = CompiledCutEdge {
            steps: LOW_STEPS,
            keeps: KeptBand::Over,
            frequency: effect.get(&LOW_FREQ),
            slope: effect.get(&LOW_SLOPE),
        };
        let high = CompiledCutEdge {
            steps: HIGH_STEPS,
            keeps: KeptBand::Under,
            frequency: effect.get(&HIGH_FREQ),
            slope: effect.get(&HIGH_SLOPE),
        };
        CutFilter { low: CutEdge::compiled(&low, rate), high: CutEdge::compiled(&high, rate), rate }
    }

    /// One sample through the low cut and the high cut.
    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        let low_cut = self.low.process(input, self.rate);
        self.high.process(low_cut, self.rate)
    }

    /// Go on from the Cut Filter an edit replaces.
    pub(crate) fn carry(&mut self, from: &CutFilter) {
        self.low.carry(&from.low, self.rate);
        self.high.carry(&from.high, self.rate);
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.low.reset();
        self.high.reset();
    }
}
