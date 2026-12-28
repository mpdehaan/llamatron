// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lengths in bars an Over or an Every steps through, each shown with its unit.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::{ControlKind, Gauge, Growth, Strides};
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::Setting;
use llamatron_math::Rational;
use llamatron_strings::shown;

use crate::file::constants::file_format::GATE_LENGTH_CHOICES;
use crate::kinds::length::{LengthKind, LengthUnit};

/// The longest a length measured in bars is offered at, in bars.
pub const LONGEST_BARS: i64 = 64;

/// A length counted in bars, such as an Over or an Every.
pub(crate) const IN_BARS: LengthKind = LengthKind::new(LengthUnit::Bars);

/// The lengths in bars a span is chosen from: a pattern's gate lengths, as parts of a bar or whole bars, then each whole
/// bar after them up to the longest (the user, 2026-12-14).
fn bar_lengths() -> Vec<Rational> {
    let gates = GATE_LENGTH_CHOICES.to_vec();
    let longest_gate = gates.iter().max().copied().unwrap_or(Rational::ZERO);
    let bars = (1..=LONGEST_BARS).map(|count| Rational::whole(count.into()));
    gates.into_iter().chain(bars.filter(|bars| *bars > longest_gate)).collect()
}

/// How long a span takes, such as a shape's or a ramp's Over: a length in bars, drawn as a gauge that steps through the
/// lengths in bars (`over_lengths`), its bar growing as times are heard, and a length typed.
pub(crate) const fn over(name: &'static str, label: &'static str) -> Setting<LengthKind> {
    Setting::optional(name, label, IN_BARS)
        .drawn(ControlKind::Gauge(Gauge { growth: Growth::Logarithmic, strides: Strides::ONES }))
}

/// The lengths in bars an Over steps through, with the length stored among them in its place where they lack it, each
/// shown with its unit.
pub(crate) fn over_lengths(held: &PlainValue) -> Vec<LabeledChoice> {
    let mut lengths = bar_lengths();
    if let Some(held) = IN_BARS.value_of(held) {
        if !lengths.contains(&held) {
            let place = lengths.iter().position(|length| *length > held);
            lengths.insert(place.unwrap_or(lengths.len()), held);
        }
    }
    let choice = |length: Rational| {
        LabeledChoice::from_measured(IN_BARS.to_plain(&length), shown::bars_text(length))
    };
    lengths.into_iter().map(choice).collect()
}
