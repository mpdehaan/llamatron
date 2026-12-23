// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How long a step's note sounds by its gate and its dot, and the gate and the dot that make a note last a length.

use llamatron_core::data::Data;
use llamatron_core::editing::plain::FINEST_NUMBER;
use llamatron_math::Rational;

use crate::objects::choices::step_dot::StepDot;
use crate::objects::pattern::rows::MAX_GATE;
use crate::schema::validation::written_length;

/// The gate that makes a note last a length, with its dot: the length itself, or, where it is longer than the longest
/// gate, the gate that lasts it dotted.
pub(super) fn gate_lasting(length: Rational) -> (Rational, Option<StepDot>) {
    if length <= Rational::whole(i128::from(MAX_GATE)) {
        return (length, None);
    }
    (length / StepDot::Dotted.multiplier(), Some(StepDot::Dotted))
}

/// How long a step's note sounds where no tie holds it: its gate, to the nearest millionth, or one step where it has
/// none that it can take, made dotted or a triplet by its dot.
pub fn dotted_gate(gate: Option<&Data>, dot: Option<StepDot>, step_size: Rational) -> Rational {
    let length = gate
        .and_then(|gate| written_length(gate, Rational::whole(i128::from(MAX_GATE))).ok())
        .map_or(step_size, |gate| gate.limit_denominator(FINEST_NUMBER));
    dot.map_or(length, |dot| length * dot.multiplier())
}
