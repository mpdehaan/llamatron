// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a model's preamp does with a steady tone, read between its stages: how far each grid is driven, how long a stage
//! is at its limits, what harmonics are added and what comes out.

use std::f64::consts::TAU;

use crate::dsp::circuit::{Circuit, CircuitControl, CircuitControls, CircuitElement, SupplyShares};
use crate::dsp::tube_stage::StageState;
use crate::dsp::{PERCENT, TWICE};

/// The rate that the preamp plays at: eight times 48 kHz.
const RATE: f64 = 384_000.0;
/// The tone's frequency in hertz, how long it plays and its last part that is read, in seconds.
const TONE_HERTZ: f64 = 220.0;
const PLAYED_SECONDS: f64 = 0.5;
const READ_SECONDS: f64 = 0.1;
/// How many harmonics are read, the fundamental the first.
const FUNDAMENTAL: usize = 1;
const HARMONICS: usize = 12;
/// What the tone network leaves of the mid band, as the design's table has it, so that the volts out can be compared.
const NETWORK_SHARE: f64 = 0.35;

/// The tone at some volts, its root mean square.
fn tone(volts: f64) -> Vec<f64> {
    let turn = |place: usize| TAU * TONE_HERTZ * place as f64 / RATE;
    let places = 0..(PLAYED_SECONDS * RATE) as usize;
    places.map(|place| volts * TWICE.sqrt() * turn(place).sin()).collect()
}

/// The level of some samples around their mean.
fn root_mean_square(samples: &[f64]) -> f64 {
    let count = samples.len() as f64;
    let mean = samples.iter().sum::<f64>() / count;
    let squares = samples.iter().map(|sample| (sample - mean) * (sample - mean));
    (squares.sum::<f64>() / count).sqrt()
}

/// The harmonics over the fundamental, as a share of the fundamental, of samples of whole cycles of a tone at a rate.
pub(crate) fn harmonics_share(samples: &[f64], hertz: f64, rate: f64) -> f64 {
    let level = |harmonic: usize| -> f64 {
        let turn = TAU * hertz * harmonic as f64 / rate;
        let (sine, cosine) =
            samples.iter().enumerate().fold((0.0, 0.0), |sums, (place, sample)| {
                let (sine, cosine) = (turn * place as f64).sin_cos();
                (sums.0 + sample * sine, sums.1 + sample * cosine)
            });
        sine.hypot(cosine)
    };
    let over = (FUNDAMENTAL + 1..=HARMONICS).map(level).fold(0.0, f64::hypot);
    over / level(FUNDAMENTAL)
}

/// What one stage did over the whole tone.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StageReading {
    /// How far the grid was driven either way from rest, in volts, and how far its rest has moved at the end.
    pub(crate) lowest: f64,
    pub(crate) highest: f64,
    pub(crate) rest_moved: f64,
    /// The shares of the time that the grid conducted, and that the tube was shut.
    pub(crate) conducting: f64,
    pub(crate) shut: f64,
}

impl StageReading {
    /// The share of the time that the stage was at either limit.
    pub(crate) fn at_a_limit(&self) -> f64 {
        self.conducting + self.shut
    }
}

/// What the preamp did with a tone: each stage, and what came out of the last one before the tone network.
#[derive(Clone, Debug)]
pub(crate) struct PreampReading {
    pub(crate) stages: Vec<StageReading>,
    /// The harmonics over the fundamental, as a share of it, and the level in volts, as the design's table gives it.
    pub(crate) harmonics: f64,
    pub(crate) volts: f64,
}

/// The preamp as far as its tone network, and before each stage the elements that lead to it.
struct OpenedPreamp {
    whole: Circuit,
    before: Vec<Circuit>,
}

impl OpenedPreamp {
    fn new(elements: &'static [CircuitElement], gain: f64) -> OpenedPreamp {
        let values = CircuitControls::default()
            .with(CircuitControl::Gain, gain)
            .with(CircuitControl::BassDrive, PERCENT);
        let network = |element: &CircuitElement| matches!(element, CircuitElement::Network { .. });
        let end = elements.iter().position(network).unwrap_or(elements.len());
        let is_stage = |place: &usize| matches!(elements[*place], CircuitElement::Stage(..));
        let part = |end: usize| Circuit::new(&elements[..end], &values, RATE);
        OpenedPreamp { whole: part(end), before: (0..end).filter(is_stage).map(part).collect() }
    }
}

/// What a model's preamp does with a tone at some volts and a place of Gain, from 0 to 100, its supply at rest and all
/// of the lows through its stages.
pub(crate) fn preamp_reading(
    elements: &'static [CircuitElement],
    volts: f64,
    gain: f64,
) -> PreampReading {
    let mut preamp = OpenedPreamp::new(elements, gain);
    let samples = tone(volts);
    let share = (samples.len() as f64).recip();
    let mut stages = vec![StageReading::default(); preamp.before.len()];
    let mut out = Vec::with_capacity(samples.len());
    for sample in samples {
        let rest = SupplyShares::AT_REST;
        let volts = preamp.whole.process(sample, &rest);
        out.push(volts);
        let played = preamp.whole.stages();
        for ((reading, before), stage) in stages.iter_mut().zip(&mut preamp.before).zip(played) {
            let grid = before.process(sample, &rest) + stage.rest_moved();
            reading.lowest = reading.lowest.min(grid);
            reading.highest = reading.highest.max(grid);
            reading.rest_moved = stage.rest_moved();
            match stage.state() {
                StageState::Conducting => reading.conducting += share,
                StageState::Shut => reading.shut += share,
                StageState::Working => {}
            }
        }
    }
    let read = &out[out.len() - (READ_SECONDS * RATE) as usize..];
    PreampReading {
        stages,
        harmonics: harmonics_share(read, TONE_HERTZ, RATE),
        volts: root_mean_square(read) * NETWORK_SHARE,
    }
}

/// The harmonics that are heard in the whole effect: those of what it makes of a tone at the sample rate, a tenth of a
/// second after half a second.
pub(crate) fn effect_harmonics(mut process: impl FnMut(f64) -> f64, level: f64, rate: f64) -> f64 {
    let turn = TAU * TONE_HERTZ / rate;
    let tone = |place: usize| level * (turn * place as f64).sin();
    let whole: Vec<f64> =
        (0..(PLAYED_SECONDS * rate) as usize).map(|place| process(tone(place))).collect();
    let read = &whole[whole.len() - (READ_SECONDS * rate) as usize..];
    harmonics_share(read, TONE_HERTZ, rate)
}
