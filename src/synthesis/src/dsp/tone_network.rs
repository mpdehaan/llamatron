// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The passive network of an amplifier's Bass, Middle and Treble, from its parts, so that the three act on each other as
//! the circuit's do.
//!
//! The network is the one that David Yeh and Julius Smith analyze in their paper on a guitar amplifier's tone network
//! (DAFx 2006): the sound reaches the treble pot through a small capacitor and the bass and middle pots through a
//! resistor and two larger ones. Our own implementation, solved from the parts.

use crate::dsp::passive_network::{
    NetworkPart, PassiveNetwork, FIRST_INNER_NODE, GROUND, INPUT, OUTPUT,
};

/// The least share of a pot's resistance on either side of its wiper, which a real pot has too.
const LEAST_SHARE: f64 = 0.001;
/// The network's nodes besides its input and output: the treble pot's top, its foot with the bass pot's top, the end of
/// the fourth resistor, and the bass pot's foot with the middle pot.
const TREBLE_TOP: usize = FIRST_INNER_NODE;
const BASS_TOP: usize = FIRST_INNER_NODE + 1;
const RESISTOR_END: usize = FIRST_INNER_NODE + 2;
const BASS_FOOT: usize = FIRST_INNER_NODE + 3;
/// How many parts the network has, the bass pot and the middle pot's upper side counted as one.
const PARTS: usize = 8;

/// The values of a network's parts: its pots and its fourth resistor in ohms, and its capacitors in farads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct NetworkParts {
    pub(crate) treble_ohms: f64,
    pub(crate) bass_ohms: f64,
    pub(crate) middle_ohms: f64,
    pub(crate) resistor_ohms: f64,
    pub(crate) treble_farads: f64,
    pub(crate) bass_farads: f64,
    pub(crate) middle_farads: f64,
}

/// Where the three pots are, as shares of their resistance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PotShares {
    pub(crate) treble: f64,
    pub(crate) bass: f64,
    pub(crate) middle: f64,
}

impl NetworkParts {
    /// The network's parts with its pots at their shares.
    fn wired(&self, shares: &PotShares) -> [NetworkPart; PARTS] {
        let limited = |share: f64| share.clamp(LEAST_SHARE, 1.0 - LEAST_SHARE);
        let (treble, middle) = (limited(shares.treble), limited(shares.middle));
        let bass = shares.bass.max(LEAST_SHARE);
        [
            NetworkPart::capacitor(self.treble_farads, [INPUT, TREBLE_TOP]),
            NetworkPart::resistor(self.treble_ohms * (1.0 - treble), [TREBLE_TOP, OUTPUT]),
            NetworkPart::resistor(self.treble_ohms * treble, [OUTPUT, BASS_TOP]),
            NetworkPart::resistor(self.resistor_ohms, [INPUT, RESISTOR_END]),
            NetworkPart::capacitor(self.bass_farads, [RESISTOR_END, BASS_TOP]),
            NetworkPart::resistor(
                self.bass_ohms * bass + self.middle_ohms * (1.0 - middle),
                [BASS_TOP, BASS_FOOT],
            ),
            NetworkPart::capacitor(self.middle_farads, [RESISTOR_END, BASS_FOOT]),
            NetworkPart::resistor(self.middle_ohms * middle, [BASS_FOOT, GROUND]),
        ]
    }
}

/// The network as it plays.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ToneNetwork {
    parts: NetworkParts,
    network: PassiveNetwork,
}

impl ToneNetwork {
    /// The network of the parts at a rate, at rest.
    pub(crate) fn new(parts: &NetworkParts, shares: &PotShares, rate: f64) -> ToneNetwork {
        ToneNetwork { parts: *parts, network: PassiveNetwork::new(&parts.wired(shares), rate) }
    }

    /// Moves the pots. What the capacitors store stays.
    pub(crate) fn set_shares(&mut self, shares: &PotShares, rate: f64) {
        self.network.set_parts(&self.parts.wired(shares), rate);
    }

    #[inline]
    pub(crate) fn process(&mut self, volts: f64) -> f64 {
        self.network.process(volts)
    }

    pub(crate) fn flush(&mut self) {
        self.network.flush();
    }

    /// Goes on from the states of the network that an edit replaces.
    pub(crate) fn carry(&mut self, from: &ToneNetwork) {
        self.network.carry(&from.network);
    }

    pub(crate) fn reset(&mut self) {
        self.network.reset();
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use rustfft::num_complex::Complex;

    use super::*;
    use crate::dsp::testing::decibels;
    use crate::effects::amplifier::models::BRITISH_NETWORK;

    /// Eight times the tests' rate, where the network plays.
    const FAST_RATE: f64 = crate::dsp::testing::RATE * 8.0;

    /// The paper's transfer function (equations 1 to 7), its pots as shares.
    fn formula(parts: &NetworkParts, shares: &PotShares, hertz: f64) -> f64 {
        let s = Complex::new(0.0, TAU * hertz);
        let (t, m, l) = (shares.treble, shares.middle, shares.bass);
        let (r1, r2, r3) = (parts.treble_ohms, parts.bass_ohms, parts.middle_ohms);
        let (r4, c1) = (parts.resistor_ohms, parts.treble_farads);
        let (c2, c3) = (parts.bass_farads, parts.middle_farads);
        let (c12, c13, c23, c123) = (c1 * c2, c1 * c3, c2 * c3, c1 * c2 * c3);
        let b1 = t * c1 * r1 + m * c3 * r3 + l * (c1 + c2) * r2 + (c1 + c2) * r3;
        let b2 = t * (c12 + c13) * r1 * r4 - m * m * (c13 + c23) * r3 * r3
            + m * (c13 * r1 * r3 + (c13 + c23) * r3 * r3)
            + l * (c12 * r1 * r2 + (c12 + c13) * r2 * r4)
            + l * m * (c13 + c23) * r2 * r3
            + c12 * r1 * r3
            + (c12 + c13) * r3 * r4;
        let b3 = c123
            * (l * m * (r1 * r2 * r3 + r2 * r3 * r4)
                + (m - m * m) * (r1 * r3 * r3 + r3 * r3 * r4)
                + t * (1.0 - m) * r1 * r3 * r4
                + t * l * r1 * r2 * r4);
        let a1 = c1 * r1 + (c1 + c2) * r3 + (c2 + c3) * r4 + m * c3 * r3 + l * (c1 + c2) * r2;
        let a2 = m * (c13 * r1 * r3 - c23 * r3 * r4 + (c13 + c23) * r3 * r3)
            + l * m * (c13 + c23) * r2 * r3
            - m * m * (c13 + c23) * r3 * r3
            + l * (c12 * r2 * r4 + c12 * r1 * r2 + (c13 + c23) * r2 * r4)
            + (c12 + c13) * r1 * r4
            + c12 * r3 * r4
            + c12 * r1 * r3
            + (c13 + c23) * r3 * r4;
        let a3 = c123
            * (l * m * (r1 * r2 * r3 + r2 * r3 * r4) - m * m * (r1 * r3 * r3 + r3 * r3 * r4)
                + m * (r3 * r3 * r4 + r1 * r3 * r3 - r1 * r3 * r4)
                + l * r1 * r2 * r4
                + r1 * r3 * r4);
        let above = ((s * b3 + b2) * s + b1) * s;
        let below = ((s * a3 + a2) * s + a1) * s + 1.0;
        decibels((above / below).norm())
    }

    /// The level of a sine through the built network, once it has settled.
    fn built(shares: &PotShares, hertz: f64) -> f64 {
        let mut network = ToneNetwork::new(&BRITISH_NETWORK, shares, FAST_RATE);
        let (settling_seconds, read_seconds) = (0.5, 0.2);
        let samples = |seconds: f64| (seconds * FAST_RATE) as usize;
        let (settling, read) = (samples(settling_seconds), samples(read_seconds));
        let (mut inward, mut outward) = (0.0, 0.0);
        for place in 0..settling + read {
            let input = (TAU * hertz * place as f64 / FAST_RATE).sin();
            let output = network.process(input);
            if place >= settling {
                inward += input * input;
                outward += output * output;
            }
        }
        decibels((outward / inward).sqrt())
    }

    /// Bass, Middle and Treble act on each other as the circuit's do: the built network's level is within 0.5 dB of the
    /// paper's formula from 50 Hz to 10 kHz at nine settings.
    #[test]
    fn the_built_network_is_the_circuits_at_nine_settings() {
        let settings = [
            (0.5, 0.1, 0.5),
            (0.5, 0.5, 0.5),
            (0.5, 0.1, 0.05),
            (0.5, 0.1, 1.0),
            (0.05, 0.1, 0.5),
            (1.0, 0.1, 0.5),
            (0.5, 0.01, 0.5),
            (0.5, 1.0, 0.5),
            (0.2, 0.3, 0.8),
        ];
        let tones = [50.0, 100.0, 200.0, 400.0, 700.0, 1_500.0, 3_000.0, 6_000.0, 10_000.0];
        let near = 0.5;
        for (treble, bass, middle) in settings {
            let shares = PotShares { treble, bass, middle };
            for hertz in tones {
                let found = built(&shares, hertz);
                let wanted = formula(&BRITISH_NETWORK, &shares, hertz);
                assert!((found - wanted).abs() < near, "{shares:?} {hertz} Hz: {found}, {wanted}");
            }
        }
    }

    /// The network's level at its starting pots, as the design worked it out (C.5).
    #[test]
    fn the_starting_network_has_the_worked_levels() {
        let (treble, bass, middle, near) = (0.5, 0.1, 0.5, 0.2);
        let shares = PotShares { treble, bass, middle };
        let levels =
            [(82.0, -3.4), (200.0, -4.3), (500.0, -7.9), (1e3, -8.1), (3e3, -4.9), (6e3, -4.2)];
        for (hertz, wanted) in levels {
            let found = built(&shares, hertz);
            assert!((found - wanted).abs() < near, "{hertz} Hz: {found:.2}, not {wanted}");
        }
    }
}
