// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's named things other than patterns and instruments: scales, grooves and chains.

pub struct ScaleWords;

impl ScaleWords {
    pub const ROOT: &'static str = "root";
    pub const TYPE: &'static str = "type";
}

pub struct GrooveWords;

impl GrooveWords {
    pub const CELLS: &'static str = "cells";
    pub const CELL_LENGTH: &'static str = "cell_length";
    /// The groove a set, song or scene names to play straight, with no groove.
    pub(crate) const NO_GROOVE: &'static str = "none";
}

pub struct ChainWords;

impl ChainWords {
    pub(crate) const STEPS: &'static str = "steps";
}

pub const CHAIN_KIND: &str = "chain";
