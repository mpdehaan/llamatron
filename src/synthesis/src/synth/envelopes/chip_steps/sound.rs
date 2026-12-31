// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The level of Chip steps at each moment of a note.

use crate::synth::envelopes::{EnvelopeState, NoteTime, SHORTEST_ATTACK};

const LOUDEST_LEVEL: f64 = 15.0;
/// How many levels a loop goes through, silence included.
const LEVELS_A_LOOP: f64 = LOUDEST_LEVEL + 1.0;
/// How long a released note takes to fade, in seconds.
const RELEASE_FADE: f64 = 0.005;

/// The stepped envelope as it plays: how many seconds it takes, 0 where it is held at full.
#[derive(Clone, Debug, PartialEq)]
pub struct ChipSteps {
    pub(super) seconds: f64,
    pub(super) up: bool,
    pub(super) repeat: Repeat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Repeat {
    Once,
    Loop,
}

impl ChipSteps {
    // The falling levels and the loop are after Mesen2 by Sour, GPL-3.0 (ApuEnvelope), as CHIP_TABLES.md records it.
    pub(crate) fn level(&self, state: &mut EnvelopeState, note: NoteTime) -> f64 {
        if self.seconds == 0.0 {
            return eased(LOUDEST_LEVEL, state, note);
        }
        let moved = (note.age * LOUDEST_LEVEL / self.seconds).floor();
        let steps = match self.repeat {
            Repeat::Once => moved.min(LOUDEST_LEVEL),
            Repeat::Loop => moved % LEVELS_A_LOOP,
        };
        let level = if self.up { steps } else { LOUDEST_LEVEL - steps };
        if level == 0.0 && !self.up && self.repeat == Repeat::Once {
            state.done = true;
        }
        eased(level, state, note)
    }
}

/// A level as a share of the loudest, eased in from where a restruck note's last had reached, so that a note's start
/// does not click, and faded to silence once the note is released, the envelope done then.
fn eased(level: f64, state: &mut EnvelopeState, note: NoteTime) -> f64 {
    let rise = (note.age / SHORTEST_ATTACK).min(1.0);
    let mut out = level / LOUDEST_LEVEL * rise + state.start_level * (1.0 - rise);
    if let Some(released) = note.released {
        let since = note.age - released;
        out *= (1.0 - since / RELEASE_FADE).clamp(0.0, 1.0);
        if since >= RELEASE_FADE {
            state.done = true;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::synth::envelopes::compiled;
    use crate::synth::envelopes::testing::{play, spec};

    /// Half a second, in the setting's 64ths, and how long each test plays.
    const LENGTH: i64 = 32;
    const HEARD_SECONDS: f64 = 2.0;

    fn played(repeats: bool) -> (Vec<f64>, bool) {
        let part = compiled(&spec(&[
            (spec::TYPE, Data::text(spec::CHIP_STEPS)),
            (spec::LENGTH, Data::whole(LENGTH)),
            (spec::LOOP, Data::Bool(repeats)),
        ]));
        play(&part, None, HEARD_SECONDS)
    }

    #[test]
    fn chip_steps_fall_in_sixteen_steps() {
        let (once, tolerance) = (false, 1e-9);
        let (levels, done) = played(once);
        assert!(
            levels.iter().all(|level| {
                let steps = level * LOUDEST_LEVEL;
                (steps.round() - steps).abs() < tolerance
            }),
            "steps only"
        );
        // The first level is eased in over the shortest attack, so the note is at full a millisecond after it starts.
        assert!(levels[1] == 1.0 && *levels.last().expect("a last level") == 0.0 && done);
    }

    #[test]
    fn looped_chip_steps_never_end() {
        let looped = true;
        let (levels, done) = played(looped);
        let last_second = &levels[levels.len() / 2..];
        assert!(!done && last_second.contains(&1.0) && last_second.contains(&0.0));
    }
}
