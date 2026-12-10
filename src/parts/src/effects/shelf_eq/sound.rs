// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shelf EQ's sound: a low shelf, then a high shelf, each its gentle tone control shelf and a firm state-variable
//! shelf run side by side and blended by its slope, so that a changed slope glides as its frequency and gain do.
//!
//! The firm shelf mixes a state-variable filter's outputs, at a Q of a Butterworth's so that it has no bump: with A the
//! square root of the gain, a low shelf is the input plus k (A - 1) of the band plus (A^2 - 1) of the low, its corner
//! moved down by the square root of A; a high shelf is A^2 of the input plus k (1 - A) A of the band plus (1 - A^2) of
//! the low, its corner moved up by as much.
// After Andrew Simper, "Linear Trap Integrated SVF" (Cytomic technical paper, 2013); our own implementation.

use llamatron_core::data::Data;

use super::gentle::{End, GentleShelf, ShelfLevel};
use super::{
    constants, FIRM_SLOPE, HIGH_STEPS, LOW_STEPS, MOST_DECIBELS, SLOPE_START, STEPS_A_DECIBEL,
};
use crate::dsp::smoother::{Smoother, GLIDE_SECONDS};
use crate::dsp::svf::{integrator_gain, Svf, SvfCoefficients};
use crate::dsp::{BUTTERWORTH_Q, DECIBEL_BASE};
use crate::effects::frequency_steps::FrequencySteps;
use crate::effects::knobs::{GlidingKnobs, Knob, KNOB_COUNT};
use crate::effects::sides::Side;
use crate::values::number;

/// The decibels over which a gain's square root is ten times greater: forty, as a gain's own is twenty.
const DECIBELS_A_ROOT_DECADE: f64 = 40.0;
/// How far apart a well-matched stereo unit's two sides' corners are, as a share of the corner.
const CORNER_SPREAD: f64 = 0.02;

/// The knobs the Shelf EQ turns, which the Mod Matrix moves.
const TURNED: [Knob; 4] = [Knob::LowFreq, Knob::LowGain, Knob::HighFreq, Knob::HighGain];

/// One shelf as its settings choose it: its end, its steps, its knobs and its keys.
struct ShelfSettings {
    end: End,
    steps: FrequencySteps,
    frequency: Knob,
    gain: Knob,
    frequency_key: &'static str,
    gain_key: &'static str,
    slope_key: &'static str,
}

const LOW: ShelfSettings = ShelfSettings {
    end: End::Under,
    steps: LOW_STEPS,
    frequency: Knob::LowFreq,
    gain: Knob::LowGain,
    frequency_key: constants::LOW_FREQ,
    gain_key: constants::LOW_GAIN,
    slope_key: constants::LOW_SLOPE,
};

const HIGH: ShelfSettings = ShelfSettings {
    end: End::Over,
    steps: HIGH_STEPS,
    frequency: Knob::HighFreq,
    gain: Knob::HighGain,
    frequency_key: constants::HIGH_FREQ,
    gain_key: constants::HIGH_GAIN,
    slope_key: constants::HIGH_SLOPE,
};

/// The decibels of a place across a gain's turn, from its most cut at 0 to its most lift at 1.
fn decibels_at(place: f64) -> f64 {
    let most = MOST_DECIBELS as f64;
    (2.0 * place - 1.0) * most
}

/// The place across a gain's turn of some decibels.
fn place_of_decibels(decibels: f64) -> f64 {
    let most = MOST_DECIBELS as f64;
    ((decibels + most) / (2.0 * most)).clamp(0.0, 1.0)
}

/// How much of each of a state-variable filter's outputs a firm shelf mixes: the input's, the band's and the low's.
#[derive(Clone, Copy, Debug, Default)]
struct FirmMix {
    coefficients: SvfCoefficients,
    input: f64,
    band: f64,
    low: f64,
}

impl FirmMix {
    fn new(level: ShelfLevel, end: End, rate: f64) -> FirmMix {
        let root = DECIBEL_BASE.powf(level.decibels / DECIBELS_A_ROOT_DECADE);
        let damping = 1.0 / BUTTERWORTH_Q;
        let gain = integrator_gain(level.hertz, rate);
        match end {
            End::Under => FirmMix {
                coefficients: SvfCoefficients::new(gain / root.sqrt(), damping),
                input: 1.0,
                band: damping * (root - 1.0),
                low: root * root - 1.0,
            },
            End::Over => FirmMix {
                coefficients: SvfCoefficients::new(gain * root.sqrt(), damping),
                input: root * root,
                band: damping * (1.0 - root) * root,
                low: 1.0 - root * root,
            },
        }
    }
}

/// One shelf: its gentle and firm filters, and how far it stands at the firm slope, gliding.
#[derive(Clone, Copy, Debug)]
struct Shelf {
    end: End,
    gentle: GentleShelf,
    firm: Svf,
    firm_mix: FirmMix,
    firm_share: Smoother,
}

impl Shelf {
    fn compiled(spec: &Data, settings: &ShelfSettings, rate: f64) -> Shelf {
        let firm = number(spec, settings.slope_key, SLOPE_START as f64) as i64 == FIRM_SLOPE;
        Shelf {
            end: settings.end,
            gentle: GentleShelf::default(),
            firm: Svf::default(),
            firm_mix: FirmMix::default(),
            firm_share: Smoother::at(if firm { 1.0 } else { 0.0 }, GLIDE_SECONDS, rate),
        }
    }

    fn set(&mut self, level: ShelfLevel, rate: f64) {
        self.gentle.set(level, self.end, rate);
        self.firm_mix = FirmMix::new(level, self.end, rate);
    }

    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        self.firm_share.advance();
        let gentle = self.gentle.process(input);
        let outputs = self.firm.process(input, &self.firm_mix.coefficients);
        let mix = &self.firm_mix;
        let firm = mix.input * input + mix.band * outputs.band + mix.low * outputs.low;
        gentle + (firm - gentle) * self.firm_share.value()
    }

    fn carry(&mut self, from: &Shelf) {
        self.gentle = from.gentle;
        self.firm = from.firm;
        self.firm_share.carry(&from.firm_share);
    }

    fn reset(&mut self) {
        self.gentle.reset();
        self.firm.reset();
    }
}

/// The Shelf EQ: its two shelves and its knobs gliding.
pub struct ShelfEq {
    low: Shelf,
    high: Shelf,
    knobs: GlidingKnobs,
    rate: f64,
    side: Side,
}

impl ShelfEq {
    /// The Shelf EQ from its spec, at a sample rate: each shelf's frequency, its gain in its steps and its slope.
    pub fn compiled(spec: &Data, rate: f64) -> ShelfEq {
        let mut set = [0.0; KNOB_COUNT];
        for settings in [&LOW, &HIGH] {
            let steps = settings.steps;
            let hertz =
                steps.hertz_of(number(spec, settings.frequency_key, steps.start as f64) as i64);
            set[settings.frequency.index()] = hertz.map_or(0.0, |hertz| steps.place_of(hertz));
            let decibels = number(spec, settings.gain_key, 0.0) / STEPS_A_DECIBEL as f64;
            set[settings.gain.index()] = place_of_decibels(decibels);
        }
        let mut eq = ShelfEq {
            low: Shelf::compiled(spec, &LOW, rate),
            high: Shelf::compiled(spec, &HIGH, rate),
            knobs: GlidingKnobs::standing(set, &TURNED, rate),
            rate,
            side: Side::Middle,
        };
        eq.set_shelves();
        eq
    }

    /// One sample through the low shelf, then the high.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        if self.knobs.is_gliding() {
            self.knobs.glide();
            self.set_shelves();
        }
        let low = self.low.process(input);
        self.high.process(low)
    }

    /// Move the gains and the frequencies by what the Mod Matrix moves them by, a share of their whole turn.
    pub fn move_knobs(&mut self, moved: &[f64; KNOB_COUNT]) {
        self.knobs.move_by(moved);
    }

    /// Go on from the Shelf EQ an edit replaces, gliding from where it stood.
    pub fn carry(&mut self, from: &ShelfEq) {
        self.low.carry(&from.low);
        self.high.carry(&from.high);
        self.knobs.carry(&from.knobs);
        self.set_shelves();
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        self.low.reset();
        self.high.reset();
    }

    /// Each shelf set from where its knobs stand.
    fn set_shelves(&mut self) {
        let low = self.level_of(&LOW);
        self.low.set(low, self.rate);
        let high = self.level_of(&HIGH);
        self.high.set(high, self.rate);
    }

    fn level_of(&self, settings: &ShelfSettings) -> ShelfLevel {
        let hertz = settings.steps.hertz_at(self.knobs.place(settings.frequency));
        ShelfLevel {
            decibels: decibels_at(self.knobs.place(settings.gain)),
            hertz: self.side.spread(hertz, CORNER_SPREAD),
        }
    }

    /// Play one side of a stereo sound, its corners spread from the page's as that side's parts are.
    pub fn place_on(&mut self, side: Side) {
        self.side = side;
        self.set_shelves();
    }
}
