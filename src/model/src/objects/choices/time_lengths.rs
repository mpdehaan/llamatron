// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The plain lengths of time a generator's step is chosen from, each shown by its name; and the lengths in bars an Over
//! or an Every steps through, each shown with its unit.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::{ControlKind, Gauge, Growth, Strides};
use llamatron_core::editing::setting::Setting;
use llamatron_math::Rational;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, marks, named};

use crate::file::constants::file_format::{TimeLengthWords, GATE_LENGTH_CHOICES, TIME_CHOICES};
use crate::kinds::length::{LengthKind, LengthUnit};

/// The name a triplet or dotted length shows by; None for a length shown as written.
pub fn time_name(length: &str) -> Option<&'static str> {
    match length {
        TimeLengthWords::SIXTEENTH_TRIPLET => Some(labels::MSG_SIXTEENTH_TRIPLET_NAME),
        TimeLengthWords::DOTTED_SIXTEENTH => Some(labels::MSG_DOTTED_SIXTEENTH_NAME),
        TimeLengthWords::EIGHTH_TRIPLET => Some(labels::MSG_EIGHTH_TRIPLET_NAME),
        TimeLengthWords::DOTTED_EIGHTH => Some(labels::MSG_DOTTED_EIGHTH_NAME),
        TimeLengthWords::QUARTER_TRIPLET => Some(labels::MSG_QUARTER_TRIPLET_NAME),
        _ => None,
    }
}

/// The longest a length measured in bars is offered at, in bars.
pub const LONGEST_BARS: i64 = 64;

/// A length counted in bars, such as an Over or an Every.
pub(crate) const IN_BARS: LengthKind = LengthKind::new(LengthUnit::Bars);

/// The plain lengths, and after them the length held where they lack it, each shown by its name.
pub(crate) fn time_choices(held: Option<&str>) -> Vec<LabeledChoice> {
    let mut lengths: Vec<String> = TIME_CHOICES.iter().map(|length| length.to_string()).collect();
    if let Some(held) = held.filter(|held| !lengths.iter().any(|length| length == held)) {
        lengths.push(held.to_string());
    }
    let choice = |length: String| {
        let name = time_name(&length).map_or_else(|| length.clone(), str::to_string);
        LabeledChoice::word(&length, name)
    };
    lengths.into_iter().map(choice).collect()
}

/// The lengths in bars a span is chosen from: a pattern's gate lengths, as parts of a bar or whole bars, then each whole
/// bar after them up to the longest (the user, 2026-12-14).
fn bar_lengths() -> Vec<Rational> {
    let gates: Vec<Rational> =
        GATE_LENGTH_CHOICES.iter().filter_map(|gate| Rational::parse(gate).ok()).collect();
    let longest_gate = gates.iter().max().copied().unwrap_or(Rational::ZERO);
    let bars = (1..=LONGEST_BARS).map(|count| Rational::whole(count.into()));
    gates.into_iter().chain(bars.filter(|bars| *bars > longest_gate)).collect()
}

/// A length in bars as a page shows it, its unit after it: "bar" for one bar or less, "bars" for more, such as "1/4
/// bar", "1 bar" and "2 bars" (3326, the user); a file holds only the number.
pub(crate) fn bars_shown(length: Rational) -> String {
    let unit =
        if length <= Rational::whole(1) { marks::MSG_BAR_SHOWN } else { marks::MSG_BARS_SHOWN };
    named(unit, &[(fill::BARS, length.to_string().into())])
}

/// How long a span takes, such as a shape's or a ramp's Over: a length in bars, drawn as a gauge that steps through the
/// lengths in bars (`over_lengths`), its bar growing as times are heard, and a length typed.
pub(crate) const fn over(name: &'static str, label: &'static str) -> Setting<LengthKind> {
    Setting::optional(name, label, IN_BARS)
        .drawn(ControlKind::Gauge(Gauge { growth: Growth::Logarithmic, strides: Strides::ONES }))
}

/// The lengths in bars an Over steps through, with the length held among them in its place where they lack it, each
/// shown with its unit.
pub(crate) fn over_lengths(held: Option<&str>) -> Vec<LabeledChoice> {
    let mut lengths = bar_lengths();
    if let Some(held) = held.and_then(|held| Rational::parse(held).ok()) {
        if !lengths.contains(&held) {
            let place = lengths.iter().position(|length| *length > held);
            lengths.insert(place.unwrap_or(lengths.len()), held);
        }
    }
    let choice = |length: Rational| LabeledChoice::word(&length.to_string(), bars_shown(length));
    lengths.into_iter().map(choice).collect()
}
