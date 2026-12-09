// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a step's Dot cell does to its gate, and the words a note's description adds for it.

use llamatron_strings::labels;

use crate::file::constants::file_format::GateModifier;
use crate::objects::named_choice::NamedChoice;

/// What a step's Dot cell does to its gate: dots it or makes it a triplet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepDot {
    Dotted,
    Triplet,
}

impl NamedChoice for StepDot {
    fn every() -> &'static [StepDot] {
        &[StepDot::Dotted, StepDot::Triplet]
    }

    fn word(self) -> &'static str {
        match self {
            StepDot::Dotted => GateModifier::DOTTED,
            StepDot::Triplet => GateModifier::TRIPLET,
        }
    }

    fn shown_name(self) -> &'static str {
        match self {
            StepDot::Dotted => labels::MSG_DOTTED_DOT_NAME,
            StepDot::Triplet => labels::MSG_TRIPLET_DOT_NAME,
        }
    }
}
