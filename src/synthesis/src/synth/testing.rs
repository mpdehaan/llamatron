// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tests of the oscillator types' settings share: a part's data, and its round trip through the type's object.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::Edited;

use crate::constants::spec;

/// An oscillator part's data: its type, then the settings given.
pub(crate) fn part_of(kind: &str, settings: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(spec::TYPE, Data::text(kind))];
    pairs.extend(settings.iter().cloned());
    Data::map_of(pairs)
}

/// Asserts that a part's data, read as its type's object and written back, comes back as it was.
pub(crate) fn a_round_trip_keeps_what_is_set<O: Edited>(data: &Data) {
    assert_eq!(O::from_data(data).to_data(), *data);
}
