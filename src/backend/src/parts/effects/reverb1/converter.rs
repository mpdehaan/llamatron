// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The converters: twelve bits, with a gain of one, two, four or eight chosen for each sample.

const CONVERTER_TOP: f64 = 2_048.0;
/// The level under which a sample takes the next gain.
const DOUBLED_UNDER: f64 = 0.448;
const GAINS: [f64; 3] = [8.0, 4.0, 2.0];
/// How many steps of a word each of the converter's steps is at a gain of one.
const WORDS_A_STEP: f64 = 16.0;
/// A word of 1.0, and the bits a word has.
const WORD_TOP: i32 = 32_767;
const WORD_BOTTOM: i32 = -32_768;

/// The gain a sample takes.
#[inline]
fn gain_of(sample: f64) -> f64 {
    let least = sample.abs();
    for gain in GAINS {
        if least * gain < DOUBLED_UNDER * 2.0 {
            return gain;
        }
    }
    1.0
}

/// A sample as a word, from -1 to 1.
#[inline]
pub(super) fn to_word(sample: f64) -> i32 {
    let gain = gain_of(sample);
    let step = (sample * gain * CONVERTER_TOP)
        .round()
        .clamp(-CONVERTER_TOP, CONVERTER_TOP - 1.0);
    let word = (step * WORDS_A_STEP / gain) as i32;
    word.clamp(WORD_BOTTOM, WORD_TOP)
}

/// A word as a sample, through a converter of the same twelve bits.
#[inline]
pub(super) fn to_sample(word: i32) -> f64 {
    let sample = word as f64 / (CONVERTER_TOP * WORDS_A_STEP);
    let gain = gain_of(sample);
    (sample * gain * CONVERTER_TOP).trunc() / (gain * CONVERTER_TOP)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quiet_sample_is_converted_in_finer_steps() {
        let (quiet, loud) = (0.05, 0.95);
        let over = 1.5;
        let error = |sample: f64| (to_sample(to_word(sample)) - sample).abs();
        let finest = 1.0 / (CONVERTER_TOP * GAINS[0]);
        assert!(error(quiet) < finest);
        assert!(error(loud) < 1.0 / CONVERTER_TOP);
        assert_eq!(
            to_word(over),
            (CONVERTER_TOP as i32 - 1) * WORDS_A_STEP as i32
        );
        assert_eq!(to_sample(to_word(0.0)), 0.0);
    }
}
