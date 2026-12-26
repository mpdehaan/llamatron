// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The plain lengths of time a generator's step is chosen from, each shown by its name; and the lengths in bars an Over
//! or an Every steps through, each shown with its unit.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::control::{ControlKind, Gauge, Growth, Strides};
use llamatron_core::editing::plain::AsPlain;
use llamatron_core::editing::setting::Setting;
use llamatron_math::Rational;
use llamatron_strings::{labels, shown};

use crate::file::constants::file_format::{TimeLengthWords, GATE_LENGTH_CHOICES, TIME_CHOICES};
use crate::kinds::length::{LengthKind, LengthUnit};
use crate::schema::validation::time_length;
use crate::values::time_length::BarsOrLength;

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

/// The plain times, and after them the time held where they lack it, each shown by its name: a triplet or a dotted
/// length by its own, another length as its fraction, and a count of bars with its unit.
pub(crate) fn time_choices(held: Option<BarsOrLength>) -> Vec<LabeledChoice> {
    let offered = TIME_CHOICES.iter().filter_map(|time| time_length(&Data::text(time)).ok());
    let mut times: Vec<BarsOrLength> = offered.collect();
    if let Some(held) = held.filter(|held| !times.contains(held)) {
        times.push(held);
    }
    times.into_iter().map(|time| LabeledChoice::of(time.to_plain(), time_shown(time))).collect()
}

/// A time as its choice shows it: a triplet or a dotted length by its name, another length as its fraction, and a
/// count of bars with its unit.
fn time_shown(time: BarsOrLength) -> String {
    match time {
        BarsOrLength::Bars(count) => shown::bars(Rational::whole(count.into())),
        BarsOrLength::Length(length) => {
            let written = length.to_string();
            time_name(&written).map_or(written, str::to_string)
        }
    }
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
    let choice = |length: Rational| LabeledChoice::word(&length.to_string(), shown::bars(length));
    lengths.into_iter().map(choice).collect()
}
