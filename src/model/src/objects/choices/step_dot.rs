// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a step's Dot cell does to its gate, and what it multiplies the gate by.

use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::Rational;

use crate::file::constants::file_format::GateModifier;

/// What a dotted and a triplet gate are multiplied by, as numerator and denominator: half as long again, and two
/// thirds.
const DOTTED: (i128, i128) = (3, 2);
const TRIPLET: (i128, i128) = (2, 3);

/// What a step's Dot cell does to its gate: dots it or makes it a triplet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepDot {
    Dotted,
    Triplet,
}

impl ClosedSet for StepDot {
    const ALL: &'static [StepDot] = &[StepDot::Dotted, StepDot::Triplet];
    const WORDS: &'static [&'static str] = &[GateModifier::DOTTED, GateModifier::TRIPLET];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl StepDot {
    /// What the dot multiplies a step's gate by.
    pub(crate) fn multiplier(self) -> Rational {
        match self {
            StepDot::Dotted => Rational::new(DOTTED.0, DOTTED.1),
            StepDot::Triplet => Rational::new(TRIPLET.0, TRIPLET.1),
        }
    }
}
