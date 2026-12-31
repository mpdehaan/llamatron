// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The notes that lead a figure into the root of the next chord.

use llamatron_model::objects::choices::figure::LeadIn;
use llamatron_model::values::scale::Scale;

const RUN_NOTES: usize = 3;
/// For a chord that is shorter than a bar.
const SHORT_RUN_NOTES: usize = 2;

/// The side of the root that the line comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LeadInSide {
    Below,
    Above,
}

impl LeadInSide {
    pub(super) fn from_last_note(last: i64, root: i64) -> LeadInSide {
        if last <= root {
            LeadInSide::Below
        } else {
            LeadInSide::Above
        }
    }

    pub(super) fn other(self) -> LeadInSide {
        match self {
            LeadInSide::Below => LeadInSide::Above,
            LeadInSide::Above => LeadInSide::Below,
        }
    }

    fn half_step(self) -> i64 {
        match self {
            LeadInSide::Below => -1,
            LeadInSide::Above => 1,
        }
    }
}

pub(super) fn count_of(kind: LeadIn, lasts_a_bar: bool) -> usize {
    match kind {
        LeadIn::Off => 0,
        LeadIn::HalfStep | LeadIn::ScaleStep => 1,
        LeadIn::Run if lasts_a_bar => RUN_NOTES,
        LeadIn::Run => SHORT_RUN_NOTES,
    }
}

/// The pitches in the order they play, the last one next to the root.
pub(super) fn pitches_into(
    root: i64,
    side: LeadInSide,
    (kind, count): (LeadIn, usize),
    scale: Option<&Scale>,
) -> Vec<i64> {
    let scale = scale.filter(|_| kind != LeadIn::HalfStep);
    let mut pitches: Vec<i64> = Vec::with_capacity(count);
    let mut from = root;
    for _ in 0..count {
        from = neighbor(from, side.half_step(), scale);
        pitches.push(from);
    }
    pitches.reverse();
    pitches
}

/// The next note of the scale in a direction, or the next half step without a scale.
fn neighbor(from: i64, half_step: i64, scale: Option<&Scale>) -> i64 {
    let mut next = from + half_step;
    if let Some(scale) = scale {
        while !scale.scale_type().shape().contains(&scale.half_steps_above_root(next)) {
            next += half_step;
        }
    }
    next
}
