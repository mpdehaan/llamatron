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
    pub fn start(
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
    pub fn level(&self, state: &mut EnvelopeState, note: NoteTime) -> f64 {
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
