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
/// The ratios to the note a Key LFO offers, each the note's frequency times it, and the one a new one has.
const RATIOS: [Rational; 11] = [
    Rational::from_lowest_terms(1, 4),
    Rational::from_lowest_terms(1, 2),
    Rational::whole(1),
    Rational::from_lowest_terms(3, 2),
    Rational::whole(2),
    Rational::whole(3),
    Rational::whole(4),
    Rational::whole(5),
    Rational::whole(6),
    Rational::whole(7),
    Rational::whole(8),
];
pub(crate) const DEFAULT_RATIO: Rational = Rational::whole(1);
/// The division of the beat a synced LFO starts on, a quarter note.
pub(crate) const DEFAULT_DIVISION: Rational = Rational::from_lowest_terms(1, 4);

/// The ratios to the note a Key LFO offers.
pub(crate) fn ratios() -> &'static [Rational] {
    &RATIOS
}

/// A ratio to the note as its picker shows it, its two numbers either side of a colon, such as 3:2.
pub(crate) fn ratio_shown(ratio: Rational) -> String {
    let part = |whole: i128| i64::try_from(whole).unwrap_or_default().into();
    let parts = [
        (fill::NUMERATOR, part(ratio.numerator())),
        (fill::DENOMINATOR, part(ratio.denominator())),
    ];
    named(synth_text::MSG_RATIO_SHOWN, &parts)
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
use llamatron_math::Rational;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use crate::constants::spec;
use crate::dsp::QUARTERS_A_WHOLE_NOTE;
use crate::synth::constants::part_values;
use crate::synth::text as synth_text;

#[cfg(test)]
mod tests {
    use super::*;

    /// A division's cycle in quarter notes: a quarter one, a dotted eighth three quarters of one, an eighth triplet a
    /// third, four bars sixteen; the divisions offered include the one a synced LFO starts on; a ratio shows as 3:2.
    #[test]
    fn a_division_lasts_its_quarter_notes() {
        const EIGHTH_TRIPLET: f64 = 1.0 / 3.0;
        const QUARTER: (i128, i128) = (1, 4);
        const DOTTED_EIGHTH: (i128, i128) = (3, 16);
        const EIGHTH_TRIPLET_LENGTH: (i128, i128) = (1, 12);
        const FOUR_BARS: (i128, i128) = (4, 1);
        const THREE_HALVES: Rational = Rational::from_lowest_terms(3, 2);
        let quarters = |(above, below): (i128, i128)| quarters_in(Rational::new(above, below));
        assert_eq!(quarters(QUARTER), 1.0);
        let (dotted_eighth, four_bars, exact) = (0.75, 16.0, 1e-12);
        assert_eq!(quarters(DOTTED_EIGHTH), dotted_eighth);
        assert!((quarters(EIGHTH_TRIPLET_LENGTH) - EIGHTH_TRIPLET).abs() < exact);
        assert_eq!(quarters(FOUR_BARS), four_bars);
        let divisions = crate::synth::modulators::divisions();
        assert!(divisions.contains(&DEFAULT_DIVISION));
        assert_eq!(ratio_shown(THREE_HALVES), "3:2");
    }
}
