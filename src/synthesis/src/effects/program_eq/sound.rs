// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Program EQ's sound: its knobs gliding to where they are set and moved, turned into the passive network's
//! resistances through the pots' tapers, the network, the make-up gain that brings a flat setting back to the level it
//! came in at, and a gentle color that bends a loud sound a little, more on one side than the other.

use std::f64::consts::{PI, TAU};

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kinds::step::ListedNumber;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;

use super::network::{EqComponents, Network, LOAD_BOTTOM_OHMS, LOAD_TOP_OHMS};
use super::settings::ProgramEqEffect;
use super::steps::{low_capacitor_at, HIGH_STEPS, LOW_STEPS, SHELF_STEPS};
use super::{BANDWIDTH, HIGH_ATTEN, HIGH_BOOST, HIGH_FREQ, LOW_ATTEN, LOW_BOOST, LOW_FREQ, SHELF};
use crate::dsp::one_pole::OnePoleHighpass;
use crate::dsp::oversample::Halfband;
use crate::dsp::{DECIBEL_BASE, HIGHEST_SHARE, PERCENT};
use crate::effects::frequency_steps::FrequencySteps;
use crate::effects::knobs::{GlidingKnobs, Knob, KNOB_COUNT};
use crate::effects::sides::Side;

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
/// An audio taper's span: it rises from 0 to 1 as 10 to the power of twice the turn.
const AUDIO_TAPER_SPAN: f64 = 100.0;
/// The color's push into its curve, and its curve's offset, which bends one side more than the other; tanh of the
/// offset, worked out for the curve.
const COLOR_PUSH: f64 = 0.35;
const COLOR_OFFSET: f64 = 0.2;
const TANH_OF_COLOR_OFFSET: f64 = 0.197_375_320_224_904;
/// Where the high-pass after the color takes out the offset its bend leaves, in hertz.
const COLOR_DC_HERTZ: f64 = 3.0;
/// How far the two sides of a stereo sound differ, as two halves of a real stereo unit do by their parts' tolerances:
/// every pot, capacitor and inductor by 2%, and the make-up stage's gain by 0.3 dB.
const PART_SPREAD: f64 = 0.02;
const MAKE_UP_SPREAD_DECIBELS: f64 = 0.3;

/// One of the knobs the Program EQ turns: which of the Mod Matrix's knobs it is, and its setting's percent in the
/// object.
struct EqKnob {
    knob: Knob,
    percent: &'static SettingDeclaration<WholeKind>,
}

const EQ_KNOBS: [EqKnob; 5] = [
    EqKnob { knob: Knob::LowBoost, percent: &LOW_BOOST },
    EqKnob { knob: Knob::LowAtten, percent: &LOW_ATTEN },
    EqKnob { knob: Knob::HighBoost, percent: &HIGH_BOOST },
    EqKnob { knob: Knob::Bandwidth, percent: &BANDWIDTH },
    EqKnob { knob: Knob::HighAtten, percent: &HIGH_ATTEN },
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
    (((1.0 - share) * ohms).max(LEAST_OHMS), (share * ohms).max(LEAST_OHMS))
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

/// One of the Program EQ's frequencies: which of the Mod Matrix's knobs sweeps it, its setting's hertz in the object,
/// and its steps.
struct EqFrequency {
    knob: Knob,
    hertz: &'static SettingDeclaration<ListedNumber>,
    steps: FrequencySteps,
}

const EQ_FREQUENCIES: [EqFrequency; 3] = [
    EqFrequency { knob: Knob::LowFreq, hertz: &LOW_FREQ, steps: LOW_STEPS },
    EqFrequency { knob: Knob::HighFreq, hertz: &HIGH_FREQ, steps: HIGH_STEPS },
    EqFrequency { knob: Knob::Shelf, hertz: &SHELF, steps: SHELF_STEPS },
];

/// Every knob the Program EQ turns, which the Mod Matrix moves.
const TURNED: [Knob; 8] = [
    Knob::LowFreq,
    Knob::LowBoost,
    Knob::LowAtten,
    Knob::HighFreq,
    Knob::HighBoost,
    Knob::Bandwidth,
    Knob::HighAtten,
    Knob::Shelf,
];

/// The Program EQ: its network, its knobs and frequencies gliding, and its color.
pub(crate) struct ProgramEq {
    network: Network,
    rate: f64,
    /// Every knob's place, its frequencies' among their steps evenly in pitch.
    knobs: GlidingKnobs,
    make_up: f64,
    color: Halfband,
    color_dc: OnePoleHighpass,
    side: Side,
}

impl ProgramEq {
    /// The Program EQ from its object, at a sample rate: its knobs from 0 to 1 and its frequency steps.
    pub(crate) fn compiled(effect: &ProgramEqEffect, rate: f64) -> ProgramEq {
        let mut set = [0.0; KNOB_COUNT];
        for each in &EQ_KNOBS {
            set[each.knob.index()] = (effect.get(each.percent) as f64 / PERCENT).clamp(0.0, 1.0);
        }
        for each in &EQ_FREQUENCIES {
            let hertz = each.steps.hertz_of(effect.get(each.hertz));
            set[each.knob.index()] = hertz.map_or(0.0, |hertz| each.steps.place_of(hertz));
        }
        let mut eq = ProgramEq {
            network: Network::default(),
            rate,
            knobs: GlidingKnobs::standing(set, &TURNED, rate),
            make_up: make_up_gain(),
            color: Halfband::default(),
            color_dc: OnePoleHighpass::new(COLOR_DC_HERTZ, rate),
            side: Side::Middle,
        };
        eq.set_network();
        eq
    }

    /// One sample through the network and the color.
    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        if self.knobs.is_gliding() {
            self.knobs.glide();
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
    pub(crate) fn move_knobs(&mut self, moved: &[f64; KNOB_COUNT]) {
        self.knobs.move_by(moved);
    }

    /// Go on from the Program EQ an edit replaces: its network's memory, and its knobs and frequencies gliding from
    /// where they stood to where this one sets them.
    pub(crate) fn carry(&mut self, from: &ProgramEq) {
        self.network = from.network;
        self.knobs.carry(&from.knobs);
        self.color = from.color;
        self.color_dc = from.color_dc;
        self.set_network();
    }

    /// Play one side of a stereo sound, its network's parts and its make-up gain spread from the page's as that side's
    /// parts are.
    pub(crate) fn place_on(&mut self, side: Side) {
        self.side = side;
        self.make_up = make_up_gain() * side.spread_level(MAKE_UP_SPREAD_DECIBELS);
        self.set_network();
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.network.reset();
        self.color = Halfband::default();
        self.color_dc.reset();
    }

    fn knob(&self, knob: Knob) -> f64 {
        self.knobs.place(knob)
    }

    /// The hertz one of its frequencies stands at, swept evenly in pitch across its steps.
    fn hertz_of(&self, knob: Knob, steps: &FrequencySteps) -> f64 {
        steps.hertz_at(self.knob(knob))
    }

    /// Set the network's parts from where the knobs and frequencies stand.
    fn set_network(&mut self) {
        let circuit = self.circuit();
        self.network.set(&circuit, self.rate);
    }

    /// One of the network's parts as this side's unit has it: spread from its value by the parts' tolerance.
    fn part(&self, value: f64) -> f64 {
        self.side.spread(value, PART_SPREAD)
    }

    /// The network's parts from where the knobs and frequencies stand, as this side's unit has them.
    fn circuit(&self) -> EqComponents {
        let boost_turn = high_taper(self.knob(Knob::HighBoost));
        let (boost_top, boost_bottom) = divided(boost_turn, self.part(HIGH_BOOST_OHMS));
        let cut_turn = high_taper(self.knob(Knob::HighAtten));
        let (cut_top, cut_bottom) = divided(cut_turn, self.part(HIGH_CUT_OHMS));
        let low_boost_capacitor =
            self.part(low_capacitor_at(self.hertz_of(Knob::LowFreq, &LOW_STEPS)));
        let tank_hertz = prewarped(self.hertz_of(Knob::HighFreq, &HIGH_STEPS), self.rate);
        let tank_impedance = TANK_L_OVER_C.sqrt();
        let shelf_hertz = prewarped(self.hertz_of(Knob::Shelf, &SHELF_STEPS), self.rate);
        let bandwidth = BANDWIDTH_FIXED_OHMS + self.knob(Knob::Bandwidth) * BANDWIDTH_OHMS;
        let low_cut = audio_taper(self.knob(Knob::LowAtten)) * self.part(LOW_CUT_OHMS);
        let low_boost = audio_taper(self.knob(Knob::LowBoost)) * self.part(LOW_BOOST_OHMS);
        EqComponents {
            boost_top,
            boost_bottom,
            bandwidth: self.part(bandwidth),
            tank_capacitor: self.part(1.0 / (TAU * tank_hertz * tank_impedance)),
            tank_inductor: self.part(tank_impedance / (TAU * tank_hertz)),
            cut_top,
            cut_bottom,
            shelf_capacitor: self.part(SHELF_FARAD_HERTZ / shelf_hertz),
            low_cut: low_cut.max(LEAST_OHMS),
            low_cut_capacitor: low_boost_capacitor * LOW_CUT_CAPACITOR_SHARE,
            low_boost: low_boost.max(LEAST_OHMS),
            low_boost_capacitor,
        }
    }
}

/// The color's slope through nothing, by which its output is divided so that a quiet sound passes at its own level.
fn color_slope() -> f64 {
    COLOR_PUSH * (1.0 - TANH_OF_COLOR_OFFSET * TANH_OF_COLOR_OFFSET)
}
