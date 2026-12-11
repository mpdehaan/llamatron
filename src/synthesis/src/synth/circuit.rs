// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A part's circuit, as the Diode filter and the Acid gate offer it: as it left the factory, or with the classic
//! modifications that add settings of their own.

use llamatron_core::editing::word::ClosedSet;

use crate::constants::spec;
use crate::synth::constants::part_values;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Circuit {
    Stock,
    Modded,
}

impl ClosedSet for Circuit {
    const ALL: &'static [Circuit] = &[Circuit::Stock, Circuit::Modded];
    const WORDS: &'static [&'static str] = &[spec::STOCK, part_values::MODDED];
}
