// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An LFO's Speed and Rate: the Speed, a range switch, chooses a span of rates, Low,
//! Medium, High or Very High, the last at audio rate, and the Rate, 0 to 100%, sweeps across it evenly in octaves, so that
//! each step is a like change at any speed. Its Key ratio sets the rate as a multiple of the note's own frequency instead.
//! An LFO+ adds the Tempo speed, its Rate a division of the beat that follows the song's tempo.

/// Each Speed's name in the file and the span of hertz its Rate sweeps, from 0% to 100%.
pub(crate) const SPEEDS: &[(&str, f64, f64)] = &[
    (spec::LOW, 0.01, 1.0),
    (spec::MEDIUM, DEFAULT_SPAN.0, DEFAULT_SPAN.1),
    (spec::HIGH, 1.0, 100.0),
    (spec::VERY_HIGH, 20.0, 5000.0),
];
/// An LFO's Speed: the span of rates its Rate sweeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LfoSpeed {
    Low,
    Medium,
    High,
    /// At audio rate, the only Speed a Key ratio is offered at.
    VeryHigh,
}

impl ClosedSet for LfoSpeed {
    const ALL: &'static [LfoSpeed] =
        &[LfoSpeed::Low, LfoSpeed::Medium, LfoSpeed::High, LfoSpeed::VeryHigh];
    const WORDS: &'static [&'static str] =
        &[spec::LOW, spec::MEDIUM, spec::HIGH, part_values::VERY_HIGH];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// The Speed a new LFO has.
pub(crate) const DEFAULT_SPEED: LfoSpeed = LfoSpeed::Medium;
/// The default Speed's lowest and highest rate in hertz, which a name the Speeds do not know takes too.
const DEFAULT_SPAN: (f64, f64) = (0.1, 20.0);
pub(crate) const MOST_PERCENT: f64 = 100.0;
/// A new Rate, in percent across its Speed's span.
pub(crate) const DEFAULT_RATE_PERCENT: i64 = 74;
/// The ratios to the note a Key LFO offers, as the file writes them, and the one a new one has.
pub(crate) const RATIOS: &[&str] =
    &["1:4", "1:2", "1:1", "3:2", "2:1", "3:1", "4:1", "5:1", "6:1", "7:1", "8:1"];
pub(crate) const DEFAULT_RATIO: &str = "1:1";
/// The division of the beat a synced LFO starts on.
pub(crate) const DEFAULT_DIVISION: &str = "1/4";
/// A dotted note half as long again, and a triplet two thirds as long, as numerator and denominator.
const DOTTED: (i128, i128) = (3, 2);
const TRIPLET: (i128, i128) = (2, 3);

/// How long a division of the beat written as the file writes it lasts, in whole notes, such as 3/16 for a dotted
/// eighth (1/8d); None for text that is not one.
pub(crate) fn division_of(division: &str) -> Option<Rational> {
    let (note, (longer, shorter)) = match division.strip_suffix(DOTTED_MARK) {
        Some(note) => (note, DOTTED),
        None => match division.strip_suffix(TRIPLET_MARK) {
            Some(note) => (note, TRIPLET),
            None => (division, (1, 1)),
        },
    };
    let (above, below) = note.split_once(characters::FRACTION_SLASH)?;
    let (above, below) = (above.parse::<i128>().ok()?, below.parse::<i128>().ok()?);
    (below > 0).then(|| Rational::new(above * longer, below * shorter))
}

/// How many quarter notes a division of the beat lasts, such as 0.75 for a dotted eighth.
pub(crate) fn quarters_in(division: Rational) -> f64 {
    division.to_float() * QUARTERS_A_WHOLE_NOTE
}

/// A Speed's span, Medium's for a name it does not know.
fn span(speed: &str) -> (f64, f64) {
    let named = |wanted: &str| {
        SPEEDS.iter().find(|(name, ..)| *name == wanted).map(|(_, low, high)| (*low, *high))
    };
    named(speed).unwrap_or(DEFAULT_SPAN)
}

/// The first Speed whose span holds a rate in hertz, and the Rate percent that gives it there: the inverse of
/// `hertz`, for the tests that need an LFO at a rate.
#[cfg(test)]
pub(crate) fn rate_at(hertz: f64) -> (&'static str, f64) {
    let (speed, low, high) = SPEEDS
        .iter()
        .copied()
        .find(|(_, low, high)| (*low..=*high).contains(&hertz))
        .unwrap_or(SPEEDS[SPEEDS.len() - 1]);
    let percent = MOST_PERCENT * (hertz / low).ln() / (high / low).ln();
    (speed, percent)
}

/// The hertz a Rate percent gives at a Speed.
pub fn hertz(speed: &str, percent: f64) -> f64 {
    let (low, high) = span(speed);
    low * (high / low).powf(percent.clamp(0.0, MOST_PERCENT) / MOST_PERCENT)
}

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::characters;
use llamatron_math::Rational;

use crate::constants::characters::RATIO_SEPARATOR;
use crate::constants::spec;
use crate::dsp::QUARTERS_A_WHOLE_NOTE;
use crate::synth::constants::part_values;

/// The d after a dotted length, such as 1/8d.
const DOTTED_MARK: char = 'd';
/// The t after a triplet length, such as 1/8t.
const TRIPLET_MARK: char = 't';

/// A ratio to the note written as the file writes it, such as 3/2 for 3:2; None for text that is not one.
pub(crate) fn ratio_of(ratio: &str) -> Option<Rational> {
    let (above, below) = ratio.split_once(RATIO_SEPARATOR)?;
    let (above, below) = (above.trim().parse::<i128>().ok()?, below.trim().parse::<i128>().ok()?);
    (below > 0).then(|| Rational::new(above, below))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A division's cycle in quarter notes: a quarter one, a dotted eighth three quarters of one, an eighth triplet a third.
    #[test]
    fn a_division_lasts_its_quarter_notes() {
        const EIGHTH_TRIPLET: f64 = 1.0 / 3.0;
        let quarters = |word: &str| quarters_in(division_of(word).expect("a division"));
        assert_eq!(quarters("1/4"), 1.0);
        let (dotted_eighth, four_bars, exact) = (0.75, 16.0, 1e-12);
        assert_eq!(quarters("1/8d"), dotted_eighth);
        assert!((quarters("1/8t") - EIGHTH_TRIPLET).abs() < exact);
        assert_eq!(quarters("4/1"), four_bars);
        assert_eq!(division_of("a quarter"), None);
        assert_eq!(ratio_of("3:2"), Some(Rational::new(DOTTED.0, DOTTED.1)));
        let divisions = crate::synth::modulators::text::MSG_DIVISION_NAMES;
        assert!(divisions.iter().any(|(division, _)| *division == DEFAULT_DIVISION));
    }
}
