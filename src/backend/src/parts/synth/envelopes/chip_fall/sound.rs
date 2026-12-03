// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The level of the chip's falling envelope.

use llamatron_names::spec;
use rmpv::Value;

use crate::parts::synth::envelopes::{
    EnvelopePart, EnvelopeState, NoteTime, CHIP_FADE, CHIP_LEVELS, SHORTEST_ATTACK,
};
use crate::protocol::values::{is_on, number};

const QUARTER_FRAMES_A_SECOND: f64 = 240.0;
const DEFAULT_PACE: f64 = 15.0;
const LEVELS_A_LOOP: f64 = CHIP_LEVELS + 1.0;

pub struct ChipFall {
    pace: f64,
    repeat: Repeat,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Repeat {
    Once,
    Loop,
}

pub fn compiled(spec: &Value) -> EnvelopePart {
    EnvelopePart::ChipFall(ChipFall {
        pace: number(spec, spec::LEVEL_PACE, DEFAULT_PACE),
        repeat: if is_on(spec, spec::LOOP) {
            Repeat::Loop
        } else {
            Repeat::Once
        },
    })
}

impl ChipFall {
    // After Mesen2 by Sour, GPL-3.0 (ApuEnvelope), as CHIP_TABLES.md records it.
    pub fn level(&self, state: &mut EnvelopeState, note: NoteTime) -> f64 {
        let steps = (note.age * QUARTER_FRAMES_A_SECOND / (self.pace + 1.0)).floor();
        let level = match self.repeat {
            Repeat::Once => (CHIP_LEVELS - steps).max(0.0),
            Repeat::Loop => CHIP_LEVELS - steps % LEVELS_A_LOOP,
        };
        if level == 0.0 && self.repeat == Repeat::Once {
            state.done = true;
        }
        // The first level is eased in, so that a note's start does not click.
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
