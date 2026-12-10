// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The vactrol: one photoresistor cell (`photocell.rs`), struck by a flash or lit while the key is held.

use crate::synth::envelopes::EnvelopePart;
use crate::synth::photocell::{self, Cell, CellSettings, Lit};

/// The vactrol's cell as the sound reads it: its Response, Age, Stability and Memory as shares, how it is lit, and a
/// flash's length in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VactrolCell {
    pub response: f64,
    pub age: f64,
    pub stability: f64,
    pub memory: f64,
    pub lit: Lit,
    pub flash: f64,
}

/// The vactrol: one photoresistor cell, its Response its rise and fall, struck by a flash as long as its Trigger time,
/// or lit while the key is held on a Trigger of Gate.
pub fn vactrol(cell: VactrolCell) -> EnvelopePart {
    let (rise, fall) = photocell::rested_times(cell.response);
    EnvelopePart::Photocell(Cell::of(&CellSettings {
        rise,
        fall,
        age: cell.age,
        stability: cell.stability,
        memory: cell.memory,
        lit: cell.lit,
        flash: cell.flash,
    }))
}
