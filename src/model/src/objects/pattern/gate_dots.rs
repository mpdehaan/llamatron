// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a step's Dot row makes of its gate: dotted or a triplet, what each multiplies the gate by, and how long the note
//! then sounds.

use llamatron_core::data::Data;
use llamatron_core::editing::plain::FINEST_NUMBER;
use llamatron_math::Rational;

use crate::file::constants::file_format;
use crate::objects::pattern::rows::MAX_GATE;
use crate::schema::validation::written_length;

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
    fn multiplier(self) -> Rational {
        match self {
            GateDot::Dotted => Rational::new(DOTTED.0, DOTTED.1),
            GateDot::Triplet => Rational::new(TRIPLET.0, TRIPLET.1),
        }
    }
}

/// How long a step's note sounds where no tie holds it: its gate, to the nearest millionth, or one step where it has
/// none that it can take, made dotted or a triplet by its dot.
pub fn dotted_gate(gate: Option<&Data>, dot: Option<GateDot>, step_size: Rational) -> Rational {
    let length = gate
        .and_then(|gate| written_length(gate, Rational::whole(i128::from(MAX_GATE))).ok())
        .map_or(step_size, |gate| gate.limit_denominator(FINEST_NUMBER));
    dot.map_or(length, |dot| length * dot.multiplier())
}
