// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID chip's waveform converter, its first revision's uneven ladder of resistors, and what it makes of the chip's
//! saw, triangle and noise.
//!
//! After reSID's build_dac_table (dac.cc, Dag Lem, 2010, GPL-2.0-or-later): each bit's voltage worked out through the
//! unterminated ladder by parallel substitution and source transformation, and every word's output the sum of its bits'.
//! The implementation is our own.

use crate::synth::oscillators::tables::TABLE_SIZE;

/// The converter's bits, and its ladder's ratio of resistors: the 2R ones are about 2.2 times the R ones rather than 2,
/// and bit 0 has no resistor to ground, so the upper bits step unevenly.
const BITS: usize = 12;
const TWO_R_OVER_R: f64 = 2.20;
/// The converter's bits its noise reaches, the top eight.
const NOISE_BITS: usize = 8;
const NOISE_WORDS: usize = 1 << NOISE_BITS;

/// What each bit adds to the converter's output, all twelve adding to one, the lowest first.
fn bit_weights() -> [f64; BITS] {
    let voltages: [f64; BITS] = std::array::from_fn(bit_voltage);
    let total: f64 = voltages.iter().sum();
    voltages.map(|voltage| voltage / total)
}

/// The voltage a bit alone puts out, of a supply of one.
fn bit_voltage(set_bit: usize) -> f64 {
    let (r, two_r) = (1.0, TWO_R_OVER_R);
    let parallel = |one: f64, other: f64| one * other / (one + other);
    // The ladder's tail below the bit, with nothing under bit 0.
    let tail = match set_bit {
        0 => None,
        _ => Some((1..set_bit).fold(r + two_r, |tail, _| r + parallel(two_r, tail))),
    };
    let mut resistance = tail.map_or(two_r, |tail| parallel(two_r, tail));
    let mut level = tail.map_or(1.0, |_| resistance / two_r);
    // Carried up the ladder to the output.
    for _ in (set_bit + 1)..BITS {
        let current = level / (resistance + r);
        resistance = parallel(two_r, resistance + r);
        level = resistance * current;
    }
    level
}

/// The converter's output for a word, from 0 to 1.
fn converted(weights: &[f64; BITS], word: usize) -> f64 {
    weights.iter().enumerate().filter(|(bit, _)| word >> bit & 1 == 1).map(|(_, own)| own).sum()
}

/// One cycle of the chip's saw: the twelve top bits of its phase, through the converter.
pub(super) fn saw_cycle() -> Vec<f64> {
    let weights = bit_weights();
    phase_words().map(|word| converted(&weights, word)).collect()
}

/// One cycle of the chip's triangle: its phase's bits folded by the top one, through the converter.
pub(super) fn triangle_cycle() -> Vec<f64> {
    let (weights, top) = (bit_weights(), (1 << BITS) - 1);
    let folded = |word: usize| if word >> (BITS - 1) == 1 { !word } else { word };
    phase_words().map(|word| converted(&weights, (folded(word) << 1) & top)).collect()
}

/// The words of the chip's phase through a cycle, one for each of a table's samples.
fn phase_words() -> impl Iterator<Item = usize> {
    (0..TABLE_SIZE).map(|place| place * (1 << BITS) / TABLE_SIZE)
}

/// The converter's output for each word of the chip's noise, in its top eight bits, about its middle and up to nearly one
/// either way.
pub(super) fn noise_levels() -> [f64; NOISE_WORDS] {
    let weights = bit_weights();
    let reached: f64 = weights[BITS - NOISE_BITS..].iter().sum();
    std::array::from_fn(|word| 2.0 * converted(&weights, word << (BITS - NOISE_BITS)) - reached)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The converter's least step, were it even: its whole range over its 4095.
    const EVEN_STEPS: f64 = 4095.0;

    /// The converter's bits weigh what the ladder gives them, and at the middle of its range, where eleven bits go off
    /// and the top one comes on, it falls by 129 of its steps in place of rising by one.
    #[test]
    fn the_converters_bits_weigh_as_its_ladder_does_and_it_falls_at_its_middle() {
        let of_the_ladder =
            [2.1, 3.0, 5.3, 10.0, 19.3, 37.4, 72.4, 140.4, 272.1, 527.5, 1022.7, 1982.8];
        let (near, middle, fall, near_fall) = (0.1, 0x800, 129.0, 1.0);
        let weights = bit_weights();
        for (weight, expected) in weights.iter().zip(of_the_ladder) {
            let steps = weight * EVEN_STEPS;
            assert!((steps - expected).abs() < near, "{steps} against {expected}");
        }
        let fallen = converted(&weights, middle - 1) - converted(&weights, middle);
        assert!((fallen * EVEN_STEPS - fall).abs() < near_fall, "{}", fallen * EVEN_STEPS);
    }
}
