// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The acid gate: the acid bass's envelopes, its accent swelling the amp and sweeping the filter through a capacitor.

use llamatron_core::data::Data;

use crate::constants::spec;
use crate::dsp::MAX_VELOCITY;
use crate::synth::constants::part_values;
use crate::synth::envelopes::{
    number, word, EnvelopeMemory, EnvelopePart, EnvelopeState, NoteTime, Setting, ACCENT_ATTACK,
    ACCENT_DEEPER, ACCENT_LOUDER, CHARGE_SECONDS, CHARGE_STEP, END_FADE, ENV_MOD_SHARE,
    SHORTEST_ATTACK, SHORTEST_TIME, T60,
};

/// What an Acid gate takes where its spec names none: the accent's share and the velocity from which a note is
/// accented, the accent's sweep share and its decay in seconds, the amp's decay and the soft attack, in seconds.
const DEFAULT_ACCENT: f64 = 0.6;
const DEFAULT_ACCENT_THRESHOLD: f64 = 110.0;
const DEFAULT_ACCENT_SWEEP: f64 = 0.5;
const DEFAULT_ACCENT_DECAY: f64 = 0.2;
const DEFAULT_AMP_DECAY: f64 = 1.5;
const DEFAULT_SOFT_ATTACK: f64 = 0.003;

/// The acid gate from its spec; resonance is the filter's, which its capacitor is fed through.
/// The acid gate: how much an accent swells the note and how loud a step must be to be one, how far an accent sweeps
/// the filter, how fast the accent and the note decay, the soft attack of an unaccented note, and the filter's
/// resonance, which deepens the accent's sweep.
#[derive(Clone, Debug, PartialEq)]
pub struct AcidGate {
    accent: f64,
    threshold: f64,
    sweep: f64,
    accent_decay: f64,
    amp_decay: f64,
    soft_attack: f64,
    resonance: f64,
}

pub fn compiled(spec: &Data, resonance: f64) -> EnvelopePart {
    // On Stock the classic modifications play the circuit's own values, their defaults, whatever is written.
    let modded = word(spec, part_values::CIRCUIT, spec::STOCK) == part_values::MODDED;
    let modification = |setting: &Setting, otherwise: f64| {
        if modded {
            number(spec, setting.key, otherwise)
        } else {
            setting.default_read().unwrap_or(otherwise)
        }
    };
    EnvelopePart::AcidGate(AcidGate {
        accent: number(spec, spec::ACCENT, DEFAULT_ACCENT),
        threshold: number(spec, spec::ACCENT_THRESHOLD, DEFAULT_ACCENT_THRESHOLD),
        sweep: modification(&super::ACCENT_SWEEP, DEFAULT_ACCENT_SWEEP),
        accent_decay: modification(&super::ACCENT_DECAY, DEFAULT_ACCENT_DECAY).max(SHORTEST_TIME),
        amp_decay: modification(&super::AMP_DECAY, DEFAULT_AMP_DECAY).max(SHORTEST_TIME),
        soft_attack: modification(&super::SOFT_ATTACK, DEFAULT_SOFT_ATTACK).max(SHORTEST_ATTACK),
        resonance,
    })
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
