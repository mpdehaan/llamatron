// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The plain lengths of time a generator's step or span is chosen from, each shown by its name.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, named};

use crate::file::constants::file_format::{
    TimeLengthWords, BARS_WRITTEN, GATE_LENGTH_CHOICES, ONE_BAR_WRITTEN, TIME_CHOICES,
};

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

/// The plain lengths, and after them the length held where they lack it, each shown by its name.
pub(crate) fn time_choices(held: Option<&str>) -> Vec<LabeledChoice> {
    labeled_lengths(TIME_CHOICES.iter().map(|length| length.to_string()).collect(), held)
}

/// The lengths a span measured in bars is chosen from, such as a shape's Over: a pattern's gate lengths, its whole
/// ones written in bars, then each whole bar after them up to the longest (the user, 2026-12-14); and after them the
/// length held where they lack it, each shown by its name.
pub(crate) fn bar_choices(held: Option<&str>) -> Vec<LabeledChoice> {
    let gates = GATE_LENGTH_CHOICES.iter().map(|gate| gate.parse::<i64>().map_err(|_| *gate));
    let longest_gate = gates.clone().filter_map(Result::ok).max().unwrap_or_default();
    let bars = (longest_gate + 1..=LONGEST_BARS).map(Ok);
    let lengths = gates.chain(bars).map(|length| length.map_or_else(str::to_string, bars_written));
    labeled_lengths(lengths.collect(), held)
}

/// A whole count of bars as a file writes it, such as "1 bar" or "5 bars".
fn bars_written(count: i64) -> String {
    match count {
        1 => ONE_BAR_WRITTEN.to_string(),
        _ => named(BARS_WRITTEN, &[(fill::COUNT, count.into())]),
    }
}

/// Lengths, and after them the length held where they lack it, each shown by its name.
fn labeled_lengths(mut lengths: Vec<String>, held: Option<&str>) -> Vec<LabeledChoice> {
    if let Some(held) = held.filter(|held| !lengths.iter().any(|length| length == held)) {
        lengths.push(held.to_string());
    }
    let choice = |length: String| {
        let name = time_name(&length).map_or_else(|| length.clone(), str::to_string);
        LabeledChoice::word(&length, name)
    };
    lengths.into_iter().map(choice).collect()
}
