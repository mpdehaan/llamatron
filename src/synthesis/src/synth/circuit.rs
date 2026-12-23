// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A part's circuit, as the Diode filter and the Acid gate offer it: Stock, or Modded, which adds settings of its
//! own.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;

use crate::constants::spec;
use crate::synth::constants::part_values;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CircuitRevision {
    Stock,
    Modded,
}

impl ClosedSet for CircuitRevision {
    const ALL: &'static [CircuitRevision] = &[CircuitRevision::Stock, CircuitRevision::Modded];
    const WORDS: &'static [&'static str] = &[spec::STOCK, part_values::MODDED];
    const ORDER: PickerOrder = PickerOrder::ByName;
}
