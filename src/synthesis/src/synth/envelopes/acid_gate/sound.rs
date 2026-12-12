// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The acid gate: the acid bass's envelopes, its accent swelling the amp and sweeping the filter through a capacitor.

use crate::dsp::MAX_VELOCITY;
use crate::synth::envelopes::{
    EnvelopeMemory, EnvelopeState, NoteTime, ACCENT_ATTACK, ACCENT_DEEPER, ACCENT_LOUDER,
    CHARGE_SECONDS, CHARGE_STEP, END_FADE, ENV_MOD_SHARE, T60,
};

/// The acid gate: how much an accent swells the note and how loud a step must be to be one, how far an accent sweeps
/// the filter, how fast the accent and the note decay, the soft attack of an unaccented note, and the filter's
/// resonance, which deepens the accent's sweep. Built by the gate's object (`settings.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct AcidGate {
    pub(super) accent: f64,
    pub(super) threshold: f64,
    pub(super) sweep: f64,
    pub(super) accent_decay: f64,
    pub(super) amp_decay: f64,
    pub(super) soft_attack: f64,
    pub(super) resonance: f64,
}

impl AcidGate {
    /// Start a note from what the instrument's gate remembers, its charge falling away since the last: an accented
    /// note charges it, and returns the accent's extra filter depth and its short decay.
    pub(crate) fn start(
        &self,
        memory: &mut EnvelopeMemory,
        velocity: f64,
        seconds: f64,
    ) -> (EnvelopeState, f64, Option<f64>) {
        let mut state = EnvelopeState::default();
        let accented = (velocity * MAX_VELOCITY).round() >= self.threshold;
        memory.charge *= (-(seconds - memory.charged_at) / CHARGE_SECONDS).exp();
        memory.charged_at = seconds;
        state.accented = accented;
        if !accented {
            return (state, 0.0, None);
        }
        memory.charge = (memory.charge + CHARGE_STEP * self.sweep * self.resonance).min(1.0);
        let depth = ACCENT_DEEPER * self.accent + memory.charge * ENV_MOD_SHARE;
        (state, depth, Some(self.accent_decay))
    }

    /// The gate's level at a time into its note.
    pub(crate) fn level(&self, state: &mut EnvelopeState, note: NoteTime) -> f64 {
        let AcidGate { accent, accent_decay, amp_decay, soft_attack, .. } = *self;
        let age = note.age;
        let mut level = if state.accented {
            let swell = 1.0 + ACCENT_LOUDER * accent * (-age * (T60 / accent_decay)).exp();
            (age / ACCENT_ATTACK).min(1.0) * (-age / amp_decay).exp() * swell
        } else {
            (age / soft_attack).min(1.0) * (-age / amp_decay).exp()
        };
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
    use crate::dsp::{MAX_VELOCITY, MILLISECONDS_A_SECOND};
    use crate::synth::envelopes::compiled;
    use crate::synth::envelopes::testing::spec;

    /// An acid gate's accented note swells above an unaccented one, and both decay over the amp decay.
    #[test]
    fn an_accented_acid_note_swells_above_an_unaccented_one() {
        let (accented_from, resonance) = (110, 0.5);
        let part = compiled(
            &spec(&[
                (spec::TYPE, Data::text(spec::ACID_GATE)),
                (spec::ACCENT_THRESHOLD, Data::whole(accented_from)),
            ]),
            resonance,
        );
        let peak_of = |velocity: f64| {
            let mut memory = EnvelopeMemory::default();
            let (mut state, _, _) = part.start(&mut memory, velocity / MAX_VELOCITY, 0.0);
            let fifth_of_a_second = 200;
            (0..fifth_of_a_second)
                .map(|ms| {
                    part.level(
                        &mut state,
                        NoteTime { age: ms as f64 / MILLISECONDS_A_SECOND, released: None },
                        None,
                    )
                })
                .fold(0.0_f64, f64::max)
        };
        let (soft, accented) = (90.0, 120.0);
        let swells = 1.1;
        assert!(
            peak_of(accented) > peak_of(soft) * swells,
            "{} against {}",
            peak_of(accented),
            peak_of(soft)
        );
    }
}
