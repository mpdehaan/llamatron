// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a player sits against the beat, played through the Timing generator: every eighth pushed early or laid back
//! by a share of a step, as the player's type says.

use llamatron_model::file::data::Data;
use llamatron_model::objects::named::GeneratorSettings;
use llamatron_names::generator_names::{
    DRAG_AMOUNT, DRAG_STEP, DRAG_STEPS, RUSH_AMOUNT, RUSH_STEP, RUSH_STEPS, TIMING,
};

use crate::band::PlayerType;

/// The length of each step of a Timing row: an eighth, so that the one step of the row covers every eighth.
const EIGHTH: &str = "1/8";
/// How far the busy player and the show-off push ahead, and the melodic player and the one who leaves most out lay
/// back, in percent of an eighth.
const PUSHED: i64 = 6;
const SHOWN_OFF: i64 = 8;
const LAID_BACK: i64 = 6;
const WELL_BACK: i64 = 10;

/// Which way a player leans against the beat, and by how much, in percent of an eighth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lean {
    Ahead(i64),
    Behind(i64),
}

impl PlayerType {
    /// Where the type sits against the beat, or None for one who plays on it.
    pub fn lean(self) -> Option<Lean> {
        match self {
            PlayerType::Anchors => None,
            PlayerType::Busy => Some(Lean::Ahead(PUSHED)),
            PlayerType::ShowsOff => Some(Lean::Ahead(SHOWN_OFF)),
            PlayerType::Melodic => Some(Lean::Behind(LAID_BACK)),
            PlayerType::LeavesMostOut => Some(Lean::Behind(WELL_BACK)),
        }
    }
}

/// The Timing that plays a lean on every eighth, or None where Timing is not offered.
pub fn timing_for(lean: Lean) -> Option<GeneratorSettings> {
    let mut timing = GeneratorSettings::of_kind(TIMING)?;
    let (steps, step, amount, share) = match lean {
        Lean::Ahead(share) => (RUSH_STEPS, RUSH_STEP, RUSH_AMOUNT, share),
        Lean::Behind(share) => (DRAG_STEPS, DRAG_STEP, DRAG_AMOUNT, share),
    };
    timing.set_written(steps, Some(Data::List(vec![Data::Bool(true)])));
    timing.set_written(step, Some(Data::text(EIGHTH)));
    timing.set_written(amount, Some(Data::whole(share)));
    Some(timing)
}
