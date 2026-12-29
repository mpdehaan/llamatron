// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The level of a sound as volts at a circuit's input, and back.
//!
//! A circuit bends a sound by its voltage, so an effect that is a circuit must know how many volts a sample is. An
//! instrument's effects come before the gain that makes its type as loud as the others, so two types can be 20 dB
//! apart there. A sample is therefore taken at the level that it has after that gain, by one factor for every type.

/// The volts of a sample of 1.0 after its type's gain: with it the Guitar's first preset, on the phrase that the
/// presets are tested with at velocity 100, arrives at 0.14 volts over its loudest 400 ms, as a guitar's pickup gives
/// on a strummed chord. Measured: that phrase has 0.4907 there, and the Guitar's gain is -2.3 dB.
pub(crate) const VOLTS_A_SAMPLE: f64 = 0.3718;

/// The factor between a sample and its volts, for the sound of one instrument.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct InputVolts {
    volts_a_sample: f64,
}

impl InputVolts {
    /// The factor for a sound that its instrument multiplies by a gain after its effects.
    pub(crate) fn new(gain_after_effects: f64) -> InputVolts {
        InputVolts { volts_a_sample: gain_after_effects * VOLTS_A_SAMPLE }
    }

    /// A sample's volts.
    #[inline]
    pub(crate) fn to_volts(self, sample: f64) -> f64 {
        sample * self.volts_a_sample
    }

    /// The sample that has the volts.
    #[inline]
    pub(crate) fn to_sample(self, volts: f64) -> f64 {
        volts / self.volts_a_sample
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsp::decibel_gain;

    /// Two sounds that are as loud once their types' gains are applied arrive at the same volts, whatever each type's
    /// gain is, and come back at the level that they had.
    #[test]
    fn equally_loud_sounds_arrive_at_the_same_volts() {
        let (loudness, near) = (0.5, 1e-12);
        let gains_of_types = [-5.7, -2.3, 0.0, 0.6, 16.9];
        for decibels in gains_of_types {
            let gain = decibel_gain(decibels);
            let volts = InputVolts::new(gain);
            let sample = loudness / gain;
            assert!((volts.to_volts(sample) - loudness * VOLTS_A_SAMPLE).abs() < near);
            assert!((volts.to_sample(volts.to_volts(sample)) - sample).abs() < near);
        }
    }
}
