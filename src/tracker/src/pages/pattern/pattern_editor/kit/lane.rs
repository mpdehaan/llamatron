// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lanes under a kit pattern's grid, each a value of the hits of one voice.

use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::kit_hits::KitHit;
use llamatron_model::schema::tables::limits::{MAX_PROBABILITY, MIN_PROBABILITY};
use llamatron_model::schema::tables::pattern_rows::row_label;
use llamatron_strings::{messages, shown};

use crate::prelude::*;

const VELOCITY_STRIDE: i64 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum KitLane {
    Velocity,
    Accent,
    Chance,
}

pub(super) const LANES: [KitLane; 3] = [KitLane::Velocity, KitLane::Accent, KitLane::Chance];

impl KitLane {
    pub(super) fn index(self) -> usize {
        LANES.iter().position(|lane| *lane == self).unwrap_or(0)
    }

    pub(super) fn label(self) -> String {
        match self {
            KitLane::Velocity => row_label(PatternRowWords::VELOCITY).to_string(),
            KitLane::Accent => row_label(PatternRowWords::ACCENT).to_string(),
            KitLane::Chance => labels::MSG_CHANCE_LANE.to_string(),
        }
    }

    pub(super) fn title(self) -> &'static str {
        match self {
            KitLane::Chance => messages::MSG_HIT_CHANCE_TITLE,
            KitLane::Velocity | KitLane::Accent => messages::MSG_HIT_VELOCITY_TITLE,
        }
    }

    /// The lowest and the highest number of the lane.
    pub(super) fn range(self) -> (i64, i64) {
        match self {
            KitLane::Chance => (MIN_PROBABILITY, MAX_PROBABILITY),
            KitLane::Velocity | KitLane::Accent => (MIN_VELOCITY, MAX_VELOCITY),
        }
    }

    /// How far one press of `[` or `]` moves the lane's number.
    pub(super) fn stride(self) -> i64 {
        match self {
            KitLane::Chance => 1,
            KitLane::Velocity | KitLane::Accent => VELOCITY_STRIDE,
        }
    }

    pub(super) fn number(self, hit: KitHit) -> i64 {
        match self {
            KitLane::Chance => hit.chance.unwrap_or(MAX_PROBABILITY),
            KitLane::Velocity | KitLane::Accent => hit.velocity,
        }
    }

    /// A hit with the lane's number changed to one in its range; a chance of 100 percent is no chance at all.
    pub(super) fn with_number(self, hit: KitHit, number: i64) -> KitHit {
        match self {
            KitLane::Chance => {
                KitHit { chance: (number < MAX_PROBABILITY).then_some(number), ..hit }
            }
            KitLane::Velocity | KitLane::Accent => KitHit { velocity: number, ..hit },
        }
    }

    pub(super) fn cell(self, hit: KitHit) -> String {
        match self {
            KitLane::Velocity => hit.velocity.to_string(),
            KitLane::Accent if hit.accent => marks::MSG_TOGGLE_ON.to_string(),
            KitLane::Accent => String::new(),
            KitLane::Chance => hit.chance.map_or(String::new(), shown::percent),
        }
    }
}
