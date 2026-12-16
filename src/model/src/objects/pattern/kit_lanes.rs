// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lanes under a kit pattern's grid, each a value of the hits of one voice.

use llamatron_midi::{MAX_VELOCITY, MIN_VELOCITY};
use llamatron_strings::{labels, marks, messages, shown};

use crate::file::constants::file_format::PatternRowWords;
use crate::objects::pattern::kit_hits::{HitVelocity, KitHit, NEW_HIT};
use crate::objects::pattern::rows::{row_label, MAX_PROBABILITY, MIN_PROBABILITY};

const VELOCITY_STRIDE: i64 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KitLane {
    Velocity,
    Accent,
    Chance,
}

pub const LANES: [KitLane; 3] = [KitLane::Velocity, KitLane::Accent, KitLane::Chance];

impl KitLane {
    pub fn index(self) -> usize {
        LANES.iter().position(|lane| *lane == self).unwrap_or(0)
    }

    pub fn label(self) -> String {
        match self {
            KitLane::Velocity => row_label(PatternRowWords::VELOCITY).to_string(),
            KitLane::Accent => row_label(PatternRowWords::ACCENT).to_string(),
            KitLane::Chance => labels::MSG_CHANCE_LANE.to_string(),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            KitLane::Chance => messages::MSG_HIT_CHANCE_TITLE,
            KitLane::Velocity | KitLane::Accent => messages::MSG_HIT_VELOCITY_TITLE,
        }
    }

    /// The lowest and the highest number of the lane.
    pub fn range(self) -> (i64, i64) {
        match self {
            KitLane::Chance => (MIN_PROBABILITY, MAX_PROBABILITY),
            KitLane::Velocity | KitLane::Accent => (MIN_VELOCITY, MAX_VELOCITY),
        }
    }

    /// How far one press of `[` or `]` moves the lane's number.
    pub fn stride(self) -> i64 {
        match self {
            KitLane::Chance => 1,
            KitLane::Velocity | KitLane::Accent => VELOCITY_STRIDE,
        }
    }

    /// The hit's number in the lane; none for the velocity of a hit at the Default velocity.
    pub fn number(self, hit: KitHit) -> Option<i64> {
        match (self, hit.velocity) {
            (KitLane::Chance, _) => Some(hit.chance.unwrap_or(MAX_PROBABILITY)),
            (KitLane::Velocity | KitLane::Accent, HitVelocity::Own(velocity)) => Some(velocity),
            (KitLane::Velocity | KitLane::Accent, HitVelocity::Default) => None,
        }
    }

    /// A hit with the lane's number changed to one in its range; a chance of 100 percent is no chance at all.
    pub fn with_number(self, hit: KitHit, number: i64) -> KitHit {
        match self {
            KitLane::Chance => {
                KitHit { chance: (number < MAX_PROBABILITY).then_some(number), ..hit }
            }
            KitLane::Velocity | KitLane::Accent => {
                KitHit { velocity: HitVelocity::Own(number), ..hit }
            }
        }
    }

    /// The hit a change of the lane's number acts on: the step's, or a new hit where a chance or a velocity set on a
    /// step with none puts one (2570 A, 3256); none for the Accent lane on a step with no hit.
    pub fn edited_hit(self, hit: Option<KitHit>) -> Option<KitHit> {
        match self {
            KitLane::Velocity | KitLane::Chance => Some(hit.unwrap_or(NEW_HIT)),
            KitLane::Accent => hit,
        }
    }

    /// The hit's number as its cell in the lane shows it: a velocity of its own, or "?" for the Default velocity; the
    /// accent's mark; the chance in percent.
    pub fn cell(self, hit: KitHit) -> String {
        match self {
            KitLane::Velocity => match hit.velocity {
                HitVelocity::Default => marks::MSG_INHERITED_CELL.to_string(),
                HitVelocity::Own(velocity) => velocity.to_string(),
            },
            KitLane::Accent if hit.accent => marks::MSG_TOGGLE_ON.to_string(),
            KitLane::Accent => String::new(),
            KitLane::Chance => hit.chance.map_or(String::new(), shown::percent),
        }
    }
}
