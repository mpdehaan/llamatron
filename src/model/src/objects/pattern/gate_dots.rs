// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a step's Dot row makes of its gate: dotted or a triplet, and what each multiplies the gate by.

use llamatron_math::Rational;

use crate::file::constants::file_format;

/// What a dotted and a triplet gate are multiplied by, as numerator and denominator: half as long again, and two
/// thirds.
const DOTTED: (i128, i128) = (3, 2);
const TRIPLET: (i128, i128) = (2, 3);

/// What a step's Dot row makes of its gate: dotted or a triplet.
#[derive(Clone, Copy, Debug)]
pub enum GateDot {
    Dotted,
    Triplet,
}

impl GateDot {
    /// The Dot a Dot row's symbol names, or None for a symbol that is none of a Dot row's.
    pub fn named(symbol: &str) -> Option<GateDot> {
        match symbol {
            file_format::GateModifier::DOTTED => Some(GateDot::Dotted),
            file_format::GateModifier::TRIPLET => Some(GateDot::Triplet),
            _ => None,
        }
    }

    /// What the Dot multiplies a step's gate by.
    pub fn multiplier(self) -> Rational {
        match self {
            GateDot::Dotted => Rational::new(DOTTED.0, DOTTED.1),
            GateDot::Triplet => Rational::new(TRIPLET.0, TRIPLET.1),
        }
    }
}

/// What a step's gate is multiplied by when its Dot row makes it dotted or a triplet.
pub fn gate_modifier(symbol: &str) -> Option<Rational> {
    GateDot::named(symbol).map(GateDot::multiplier)
}
