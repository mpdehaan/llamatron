// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The figure that a component is drawn by where no curve could show its settings: what the component stands for, beside
//! blocks in three shades that mean nothing but are the same for the same settings, each block's shade worked out from
//! some of the settings, so that a small change changes a few blocks and a large one more.

use std::f64::consts::TAU;

use llamatron_core::data::Data;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;

use crate::dsp::{Random, HALF};

/// What a figure's component stands for, which a front end draws beside its blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Portrait {
    /// A computer whose screen is a face.
    TalkingComputer,
    /// A robot whose antenna gives off rings.
    RobotWithAntenna,
    /// A tin robot wound by a key.
    WindUpRobot,
}

/// How a component is drawn by a figure: its portrait, by the component's data.
#[derive(Clone, Copy)]
pub struct FigurePlan {
    pub(crate) portrait: fn(&Data) -> Portrait,
}

/// The shade of a block of a figure, a clear one the ground it is drawn on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockShade {
    Clear,
    Light,
    Middle,
    Dark,
}

/// A figure: its portrait, and its rows of blocks from the top, each the same from the left and from the right.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Figure {
    pub portrait: Portrait,
    pub blocks: Vec<Vec<BlockShade>>,
}

/// How many blocks a figure has across and down.
pub const FIGURE_BLOCKS: usize = 8;
/// The shades by how much of a block's level is under them.
const SHADES: [BlockShade; 4] =
    [BlockShade::Clear, BlockShade::Light, BlockShade::Middle, BlockShade::Dark];
/// How far a setting moved over its whole range turns a block's level, in radians, one drawn for each block and
/// setting: half of the settings leave a block alone.
const PULLS: [f64; 6] = [0.0, 0.0, 0.0, 2.2, -2.2, 4.0];

impl Figure {
    /// The figure of a component's settings, each a share of its range.
    pub(crate) fn new(portrait: Portrait, settings: &[f64]) -> Figure {
        let row = |down: usize| {
            let half: Vec<BlockShade> = (0..FIGURE_BLOCKS / 2)
                .map(|across| block_shade(down * FIGURE_BLOCKS + across, settings))
                .collect();
            half.iter().chain(half.iter().rev()).copied().collect()
        };
        Figure { portrait, blocks: (0..FIGURE_BLOCKS).map(row).collect() }
    }
}

/// The shade of a block, by its number, for some settings.
fn block_shade(number: usize, settings: &[f64]) -> BlockShade {
    let mut random = Random::new(number as u64);
    let start = TAU * random.uniform();
    let pull = |setting: &f64| {
        let drawn = (random.uniform() * PULLS.len() as f64) as usize;
        PULLS[drawn] * setting
    };
    let turn: f64 = settings.iter().map(pull).sum();
    let level = HALF + HALF * (start + turn).sin();
    SHADES[((level * SHADES.len() as f64) as usize).min(SHADES.len() - 1)]
}

/// Where the value of a row is in its range, from 0 at its first choice or lowest number to 1 at its last or highest,
/// a switch at either end; at its start where the value has no range.
pub(crate) fn share_of_range(row: &ResolvedRow) -> f64 {
    let share = |place: f64, (low, high): (i64, i64)| {
        (place - low as f64) / high.saturating_sub(low).max(1) as f64
    };
    if let Some((place, ends)) = row.choice_place() {
        return share(place as f64, ends);
    }
    match (row.played(), row.range) {
        (PlainValue::Whole(number), Some(range)) => share(*number as f64, range),
        (PlainValue::Exact(number), Some(range)) => share(number.to_float(), range),
        (PlainValue::Flag(true), _) => 1.0,
        _ => 0.0,
    }
}
