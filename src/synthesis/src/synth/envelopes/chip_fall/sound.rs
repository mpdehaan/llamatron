// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The level of the chip's falling envelope.

use crate::synth::envelopes::{EnvelopeState, NoteTime, CHIP_FADE, CHIP_LEVELS, SHORTEST_ATTACK};

const QUARTER_FRAMES_A_SECOND: f64 = 240.0;
const LEVELS_A_LOOP: f64 = CHIP_LEVELS + 1.0;

/// The falling envelope as it plays, built by its object (`settings.rs`): its pace, and whether it falls once or loops.
pub struct ChipFall {
    pub(super) pace: f64,
    pub(super) repeat: Repeat,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Repeat {
    Once,
    Loop,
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
