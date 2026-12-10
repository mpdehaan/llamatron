// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Chip steps: the handheld chip's volume envelope, sixteen levels stepped at its pace, up or down.

use llamatron_core::data::Data;

use crate::constants::{file_format, spec};
use crate::synth::envelopes::{
    number, word, EnvelopePart, EnvelopeState, NoteTime, CHIP_FADE, CHIP_LEVELS, CHIP_TICKS,
    SHORTEST_ATTACK,
};

/// The level, of the chip's sixteen, chip steps start at where the spec names none.
const DEFAULT_START_LEVEL: f64 = 15.0;

/// Chip steps from its spec.
/// The chip's stepped envelope: the level it starts at, how many ticks each step takes, and whether it steps up.
#[derive(Clone, Debug, PartialEq)]
pub struct ChipSteps {
    start_level: f64,
    pace: f64,
    up: bool,
}

pub fn compiled(spec: &Data) -> EnvelopePart {
    EnvelopePart::ChipSteps(ChipSteps {
        start_level: number(spec, spec::START_LEVEL, DEFAULT_START_LEVEL),
        pace: number(spec, spec::LEVEL_PACE, 0.0),
        up: word(spec, spec::LEVEL_DIRECTION, file_format::ChipDirection::DOWN)
            == file_format::ChipDirection::UP,
    })
}

impl ChipSteps {
    /// The envelope's level at a time into its note.
    pub fn level(&self, state: &mut EnvelopeState, note: NoteTime) -> f64 {
        let ChipSteps { start_level, pace, up } = *self;
        let mut level = start_level;
        if pace > 0.0 {
            let moved = (note.age * CHIP_TICKS / pace).floor();
            level = if up { (level + moved).min(CHIP_LEVELS) } else { (level - moved).max(0.0) };
        }
        if level == 0.0 && (pace > 0.0 || start_level == 0.0) && !up {
            state.done = true;
        }
        // The chip's first level eased in over the shortest attack, so that a note's start does not click; its steps after are
        // the chip's own.
        let mut out = level / CHIP_LEVELS * (note.age / SHORTEST_ATTACK).min(1.0);
        if let Some(released) = note.released {
            let since = note.age - released;
            out *= (1.0 - since / CHIP_FADE).clamp(0.0, 1.0);
            if since >= CHIP_FADE {
                state.done = true;
            }
        }
        out
    }
}
