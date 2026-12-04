// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lanes under a kit pattern's grid, each a value of the hits of one voice.

use llamatron_model::objects::kit_hits::KitHit;
use llamatron_model::schema::tables::limits::{MAX_PROBABILITY, MIN_PROBABILITY};
use llamatron_names::file_format::Row;
use llamatron_names::midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_strings::{labels, marks, messages, shown};

use crate::document::settings::named_in;

const VELOCITY_STRIDE: i64 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lane {
    Velocity,
    Accent,
    Chance,
}

pub(super) const LANES: [Lane; 3] = [Lane::Velocity, Lane::Accent, Lane::Chance];

impl Lane {
    pub(super) fn index(self) -> usize {
        LANES.iter().position(|lane| *lane == self).unwrap_or(0)
    }

    pub(super) fn label(self) -> String {
        match self {
            Lane::Velocity => named_in(labels::MSG_ROW_LABELS, Row::VELOCITY),
            Lane::Accent => named_in(labels::MSG_ROW_LABELS, Row::ACCENT),
            Lane::Chance => labels::MSG_CHANCE_LANE.to_string(),
        }
    }

    pub(super) fn title(self) -> &'static str {
        match self {
            Lane::Chance => messages::MSG_HIT_CHANCE_TITLE,
            Lane::Velocity | Lane::Accent => messages::MSG_HIT_VELOCITY_TITLE,
        }
    }

    /// The lowest and the highest number of the lane.
    pub(super) fn range(self) -> (i64, i64) {
        match self {
            Lane::Chance => (MIN_PROBABILITY, MAX_PROBABILITY),
            Lane::Velocity | Lane::Accent => (MIN_VELOCITY, MAX_VELOCITY),
        }
    }

    /// How far one press of `[` or `]` moves the lane's number.
    pub(super) fn stride(self) -> i64 {
        match self {
            Lane::Chance => 1,
            Lane::Velocity | Lane::Accent => VELOCITY_STRIDE,
        }
    }

    pub(super) fn number(self, hit: KitHit) -> i64 {
        match self {
            Lane::Chance => hit.chance.unwrap_or(MAX_PROBABILITY),
            Lane::Velocity | Lane::Accent => hit.velocity,
        }
    }

    /// A hit with the lane's number changed to one in its range; a chance of 100 percent is no chance at all.
    pub(super) fn with_number(self, hit: KitHit, number: i64) -> KitHit {
        match self {
            Lane::Chance => KitHit {
                chance: (number < MAX_PROBABILITY).then_some(number),
                ..hit
            },
            Lane::Velocity | Lane::Accent => KitHit {
                velocity: number,
                ..hit
            },
        }
    }

    pub(super) fn cell(self, hit: KitHit) -> String {
        match self {
            Lane::Velocity => hit.velocity.to_string(),
            Lane::Accent if hit.accent => marks::MSG_TOGGLE_ON.to_string(),
            Lane::Accent => String::new(),
            Lane::Chance => hit.chance.map_or(String::new(), shown::percent),
        }
    }
}
