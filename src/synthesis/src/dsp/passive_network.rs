// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A network of resistors, capacitors and inductors between one input and one output, played a sample at a time.
//!
//! Each capacitor and each inductor is a conductance beside a source of current that stores its last sample: the
//! trapezoidal rule, which is the bilinear transform of each part. The network's nodes are then solved once, when its
//! parts are set, and a sample costs one small matrix. Any wiring can be solved, a bridge included, which the series and
//! parallel joins of a wave digital filter cannot reach. Kirchhoff's laws and the trapezoidal rule; our own
//! implementation.

use super::flushed;

/// The nodes that every network has: the ground, the input and the output. A network numbers its others from
/// `FIRST_INNER_NODE`.
pub(crate) const GROUND: usize = 0;
pub(crate) const INPUT: usize = 1;
pub(crate) const OUTPUT: usize = 2;
pub(crate) const FIRST_INNER_NODE: usize = 3;
/// The most nodes a network may have besides the ground and the input, and the most parts that store something.
const MOST_NODES: usize = 5;
const MOST_STATES: usize = 3;
/// The nodes of a pair of ends.
const ENDS: usize = 2;
/// The columns that the nodes are solved for: the input, and each part that stores something.
const COLUMNS: usize = MOST_STATES + 1;
/// The column of the input, after those of the states.
const INPUT_COLUMN: usize = MOST_STATES;

/// What a part is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PartKind {
    Resistor { ohms: f64 },
    Capacitor { farads: f64 },
    Inductor { henries: f64 },
}

/// A part between two nodes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NetworkPart {
    kind: PartKind,
    ends: [usize; ENDS],
}

impl NetworkPart {
    pub(crate) const fn resistor(ohms: f64, ends: [usize; ENDS]) -> NetworkPart {
        NetworkPart { kind: PartKind::Resistor { ohms }, ends }
    }

    pub(crate) const fn capacitor(farads: f64, ends: [usize; ENDS]) -> NetworkPart {
        NetworkPart { kind: PartKind::Capacitor { farads }, ends }
    }

    pub(crate) const fn inductor(henries: f64, ends: [usize; ENDS]) -> NetworkPart {
        NetworkPart { kind: PartKind::Inductor { henries }, ends }
    }

    /// The conductance that the part is during one sample at a rate.
    fn conductance(&self, rate: f64) -> f64 {
        let twice_the_rate = rate + rate;
        match self.kind {
            PartKind::Resistor { ohms } => ohms.recip(),
            PartKind::Capacitor { farads } => farads * twice_the_rate,
            PartKind::Inductor { henries } => (henries * twice_the_rate).recip(),
        }
    }

    /// The sign with which what the part stored flows on, where it stores something.
    fn stored_sign(&self) -> Option<f64> {
        match self.kind {
            PartKind::Resistor { .. } => None,
            PartKind::Capacitor { .. } => Some(-1.0),
            PartKind::Inductor { .. } => Some(1.0),
        }
    }
}

/// The equations of a network's nodes: how much current each volt at a node sends, and the currents that the input and
/// each stored state send in.
struct NodeEquations {
    conductances: [[f64; MOST_NODES]; MOST_NODES],
    currents: [[f64; COLUMNS]; MOST_NODES],
}

impl NodeEquations {
    /// The equations of the parts at a rate. A node that no part reaches is tied to the ground.
    fn new(parts: &[NetworkPart], rate: f64) -> NodeEquations {
        let mut equations = NodeEquations {
            conductances: [[0.0; MOST_NODES]; MOST_NODES],
            currents: [[0.0; COLUMNS]; MOST_NODES],
        };
        let mut state = 0;
        for part in parts {
            equations.add_conductance(part, rate);
            if let Some(sign) = part.stored_sign() {
                equations.add_stored(part, state, sign);
                state += 1;
            }
        }
        for (node, row) in equations.conductances.iter_mut().enumerate() {
            if row[node] == 0.0 {
                row[node] = 1.0;
            }
        }
        equations
    }

    fn add_conductance(&mut self, part: &NetworkPart, rate: f64) {
        let conductance = part.conductance(rate);
        let [first, second] = part.ends;
        for (from, to) in [(first, second), (second, first)] {
            let Some(row) = inner(from) else { continue };
            self.conductances[row][row] += conductance;
            if let Some(column) = inner(to) {
                self.conductances[row][column] -= conductance;
            } else if to == INPUT {
                self.currents[row][INPUT_COLUMN] += conductance;
            }
        }
    }

    /// The current that the part's stored state sends out of its first end and into its second.
    fn add_stored(&mut self, part: &NetworkPart, state: usize, sign: f64) {
        for (node, direction) in part.ends.into_iter().zip([-sign, sign]) {
            if let Some(row) = inner(node) {
                self.currents[row][state] += direction;
            }
        }
    }

    /// Each node's volts for one volt of the input and for each state of one, by Gauss and Jordan's elimination. The
    /// matrix of a passive network is dominated by its diagonal, so no rows need to be exchanged.
    fn solved(mut self) -> [[f64; COLUMNS]; MOST_NODES] {
        for pivot in 0..MOST_NODES {
            let scale = self.conductances[pivot][pivot].recip();
            self.conductances[pivot].iter_mut().for_each(|value| *value *= scale);
            self.currents[pivot].iter_mut().for_each(|value| *value *= scale);
            let (pivot_row, pivot_currents) = (self.conductances[pivot], self.currents[pivot]);
            for row in (0..MOST_NODES).filter(|row| *row != pivot) {
                let share = self.conductances[row][pivot];
                for (value, above) in self.conductances[row].iter_mut().zip(pivot_row) {
                    *value -= share * above;
                }
                for (value, above) in self.currents[row].iter_mut().zip(pivot_currents) {
                    *value -= share * above;
                }
            }
        }
        self.currents
    }
}

/// A node's place among those that are solved, for a node that is neither the ground nor the input.
fn inner(node: usize) -> Option<usize> {
    node.checked_sub(OUTPUT)
}

/// A network as it plays: how the output and each state follow from the input and the states.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PassiveNetwork {
    output_from_states: [f64; MOST_STATES],
    output_from_input: f64,
    states_from_states: [[f64; MOST_STATES]; MOST_STATES],
    states_from_input: [f64; MOST_STATES],
    states: [f64; MOST_STATES],
}

impl PassiveNetwork {
    /// The network of the parts at a rate, at rest.
    pub(crate) fn new(parts: &[NetworkPart], rate: f64) -> PassiveNetwork {
        let mut network = PassiveNetwork::default();
        network.set_parts(parts, rate);
        network
    }

    /// Sets the parts' values. What the network stores stays, so the parts must be wired as they were.
    pub(crate) fn set_parts(&mut self, parts: &[NetworkPart], rate: f64) {
        let volts = NodeEquations::new(parts, rate).solved();
        let node_volts = |node: usize| -> [f64; COLUMNS] {
            match inner(node) {
                Some(row) => volts[row],
                None if node == INPUT => {
                    std::array::from_fn(|column| f64::from(u8::from(column == INPUT_COLUMN)))
                }
                None => [0.0; COLUMNS],
            }
        };
        let [.., from_input] = node_volts(OUTPUT);
        self.output_from_input = from_input;
        self.output_from_states = std::array::from_fn(|state| node_volts(OUTPUT)[state]);
        let storing = parts.iter().filter_map(|part| part.stored_sign().map(|sign| (part, sign)));
        for (state, (part, sign)) in storing.enumerate() {
            let twice = part.conductance(rate) + part.conductance(rate);
            let [first, second] = part.ends.map(node_volts);
            let across = |column: usize| twice * (first[column] - second[column]);
            self.states_from_states[state] = std::array::from_fn(across);
            self.states_from_states[state][state] += sign;
            self.states_from_input[state] = across(INPUT_COLUMN);
        }
    }

    /// What the network's states alone give the output this sample; the output is this and the input's share.
    #[inline]
    pub(crate) fn stored_output(&self) -> f64 {
        let [first, second, third] = self.output_from_states;
        first * self.states[0] + second * self.states[1] + third * self.states[MOST_STATES - 1]
    }

    /// How much of the input reaches the output within its own sample.
    #[inline]
    pub(crate) fn direct_share(&self) -> f64 {
        self.output_from_input
    }

    /// Takes a sample's input into what the network stores.
    #[inline]
    pub(crate) fn store(&mut self, input: f64) {
        let states = self.states;
        for place in 0..MOST_STATES {
            let [first, second, third] = self.states_from_states[place];
            self.states[place] = first * states[0]
                + second * states[1]
                + third * states[MOST_STATES - 1]
                + self.states_from_input[place] * input;
        }
    }

    /// One sample through the network.
    #[inline]
    pub(crate) fn process(&mut self, input: f64) -> f64 {
        let output = self.stored_output() + self.output_from_input * input;
        self.store(input);
        output
    }

    /// Flushes states too small to hear, and clears one that is not a number.
    pub(crate) fn flush(&mut self) {
        self.states = self.states.map(flushed_finite);
    }

    /// Goes on from the states of the network that an edit replaces.
    pub(crate) fn carry(&mut self, from: &PassiveNetwork) {
        self.states = from.states;
    }

    /// Back to rest.
    pub(crate) fn reset(&mut self) {
        self.states = [0.0; MOST_STATES];
    }
}

/// A state flushed, or cleared where it is not finite.
pub(crate) fn flushed_finite(state: f64) -> f64 {
    if state.is_finite() {
        flushed(state)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use super::*;
    use crate::dsp::testing::{decibels, RATE, SECOND};

    /// The level of a settled sine through the network, in decibels.
    fn level(network: &PassiveNetwork, hertz: f64) -> f64 {
        let mut network = *network;
        let (mut inward, mut outward) = (0.0, 0.0);
        for place in 0..SECOND + SECOND {
            let input = (TAU * hertz * place as f64 / RATE).sin();
            let output = network.process(input);
            if place >= SECOND {
                inward += input * input;
                outward += output * output;
            }
        }
        decibels((outward / inward).sqrt())
    }

    /// Each kind of part does what its law says: the level of three plain networks at a tenth of their corner and at it,
    /// by the formulas of a first-order low cut and high cut and of a resonance.
    #[test]
    fn each_kind_of_part_follows_its_law() {
        let (ohms, farads, henries) = (10_000.0, 15.915_494e-9, 1.591_549_4);
        let low_cut = [
            NetworkPart::capacitor(farads, [INPUT, OUTPUT]),
            NetworkPart::resistor(ohms, [OUTPUT, GROUND]),
        ];
        let high_cut = [
            NetworkPart::resistor(ohms, [INPUT, OUTPUT]),
            NetworkPart::capacitor(farads, [OUTPUT, GROUND]),
        ];
        let resonance = [
            NetworkPart::resistor(ohms, [INPUT, OUTPUT]),
            NetworkPart::capacitor(farads, [OUTPUT, GROUND]),
            NetworkPart::inductor(henries, [OUTPUT, GROUND]),
        ];
        let (cut_low, cut_high, resonant) = ([-20.04, -3.01], [-0.04, -3.01], [-19.96, 0.0]);
        let cases = [
            (low_cut.as_slice(), cut_low),
            (high_cut.as_slice(), cut_high),
            (resonance.as_slice(), resonant),
        ];
        let (tenth_and_corner, near) = ([100.0, 1_000.0], 0.1);
        for (parts, expected) in cases {
            let network = PassiveNetwork::new(parts, RATE);
            for (hertz, wanted) in tenth_and_corner.into_iter().zip(expected) {
                let found = level(&network, hertz);
                assert!((found - wanted).abs() < near, "{hertz} Hz: {found:.2}, not {wanted}");
            }
        }
    }

    /// A network goes quiet by itself, whatever it stored.
    #[test]
    fn a_network_goes_quiet() {
        let (ohms, farads, silent) = (1e6, 22e-9, 1e-12);
        let parts = [
            NetworkPart::resistor(ohms, [INPUT, OUTPUT]),
            NetworkPart::capacitor(farads, [OUTPUT, GROUND]),
        ];
        let mut network = PassiveNetwork::new(&parts, RATE);
        (0..SECOND).for_each(|_| network.store(1.0));
        let left = (0..SECOND).map(|_| network.process(0.0)).last();
        assert!(left.is_some_and(|left| left.abs() < silent), "{left:?}");
    }
}
