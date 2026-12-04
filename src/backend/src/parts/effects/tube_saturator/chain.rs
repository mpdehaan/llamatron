// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The chain of Tube Saturator: a transformer, a pentode with another tube mixed into it, a triode and a transformer, on
//! a supply that sags on loud passages.

use super::circuits::{StageCircuit, ALTERNATE, PARALLEL, PENTODE, TRIODE};
use super::iron::Iron;
use super::supply::SharedSupply;
use crate::dsp::tube::stage::Stage;
use crate::dsp::{Biquad, BUTTERWORTH_Q, HALF};

/// The volts that full scale reaches a grid with, at an amount of 0 and of 1.
const LEAST_VOLTS: f64 = 0.15;
const MOST_VOLTS: f64 = 6.0;
/// The triode's grid takes more volts than the pentode's before it works as hard.
const TRIODE_REACH: f64 = 4.5;
const PARALLEL_VOLTS: f64 = 8.0;
const MOST_PARALLEL: f64 = 1.5;
const LOW_HERTZ: f64 = 250.0;
const HIGH_HERTZ: f64 = 2_500.0;
const TOP_HERTZ: f64 = 28_000.0;
const MOST_TOP_QUALITY: f64 = 1.3;

#[derive(Clone, Copy)]
pub(super) enum Tone {
    Low,
    Flat,
    High,
}

/// What the page's amounts are, from 0 to 1.
#[derive(Clone, Copy)]
pub(super) struct Amounts {
    pub(super) pentode: f64,
    pub(super) triode: f64,
    pub(super) iron: f64,
    /// None while Saturation is off.
    pub(super) parallel: Option<Parallel>,
}

#[derive(Clone, Copy)]
pub(super) struct Parallel {
    pub(super) amount: f64,
    pub(super) tone: Tone,
    pub(super) tube: ParallelTube,
}

#[derive(Clone, Copy)]
pub(super) enum ParallelTube {
    Usual,
    Alternate,
}

pub(super) struct Chain {
    input: Iron,
    supply: SharedSupply,
    parallel: Option<ParallelStage>,
    pentode: Pushed,
    triode: Pushed,
    output: Iron,
    /// The output transformer's leakage against its windings' capacitance: flat at no Iron, lifting the top of the band
    /// before it falls at all of it.
    top: Biquad,
}

/// A stage pushed by some volts, its output scaled so that a small sound comes out as it went in.
struct Pushed {
    stage: Stage,
    volts: f64,
    level: f64,
}

struct ParallelStage {
    pushed: Pushed,
    tone: Option<Biquad>,
    amount: f64,
}

impl Pushed {
    fn new(circuit: &'static StageCircuit, volts: f64, rate: f64) -> Pushed {
        let stage = circuit.stage(rate);
        let level = 1.0 / (volts * stage.small_gain());
        Pushed {
            stage,
            volts,
            level,
        }
    }

    #[inline]
    fn process(&mut self, input: f64) -> f64 {
        self.stage.process(input * self.volts) * self.level
    }
}

fn volts(amount: f64) -> f64 {
    LEAST_VOLTS * (MOST_VOLTS / LEAST_VOLTS).powf(amount)
}

impl Chain {
    pub(super) fn new(amounts: &Amounts, rate: f64) -> Chain {
        Chain {
            input: Iron::new(amounts.iron, rate),
            supply: SharedSupply::new(HALF * (amounts.pentode + amounts.triode), rate),
            parallel: amounts.parallel.map(|each| ParallelStage::new(each, rate)),
            pentode: Pushed::new(&PENTODE, volts(amounts.pentode), rate),
            triode: Pushed::new(&TRIODE, volts(amounts.triode) * TRIODE_REACH, rate),
            output: Iron::new(amounts.iron, rate),
            top: Biquad::low_pass(
                TOP_HERTZ,
                BUTTERWORTH_Q + (MOST_TOP_QUALITY - BUTTERWORTH_Q) * amounts.iron,
                rate,
            ),
        }
    }

    pub(super) fn reset(&mut self) {
        self.input.reset();
        self.supply.reset();
        if let Some(parallel) = self.parallel.as_mut() {
            parallel.reset();
        }
        self.pentode.stage.reset();
        self.triode.stage.reset();
        self.output.reset();
        self.top.reset();
    }

    #[inline]
    pub(super) fn process(&mut self, sample: f64) -> f64 {
        let felt = self.input.process(sample);
        let mixed = match self.parallel.as_mut() {
            Some(parallel) => felt + parallel.process(felt),
            None => felt,
        };
        let sagged = self.pentode.process(mixed) * self.supply.gain();
        let pushed = self.triode.process(sagged);
        let out = self.top.process(self.output.process(pushed));
        self.supply.draw(out);
        out
    }
}

impl ParallelStage {
    fn new(parallel: Parallel, rate: f64) -> ParallelStage {
        let circuit = match parallel.tube {
            ParallelTube::Usual => &PARALLEL,
            ParallelTube::Alternate => &ALTERNATE,
        };
        ParallelStage {
            pushed: Pushed::new(circuit, PARALLEL_VOLTS, rate),
            tone: match parallel.tone {
                Tone::Low => Some(Biquad::low_pass(LOW_HERTZ, BUTTERWORTH_Q, rate)),
                Tone::Flat => None,
                Tone::High => Some(Biquad::high_pass(HIGH_HERTZ, BUTTERWORTH_Q, rate)),
            },
            amount: parallel.amount * MOST_PARALLEL,
        }
    }

    fn reset(&mut self) {
        self.pushed.stage.reset();
        if let Some(tone) = self.tone.as_mut() {
            tone.reset();
        }
    }

    #[inline]
    fn process(&mut self, sample: f64) -> f64 {
        let toned = match self.tone.as_mut() {
            Some(tone) => tone.process(sample),
            None => sample,
        };
        self.pushed.process(toned) * self.amount
    }
}
