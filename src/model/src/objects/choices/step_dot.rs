// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a step's Dot cell does to its gate, and the words a note's description adds for it.

use llamatron_core::editing::word::ClosedSet;
use llamatron_strings::labels;

use crate::file::constants::file_format::GateModifier;

/// What a step's Dot cell does to its gate: dots it or makes it a triplet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepDot {
    Dotted,
    Triplet,
}

impl ClosedSet for StepDot {
    const ALL: &'static [StepDot] = &[StepDot::Dotted, StepDot::Triplet];
    const WORDS: &'static [&'static str] = &[GateModifier::DOTTED, GateModifier::TRIPLET];
}

impl StepDot {
    /// The name a page shows the value by.
    pub fn shown_name(self) -> &'static str {
        match self {
            StepDot::Dotted => labels::MSG_DOTTED_DOT_NAME,
            StepDot::Triplet => labels::MSG_TRIPLET_DOT_NAME,
        }
    }
}
