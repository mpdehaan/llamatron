// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Chip steps: the handheld chip's volume envelope, sixteen levels stepped at its pace, up or down.

use crate::synth::envelopes::{
    EnvelopeState, NoteTime, CHIP_FADE, CHIP_LEVELS, CHIP_TICKS, SHORTEST_ATTACK,
};

/// The chip's stepped envelope as it plays, built by its object (`settings.rs`): the level it starts at, how many ticks
/// each step takes, and whether it steps up.
#[derive(Clone, Debug, PartialEq)]
pub struct ChipSteps {
    pub(super) start_level: f64,
    pub(super) pace: f64,
    pub(super) up: bool,
}

impl ChipSteps {
    /// The envelope's level at a time into its note.
    pub(crate) fn level(&self, state: &mut EnvelopeState, note: NoteTime) -> f64 {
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

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::synth::envelopes::compiled;
    use crate::synth::envelopes::testing::{play, spec, CHIP_TOP_LEVEL};

    /// Chip steps fall a sixteenth of the way at each tick of their pace, never between, and end at nothing.
    #[test]
    fn chip_steps_fall_in_sixteen_steps() {
        let (pace, heard_seconds, tolerance) = (2, 2.0, 1e-9);
        let part = compiled(
            &spec(&[
                (spec::TYPE, Data::text(spec::CHIP_STEPS)),
                (spec::START_LEVEL, Data::whole(CHIP_TOP_LEVEL)),
                (spec::LEVEL_PACE, Data::whole(pace)),
            ]),
            0.0,
        );
        let (levels, done) = play(&part, None, heard_seconds);
        assert!(
            levels.iter().all(
                |level| ((level * CHIP_LEVELS).round() - level * CHIP_LEVELS).abs() < tolerance
            ),
            "steps only"
        );
        // Its first level is eased in over the shortest attack, so the millisecond after the start holds it.
        assert!(levels[1] == 1.0 && *levels.last().expect("a last level") == 0.0 && done);
    }
}
