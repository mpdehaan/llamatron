// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The acid gate: the acid bass's envelope, its accent swelling the amp. What an accent does to the filter is a Mod
//! Matrix route a person sets up, never the gate's own.

use crate::dsp::MAX_VELOCITY;
use crate::synth::envelopes::{
    EnvelopeState, NoteTime, StruckNote, ACCENT_ATTACK, ACCENT_LOUDER, END_FADE, T60,
};

/// The acid gate: how much an accent swells the note and how loud a step must be to be one, how fast the accent and the
/// note decay, and the soft attack of an unaccented note. Built by the gate's object (`settings.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct AcidGate {
    pub(super) accent: f64,
    pub(super) threshold: f64,
    pub(super) accent_decay: f64,
    pub(super) amp_decay: f64,
    pub(super) soft_attack: f64,
}

impl AcidGate {
    /// Start a note, accented where the note is or where its velocity reaches the gate's threshold.
    pub(crate) fn start(&self, note: StruckNote) -> EnvelopeState {
        let is_loud = (note.velocity * MAX_VELOCITY).round() >= self.threshold;
        let accented = note.accent || is_loud;
        EnvelopeState { accented, ..EnvelopeState::default() }
    }

    /// The gate's level at a time into its note, its attack rising from where a restruck note's last had reached.
    pub(crate) fn level(&self, state: &mut EnvelopeState, note: NoteTime) -> f64 {
        let AcidGate { accent, accent_decay, amp_decay, soft_attack, .. } = *self;
        let age = note.age;
        let (rise, shaped) = if state.accented {
            let swell = 1.0 + ACCENT_LOUDER * accent * (-age * (T60 / accent_decay)).exp();
            let rise = (age / ACCENT_ATTACK).min(1.0);
            (rise, rise * (-age / amp_decay).exp() * swell)
        } else {
            let rise = (age / soft_attack).min(1.0);
            (rise, rise * (-age / amp_decay).exp())
        };
        let mut level = shaped + state.start_level * (1.0 - rise);
        if let Some(released) = note.released {
            let since = age - released;
            level *= (1.0 - since / END_FADE).clamp(0.0, 1.0);
            if since >= END_FADE {
                state.done = true;
            }
        }
        level
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;
    use crate::constants::spec;
    use crate::dsp::smoother::SETTLED;
    use crate::dsp::{MAX_VELOCITY, MILLISECONDS_A_SECOND};
    use crate::synth::envelopes::testing::{spec, struck};
    use crate::synth::envelopes::{compiled, EnvelopeMemory};

    /// An acid gate's accented note swells above an unaccented one, whether it is loud enough or its step accents it,
    /// and all decay over the amp decay.
    #[test]
    fn an_accented_acid_note_swells_above_an_unaccented_one() {
        let accented_from = 110;
        let part = compiled(&spec(&[
            (spec::TYPE, Data::text(spec::ACID_GATE)),
            (spec::ACCENT_THRESHOLD, Data::whole(accented_from)),
        ]));
        let peak_of = |note: StruckNote| {
            let mut state = part.start(&mut EnvelopeMemory::default(), note);
            let fifth_of_a_second = 200;
            (0..fifth_of_a_second)
                .map(|ms| {
                    part.level(
                        &mut state,
                        NoteTime { age: ms as f64 / MILLISECONDS_A_SECOND, released: None },
                        SETTLED,
                    )
                })
                .fold(0.0_f64, f64::max)
        };
        let (soft_velocity, loud_velocity) = (90.0, 120.0);
        let soft = struck(soft_velocity / MAX_VELOCITY, 0.0);
        let loud = struck(loud_velocity / MAX_VELOCITY, 0.0);
        let accented = StruckNote { accent: true, ..soft };
        let swells = 1.1;
        assert!(peak_of(loud) > peak_of(soft) * swells, "{} loud", peak_of(loud));
        assert_eq!(peak_of(accented), peak_of(loud), "an accented note swells as a loud one");
    }
}
