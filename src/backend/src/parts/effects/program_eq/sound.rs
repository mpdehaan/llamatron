// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ's sound: its knobs gliding to where they are set and moved, turned into the passive network's
//! resistances through the pots' tapers, the network, the make-up gain that brings a flat setting back to the level it
//! came in at, and a gentle color that bends a loud sound a little, more on one side than the other.

use std::f64::consts::{PI, TAU};

use rmpv::Value;

use super::names;
use super::network::{Circuit, Network, LOAD_BOTTOM_OHMS, LOAD_TOP_OHMS};
use super::steps::{self, HIGH_START, HIGH_STEPS, SHELF_START, SHELF_STEPS};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::oversample::Halfband;
use crate::dsp::smoother::Smoother;
use crate::dsp::{DECIBEL_BASE, HIGHEST_SHARE};
use crate::parts::effects::knobs::{Knob, KNOB_COUNT};
use crate::protocol::values::{number, word};

/// The pots' full resistances, in ohms: the high boost's divider, the high cut's divider, the low boost's and the low
/// cut's variable resistors; and the bandwidth's fixed and variable parts.
const HIGH_BOOST_OHMS: f64 = 12_000.0;
const HIGH_CUT_OHMS: f64 = 1_000.0;
const LOW_BOOST_OHMS: f64 = 8_200.0;
const LOW_CUT_OHMS: f64 = 110_000.0;
const BANDWIDTH_FIXED_OHMS: f64 = 390.0;
const BANDWIDTH_OHMS: f64 = 3_900.0;
/// The least any leg of a pot is, in ohms, so that no part of the network is a dead short.
const LEAST_OHMS: f64 = 1.0;
/// The low cut's capacitor as a share of the low boost's.
const LOW_CUT_CAPACITOR_SHARE: f64 = 1.0 / 30.0;
/// The tank's inductance over its capacitance, in ohms squared, which keeps its impedance as its frequency steps.
const TANK_L_OVER_C: f64 = 12e6;
/// The shelf's capacitance times its step's hertz, in farad-hertz: 270 nF at 5 kHz.
const SHELF_FARAD_HERTZ: f64 = 1.35e-3;
/// How long a knob or a frequency takes to glide to a new place, in seconds.
const GLIDE_SECONDS: f64 = 0.01;
/// An audio taper's span: it rises from 0 to 1 as 10 to the power of twice the turn.
const AUDIO_TAPER_SPAN: f64 = 100.0;
/// The color's push into its curve, and its curve's offset, which bends one side more than the other; tanh of the
/// offset, worked out for the curve.
const COLOR_PUSH: f64 = 0.35;
const COLOR_OFFSET: f64 = 0.2;
const TANH_OF_COLOR_OFFSET: f64 = 0.197_375_320_224_904;
/// Where the high-pass after the color takes out the offset its bend leaves, in hertz.
const COLOR_DC_HERTZ: f64 = 3.0;

/// One of the knobs the Program EQ turns: which of the Mod Matrix's knobs it is, its key in the spec, and the place
/// from 0 to 1 it starts on.
struct EqKnob {
    knob: Knob,
    key: &'static str,
    start: f64,
}

const EQ_KNOBS: [EqKnob; 5] = [
    EqKnob {
        knob: Knob::LowBoost,
        key: names::LOW_BOOST,
        start: 0.0,
    },
    EqKnob {
        knob: Knob::LowAtten,
        key: names::LOW_ATTEN,
        start: 0.0,
    },
    EqKnob {
        knob: Knob::HighBoost,
        key: names::HIGH_BOOST,
        start: 0.0,
    },
    EqKnob {
        knob: Knob::Bandwidth,
        key: names::BANDWIDTH,
        start: super::BANDWIDTH_START,
    },
    EqKnob {
        knob: Knob::HighAtten,
        key: names::HIGH_ATTEN,
        start: 0.0,
    },
];

/// The color's curve: a tanh offset so that it bends one side more, moved back to pass through nothing, and scaled so
/// that a quiet sound passes at its own level.
fn colored(x: f64) -> f64 {
    ((x * COLOR_PUSH + COLOR_OFFSET).tanh() - TANH_OF_COLOR_OFFSET) / color_slope()
}

/// An audio pot's share of its resistance at a turn from 0 to 1, rising slowly and then fast.
fn audio_taper(turn: f64) -> f64 {
    (DECIBEL_BASE.powf(2.0 * turn) - 1.0) / (AUDIO_TAPER_SPAN - 1.0)
}

/// The high section's pots' share of their resistance at a turn from 0 to 1, its square root: measured through the
/// network, it spreads the high boost's and the high cut's decibels about evenly over the turn, where an audio taper
/// leaves the boost's first half silent and a reverse one spends half the cut in the first tenth.
fn high_taper(turn: f64) -> f64 {
    turn.sqrt()
}

/// A pot's two legs, the upper and the lower, at a share of its resistance in the lower.
fn divided(share: f64, ohms: f64) -> (f64, f64) {
    (
        ((1.0 - share) * ohms).max(LEAST_OHMS),
        (share * ohms).max(LEAST_OHMS),
    )
}

/// The analog frequency the bilinear rule turns into a frequency, so that a part tuned to it lands where it is meant
/// to; held under the top of the band.
fn prewarped(hertz: f64, rate: f64) -> f64 {
    let held = hertz.min(HIGHEST_SHARE * rate);
    rate / PI * (PI * held / rate).tan()
}

/// The make-up gain: what the network passes with every knob at 0, its high boost's pot in its upper leg and its high
/// cut's in its upper leg, turned back up to the level that came in.
fn make_up_gain() -> f64 {
    let load = LOAD_TOP_OHMS + LOAD_BOTTOM_OHMS;
    let middle = HIGH_CUT_OHMS * load / (HIGH_CUT_OHMS + load);
    let passed = middle / (HIGH_BOOST_OHMS + middle) * LOAD_BOTTOM_OHMS / load;
    1.0 / passed
}

/// The Program EQ: its network, its knobs and frequencies gliding, and its color.
pub struct ProgramEq {
    network: Network,
    rate: f64,
    /// Each knob's place as set, by its place among the Mod Matrix's knobs.
    set: [f64; KNOB_COUNT],
    knobs: [Smoother; KNOB_COUNT],
    /// The low boost's capacitance and the high and shelf frequencies, each as its natural log, so that a step glides
    /// evenly in pitch.
    low_capacitor: Smoother,
    high_hertz: Smoother,
    shelf_hertz: Smoother,
    make_up: f64,
    color: Halfband,
    color_dc: OnePoleHighpass,
}

impl ProgramEq {
    /// The Program EQ from its spec, at a sample rate: its knobs from 0 to 1 and its frequency steps.
    pub fn compiled(spec: &Value, rate: f64) -> ProgramEq {
        let mut set = [0.0; KNOB_COUNT];
        for each in &EQ_KNOBS {
            set[each.knob.index()] = number(spec, each.key, each.start).clamp(0.0, 1.0);
        }
        let low = steps::low_step(word(spec, names::LOW_FREQ, steps::LOW_START));
        let high = steps::hertz_of(
            &HIGH_STEPS,
            word(spec, names::HIGH_FREQ, HIGH_START),
            HIGH_START,
        );
        let shelf = steps::hertz_of(
            &SHELF_STEPS,
            word(spec, names::SHELF, SHELF_START),
            SHELF_START,
        );
        let mut eq = ProgramEq {
            network: Network::default(),
            rate,
            set,
            knobs: set.map(|place| Smoother::at(place, GLIDE_SECONDS, rate)),
            low_capacitor: Smoother::at(low.capacitor.ln(), GLIDE_SECONDS, rate),
            high_hertz: Smoother::at(high.ln(), GLIDE_SECONDS, rate),
            shelf_hertz: Smoother::at(shelf.ln(), GLIDE_SECONDS, rate),
            make_up: make_up_gain(),
            color: Halfband::default(),
            color_dc: OnePoleHighpass::new(COLOR_DC_HERTZ, rate),
        };
        eq.set_network();
        eq
    }

    /// One sample through the network and the color.
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        if self.is_gliding() {
            self.glide();
            self.set_network();
        }
        let passed = self.network.process(input) * self.make_up;
        // The curve runs at twice the rate, so that its harmonics are filtered away rather than folded down; averaging it
        // by its antiderivative instead would dull the top octave by as much as 6 dB at 16 kHz.
        let (first, second) = self.color.up(passed);
        let bent = self.color.down(colored(first), colored(second));
        self.color_dc.process(bent)
    }

    /// Move each knob by what the Mod Matrix moves it by, a share of its whole turn, from where it is set.
    pub fn move_knobs(&mut self, moved: &[f64; KNOB_COUNT]) {
        for each in &EQ_KNOBS {
            let index = each.knob.index();
            let target = (self.set[index] + moved[index]).clamp(0.0, 1.0);
            self.knobs[index].set_target(target);
        }
    }

    /// Go on from the Program EQ an edit replaces: its network's memory, and its knobs and frequencies gliding from
    /// where they stood to where this one sets them.
    pub fn carry(&mut self, from: &ProgramEq) {
        self.network = from.network;
        for (knob, old) in self.knobs.iter_mut().zip(&from.knobs) {
            knob.carry(old);
        }
        self.low_capacitor.carry(&from.low_capacitor);
        self.high_hertz.carry(&from.high_hertz);
        self.shelf_hertz.carry(&from.shelf_hertz);
        self.color = from.color;
        self.color_dc = from.color_dc;
        self.set_network();
    }

    /// Back to rest.
    pub fn reset(&mut self) {
        self.network.reset();
        self.color = Halfband::default();
        self.color_dc.reset();
    }

    fn is_gliding(&self) -> bool {
        self.knobs.iter().any(Smoother::is_moving)
            || self.low_capacitor.is_moving()
            || self.high_hertz.is_moving()
            || self.shelf_hertz.is_moving()
    }

    fn glide(&mut self) {
        for knob in &mut self.knobs {
            knob.advance();
        }
        self.low_capacitor.advance();
        self.high_hertz.advance();
        self.shelf_hertz.advance();
    }

    fn knob(&self, knob: Knob) -> f64 {
        self.knobs[knob.index()].value()
    }

    /// Set the network's parts from where the knobs and frequencies stand.
    fn set_network(&mut self) {
        let circuit = self.circuit();
        self.network.set(&circuit, self.rate);
    }

    /// The network's parts from where the knobs and frequencies stand.
    fn circuit(&self) -> Circuit {
        let (boost_top, boost_bottom) =
            divided(high_taper(self.knob(Knob::HighBoost)), HIGH_BOOST_OHMS);
        let (cut_top, cut_bottom) = divided(high_taper(self.knob(Knob::HighAtten)), HIGH_CUT_OHMS);
        let low_boost_capacitor = self.low_capacitor.value().exp();
        let tank_hertz = prewarped(self.high_hertz.value().exp(), self.rate);
        let tank_impedance = TANK_L_OVER_C.sqrt();
        let shelf_hertz = prewarped(self.shelf_hertz.value().exp(), self.rate);
        Circuit {
            boost_top,
            boost_bottom,
            bandwidth: BANDWIDTH_FIXED_OHMS + self.knob(Knob::Bandwidth) * BANDWIDTH_OHMS,
            tank_capacitor: 1.0 / (TAU * tank_hertz * tank_impedance),
            tank_inductor: tank_impedance / (TAU * tank_hertz),
            cut_top,
            cut_bottom,
            shelf_capacitor: SHELF_FARAD_HERTZ / shelf_hertz,
            low_cut: (audio_taper(self.knob(Knob::LowAtten)) * LOW_CUT_OHMS).max(LEAST_OHMS),
            low_cut_capacitor: low_boost_capacitor * LOW_CUT_CAPACITOR_SHARE,
            low_boost: (audio_taper(self.knob(Knob::LowBoost)) * LOW_BOOST_OHMS).max(LEAST_OHMS),
            low_boost_capacitor,
        }
    }
}

/// The color's slope through nothing, by which its output is divided so that a quiet sound passes at its own level.
fn color_slope() -> f64 {
    COLOR_PUSH * (1.0 - TANH_OF_COLOR_OFFSET * TANH_OF_COLOR_OFFSET)
}
