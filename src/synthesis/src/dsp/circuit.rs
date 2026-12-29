// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The elements that a circuit is a list of, and the playing of such a list a sample at a time.
//!
//! An element knows only its own parts. What it needs of its neighbours is worked out along the list: the resistance of
//! what drives it, the capacitor that the sound comes through, and the capacitance of a grid after it.

use std::f64::consts::TAU;

use super::bass_drive::{LimitedGain, LowsAround, LowsReturn, LowsSplit};
use super::follower::CathodeFollower;
use super::one_pole::OnePoleHighpass;
use super::passive_network::{
    NetworkPart, PassiveNetwork, FIRST_INNER_NODE, GROUND, INPUT, OUTPUT,
};
use super::smoother::Smoother;
use super::tone_network::{NetworkParts, PotShares, ToneNetwork};
use super::tube_stage::{Coupling, GridSource, StageParts, TubeStage};
use super::{decibel_gain, DECIBEL_BASE, HALF, PERCENT, TWICE};

/// The controls that move an element, and how many there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CircuitControl {
    Gain,
    BassDrive,
    Bass,
    Middle,
    Treble,
    Master,
}
pub(crate) const CONTROLS: usize = 6;

/// Where each control is, from 0 to 100, by `CircuitControl`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct CircuitControls([f64; CONTROLS]);

impl CircuitControls {
    /// The values with one of them set.
    pub(crate) fn with(mut self, control: CircuitControl, value: f64) -> CircuitControls {
        self.0[control as usize] = value;
        self
    }

    /// Where a control is, from 0 to 1.
    fn share(&self, control: CircuitControl) -> f64 {
        self.0[control as usize] / PERCENT
    }
}

/// The two places of the preamp's supply that a stage may be fed from: the one before its last filter or the one after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SupplyNode {
    Near,
    Far,
}

/// The volts of the preamp's supply at its two places, as shares of what they are at rest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SupplyShares {
    pub(crate) near: f64,
    pub(crate) far: f64,
}

impl SupplyShares {
    #[cfg(test)]
    pub(crate) const AT_REST: SupplyShares = SupplyShares { near: 1.0, far: 1.0 };

    #[inline]
    fn at(&self, node: SupplyNode) -> f64 {
        match node {
            SupplyNode::Near => self.near,
            SupplyNode::Far => self.far,
        }
    }
}

/// A resistor with a capacitor across it, which lets the highs past.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BypassedResistor {
    pub(crate) ohms: f64,
    pub(crate) farads: f64,
}

/// A pot that takes a share of the sound: the control that moves it, its ohms, where from 0 to 1 the control has it fully
/// open, how many decades of its resistance the control spans up to there, the capacitor across its upper side, and the
/// resistor before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PotParts {
    pub(crate) control: CircuitControl,
    pub(crate) ohms: f64,
    pub(crate) open_at: f64,
    pub(crate) decades: f64,
    pub(crate) top_farads: f64,
    pub(crate) before: BypassedResistor,
}

/// The places of a control that a level is given at: its 0, 50 and 100.
const LEVEL_POINTS: usize = 3;

/// A part of a circuit's list, with its values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CircuitElement {
    /// Where Bass drive takes lows away, with the gain of the stages from there to where the lows are added again.
    TakeLows(LimitedGain),
    ReturnLows,
    /// A capacitor in the sound's way, and all the ohms that it then works into.
    LowCut {
        farads: f64,
        ohms: f64,
    },
    /// Two resistors that leave a share of the sound.
    Divider {
        upper: BypassedResistor,
        lower_ohms: f64,
    },
    Pot(PotParts),
    /// A level that a control moves, in decibels at its 0, 50 and 100.
    Level {
        control: CircuitControl,
        decibels: [f64; LEVEL_POINTS],
    },
    /// A gain that a control adds over a place of its from 0 to 1, evenly to some decibels at its end.
    Boost {
        control: CircuitControl,
        from: f64,
        decibels: f64,
    },
    Stage(StageParts, SupplyNode),
    /// A tube joined straight to the plate before it, whose grid conducts some volts over rest behind that plate's ohms.
    Follower {
        conducts_over: f64,
        plate_ohms: f64,
    },
    /// The network of Bass, Middle and Treble; the bass pot's share is its control's to a power.
    Network {
        parts: NetworkParts,
        bass_exponent: f64,
    },
}

/// The least share of a pot's ohms on either side of its wiper.
const LEAST_POT_SHARE: f64 = 0.001;
/// How long a level takes to reach a control's new place, in seconds.
const LEVEL_SECONDS: f64 = 0.002;
/// The ohms of what drives the first element.
const FIRST_SOURCE_OHMS: f64 = 1.0;
/// The nodes of a divider's network besides its input and output.
const AFTER_SOURCE: usize = FIRST_INNER_NODE;
const AFTER_RESISTOR: usize = FIRST_INNER_NODE + 1;

/// An element as it plays.
#[derive(Clone, Debug)]
enum PlayingElement {
    TakeLows(LowsAround),
    ReturnLows(LowsReturn),
    Filter(OnePoleHighpass),
    Resistors(PassiveNetwork),
    Level(Smoother),
    Stage(Box<TubeStage>, SupplyNode),
    Follower(CathodeFollower),
    Network(ToneNetwork),
}

/// The resistors and capacitors of a divider's network, with that of what drives it and that of the grid after it.
const DIVIDER_PARTS: usize = 7;

/// The two sides of a divider: the resistor before it, its upper side, its lower ohms, and the capacitance of the grid
/// that it drives.
struct DividerSides {
    before: BypassedResistor,
    upper: BypassedResistor,
    lower_ohms: f64,
    grid_farads: f64,
}

impl DividerSides {
    /// The divider's parts behind the ohms of what drives it.
    fn wired(&self, source_ohms: f64) -> [NetworkPart; DIVIDER_PARTS] {
        [
            NetworkPart::resistor(source_ohms, [INPUT, AFTER_SOURCE]),
            NetworkPart::resistor(self.before.ohms, [AFTER_SOURCE, AFTER_RESISTOR]),
            NetworkPart::capacitor(self.before.farads, [AFTER_SOURCE, AFTER_RESISTOR]),
            NetworkPart::resistor(self.upper.ohms, [AFTER_RESISTOR, OUTPUT]),
            NetworkPart::capacitor(self.upper.farads, [AFTER_RESISTOR, OUTPUT]),
            NetworkPart::resistor(self.lower_ohms, [OUTPUT, GROUND]),
            NetworkPart::capacitor(self.grid_farads, [OUTPUT, GROUND]),
        ]
    }

    /// The source that the divider is for what it drives.
    fn as_source(&self, source: &GridSource) -> GridSource {
        let above = source.ohms + self.before.ohms + self.upper.ohms;
        let share = self.lower_ohms / (above + self.lower_ohms);
        let coupling =
            source.coupling.map(|coupling| Coupling { share: coupling.share * share, ..coupling });
        GridSource { ohms: above * share, coupling }
    }
}

/// A resistor of so few ohms that it is none, where a network has a place for one.
const NO_RESISTOR: BypassedResistor = BypassedResistor { ohms: 1.0, farads: 0.0 };

/// A pot's two sides with its control at a place from 0 to 1.
fn pot_sides(parts: &PotParts, place: f64, grid_farads: f64) -> DividerSides {
    let opened = (place / parts.open_at).min(1.0);
    let share = DECIBEL_BASE.powf(-parts.decades * (1.0 - opened));
    let share = share.clamp(LEAST_POT_SHARE, 1.0 - LEAST_POT_SHARE);
    let upper = BypassedResistor { ohms: parts.ohms * (1.0 - share), farads: parts.top_farads };
    DividerSides { before: parts.before, upper, lower_ohms: parts.ohms * share, grid_farads }
}

/// The decibels of a level with its control at a place from 0 to 1, evenly between the three that it is given.
fn level_decibels(decibels: [f64; LEVEL_POINTS], place: f64) -> f64 {
    let [lowest, middle, highest] = decibels;
    if place < HALF {
        lowest + (middle - lowest) * place * TWICE
    } else {
        middle + (highest - middle) * (place - HALF) * TWICE
    }
}

/// The gain in decibels that a control at a place from 0 to 1 adds over the place that it adds one from.
fn boost_decibels(from: f64, decibels: f64, place: f64) -> f64 {
    decibels * ((place - from) / (1.0 - from)).max(0.0)
}

/// The shares of the network's pots with the controls at their values.
fn pot_shares(values: &CircuitControls, bass_exponent: f64) -> PotShares {
    PotShares {
        treble: values.share(CircuitControl::Treble),
        bass: values.share(CircuitControl::Bass).powf(bass_exponent),
        middle: values.share(CircuitControl::Middle),
    }
}

/// What is on either side of an element: what drives it, and the capacitance of the grid after it.
struct ElementNeighbors {
    source: GridSource,
    grid_farads: f64,
}

/// A list of elements as it plays at a rate.
#[derive(Clone, Debug)]
pub(crate) struct Circuit {
    elements: &'static [CircuitElement],
    playing: Vec<PlayingElement>,
    rate: f64,
}

impl Circuit {
    /// The circuit of a list with its controls at their values, at rest.
    pub(crate) fn new(
        elements: &'static [CircuitElement],
        values: &CircuitControls,
        rate: f64,
    ) -> Circuit {
        let direct = GridSource { ohms: FIRST_SOURCE_OHMS, coupling: None };
        let playing = elements.iter().map(|element| match element {
            CircuitElement::TakeLows(stages) => {
                PlayingElement::TakeLows(LowsAround::new(stages, rate))
            }
            CircuitElement::ReturnLows => PlayingElement::ReturnLows(LowsReturn::default()),
            CircuitElement::LowCut { farads, ohms } => {
                PlayingElement::Filter(OnePoleHighpass::new((TAU * farads * ohms).recip(), rate))
            }
            CircuitElement::Divider { .. } | CircuitElement::Pot(_) => {
                PlayingElement::Resistors(PassiveNetwork::default())
            }
            CircuitElement::Level { control, decibels } => {
                let level = decibel_gain(level_decibels(*decibels, values.share(*control)));
                PlayingElement::Level(Smoother::at(level, LEVEL_SECONDS, rate))
            }
            CircuitElement::Boost { control, from, decibels } => {
                let boost = boost_decibels(*from, *decibels, values.share(*control));
                PlayingElement::Level(Smoother::at(decibel_gain(boost), LEVEL_SECONDS, rate))
            }
            CircuitElement::Stage(parts, node) => {
                PlayingElement::Stage(Box::new(TubeStage::new(parts, &direct, rate)), *node)
            }
            CircuitElement::Follower { conducts_over, plate_ohms } => {
                PlayingElement::Follower(CathodeFollower::new(*conducts_over, *plate_ohms))
            }
            CircuitElement::Network { parts, bass_exponent } => PlayingElement::Network(
                ToneNetwork::new(parts, &pot_shares(values, *bass_exponent), rate),
            ),
        });
        let mut circuit = Circuit { elements, playing: playing.collect(), rate };
        circuit.set_controls(values);
        circuit.reset();
        circuit
    }

    /// Moves the controls. What the circuit stores stays.
    pub(crate) fn set_controls(&mut self, values: &CircuitControls) {
        let mut source = GridSource { ohms: FIRST_SOURCE_OHMS, coupling: None };
        for place in 0..self.elements.len() {
            let grid_farads = self.grid_farads_at(place + 1);
            source = self.set_element(place, values, &ElementNeighbors { source, grid_farads });
        }
    }

    /// The capacitance of the grid at a place in the list, where a stage is there or comes after a level or the taking
    /// of the lows there.
    fn grid_farads_at(&self, place: usize) -> f64 {
        match self.playing.get(place) {
            Some(PlayingElement::Stage(stage, _)) => stage.grid_farads(),
            Some(PlayingElement::Level(_) | PlayingElement::TakeLows(_)) => {
                self.grid_farads_at(place + 1)
            }
            _ => 0.0,
        }
    }

    /// Sets one element for the controls and for what is on either side of it, and returns the source that it is for the
    /// next.
    fn set_element(
        &mut self,
        place: usize,
        values: &CircuitControls,
        neighbors: &ElementNeighbors,
    ) -> GridSource {
        let ElementNeighbors { source, grid_farads } = neighbors;
        let grid_farads = *grid_farads;
        let unloaded = |ohms: f64| GridSource { ohms, coupling: None };
        match (&self.elements[place], &mut self.playing[place]) {
            (CircuitElement::TakeLows(_), PlayingElement::TakeLows(lows)) => {
                lows.set_drive(values.share(CircuitControl::BassDrive));
                *source
            }
            (CircuitElement::LowCut { farads, ohms }, _) => {
                let coupling = Coupling { farads: *farads, ohms: *ohms, share: 1.0 };
                GridSource { ohms: source.ohms, coupling: Some(coupling) }
            }
            (CircuitElement::Divider { upper, lower_ohms }, PlayingElement::Resistors(network)) => {
                let (upper, lower_ohms) = (*upper, *lower_ohms);
                let sides = DividerSides { before: NO_RESISTOR, upper, lower_ohms, grid_farads };
                network.set_parts(&sides.wired(source.ohms), self.rate);
                sides.as_source(source)
            }
            (CircuitElement::Pot(parts), PlayingElement::Resistors(network)) => {
                let sides = pot_sides(parts, values.share(parts.control), grid_farads);
                network.set_parts(&sides.wired(source.ohms), self.rate);
                sides.as_source(source)
            }
            (CircuitElement::Level { control, decibels }, PlayingElement::Level(level)) => {
                level.set_target(decibel_gain(level_decibels(*decibels, values.share(*control))));
                *source
            }
            (CircuitElement::Boost { control, from, decibels }, PlayingElement::Level(level)) => {
                let boost = boost_decibels(*from, *decibels, values.share(*control));
                level.set_target(decibel_gain(boost));
                *source
            }
            (CircuitElement::Stage(..), PlayingElement::Stage(stage, _)) => {
                stage.set_source(source);
                unloaded(stage.output_ohms())
            }
            (CircuitElement::Network { bass_exponent, .. }, PlayingElement::Network(network)) => {
                network.set_shares(&pot_shares(values, *bass_exponent), self.rate);
                unloaded(FIRST_SOURCE_OHMS)
            }
            _ => unloaded(FIRST_SOURCE_OHMS),
        }
    }

    /// One sample in volts through the list, with the preamp's supply as it is.
    #[inline]
    pub(crate) fn process(&mut self, volts: f64, supply: &SupplyShares) -> f64 {
        let (mut volts, mut split) = (volts, LowsSplit::default());
        for element in &mut self.playing {
            volts = match element {
                PlayingElement::TakeLows(lows) => {
                    split = lows.process(volts);
                    split.through
                }
                PlayingElement::ReturnLows(lows) => lows.process(volts, &split),
                PlayingElement::Filter(filter) => filter.process(volts),
                PlayingElement::Resistors(network) => network.process(volts),
                PlayingElement::Level(level) => volts * level.next_value(),
                PlayingElement::Stage(stage, node) => stage.process(volts, supply.at(*node)),
                PlayingElement::Follower(follower) => follower.process(volts),
                PlayingElement::Network(network) => network.process(volts),
            };
        }
        volts
    }

    /// One sample in volts through the network of the tone controls alone.
    pub(crate) fn process_tone_network(&mut self, volts: f64) -> f64 {
        self.playing.iter_mut().fold(volts, |volts, element| match element {
            PlayingElement::Network(network) => network.process(volts),
            _ => volts,
        })
    }

    /// Flushes states too small to hear, and clears each that is not a number.
    pub(crate) fn flush(&mut self) {
        for element in &mut self.playing {
            match element {
                PlayingElement::Resistors(network) => network.flush(),
                PlayingElement::Stage(stage, _) => stage.flush(),
                PlayingElement::Network(network) => network.flush(),
                PlayingElement::Follower(follower) => follower.flush(),
                PlayingElement::ReturnLows(lows) => lows.flush(),
                // A filter and the lows' way around flush themselves, and a level stores nothing of the sound.
                PlayingElement::Filter(_)
                | PlayingElement::Level(_)
                | PlayingElement::TakeLows(_) => {}
            }
        }
    }

    /// Goes on from the states of the circuit that an edit replaces, where it is of the same list.
    pub(crate) fn carry(&mut self, from: &Circuit) {
        if !std::ptr::eq(self.elements, from.elements) {
            return;
        }
        for (own, old) in self.playing.iter_mut().zip(&from.playing) {
            match (own, old) {
                (PlayingElement::TakeLows(own), PlayingElement::TakeLows(old)) => own.carry(old),
                (PlayingElement::ReturnLows(own), PlayingElement::ReturnLows(old)) => {
                    own.carry(old);
                }
                (PlayingElement::Filter(own), PlayingElement::Filter(old)) => own.carry(old),
                (PlayingElement::Resistors(own), PlayingElement::Resistors(old)) => own.carry(old),
                (PlayingElement::Level(own), PlayingElement::Level(old)) => own.carry(old),
                (PlayingElement::Stage(own, _), PlayingElement::Stage(old, _)) => own.carry(old),
                (PlayingElement::Network(own), PlayingElement::Network(old)) => own.carry(old),
                (PlayingElement::Follower(own), PlayingElement::Follower(old)) => own.carry(old),
                _ => {}
            }
        }
    }

    /// Back to rest: nothing stored.
    pub(crate) fn reset(&mut self) {
        for element in &mut self.playing {
            match element {
                PlayingElement::TakeLows(lows) => lows.reset(),
                PlayingElement::Filter(filter) => filter.reset(),
                PlayingElement::Resistors(network) => network.reset(),
                PlayingElement::Stage(stage, _) => stage.reset(),
                PlayingElement::Network(network) => network.reset(),
                PlayingElement::Follower(follower) => follower.reset(),
                PlayingElement::ReturnLows(lows) => lows.reset(),
                PlayingElement::Level(_) => {}
            }
        }
    }

    /// The list's stages, first to last.
    #[cfg(test)]
    pub(crate) fn stages(&self) -> Vec<&TubeStage> {
        self.playing
            .iter()
            .filter_map(|element| match element {
                PlayingElement::Stage(stage, _) => Some(stage.as_ref()),
                _ => None,
            })
            .collect()
    }
}
