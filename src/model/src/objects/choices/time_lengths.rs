// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The plain lengths of time a generator's step or span is chosen from, each shown by its name.

use llamatron_core::editing::allowed::ShownChoice;
use llamatron_core::editing::plain::PlainValue;
use llamatron_strings::labels;

use crate::file::constants::file_format::{TimeLengthWords, TIME_CHOICES};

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

/// The plain lengths, and after them the length held where they lack it, each shown by its name.
pub fn time_choices(held: Option<&str>) -> Vec<ShownChoice> {
    let mut lengths: Vec<&str> = TIME_CHOICES.to_vec();
    lengths.extend(held.filter(|held| !TIME_CHOICES.contains(held)));
    let choice = |length: &str| ShownChoice {
        value: PlainValue::Text(length.to_string()),
        shown: time_name(length).unwrap_or(length).to_string(),
    };
    lengths.into_iter().map(choice).collect()
}
