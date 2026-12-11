// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The parts a voice is made of, by kind, each kind's types in a folder of its own, and what several kinds share: the
//! speeds an LFO's rate sweeps, which Asheville's oscillators run at too (`speeds`), and the photoresistor cell, the
//! vactrol envelope's and the low-pass gate's (`photocell`), and what a whole sound shares (`sound`).

pub mod amp;
pub mod circuit;
pub mod constants;
pub mod envelopes;
pub mod filters;
pub mod low_pass_gate;
pub mod matrix;
pub mod modulators;
pub mod oscillators;
pub mod photocell;
pub mod sound;
pub mod speeds;
#[cfg(test)]
pub(crate) mod testing;
pub mod text;

use llamatron_core::editing::band::ColumnGroup;
use llamatron_core::editing::column::Column;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::tab::Tab;

/// The parts several kinds offer, each in a folder of its own beside the kinds': the low-pass gate, in the Filter's
/// place and in the Amp's.
pub static SHARED: &[&crate::Part] = &[&low_pass_gate::IN_FILTER, &low_pass_gate::IN_AMP];

/// A part's page as one tab of its label, its settings in one column headed by nothing, as a filter, an envelope or a
/// gate shows under its type in its slot.
pub(crate) fn one_column_tab<O>(
    label: &'static str,
    rows: Vec<SettingRow<O, ()>>,
) -> Vec<Tab<O, ()>> {
    let column = Column { heading: None, groups: vec![rows] };
    vec![Tab { label, bands: vec![ColumnGroup { columns: vec![column] }] }]
}
