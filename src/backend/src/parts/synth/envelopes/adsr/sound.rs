// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The snappy ADSR, and the AR and ASR it reads as: attack, hold, decay, sustain and release, with its curves.

use llamatron_names::spec;

use crate::parts::synth::envelopes::{
    number, EnvelopePart, EnvelopeState, NoteTime, Value, CURVE_POWER, SHORTEST_ATTACK,
    SHORTEST_TIME, SILENT, SNAP_SPEED, STRAIGHT, SWELL_BEND, T60, TIMER_CURVE,
};

/// How far above full a timer's target stands, as a share, at the curve's timing; and a curve's percent.
const TIMER_TARGET_SHARE: f64 = 0.5;
const PERCENT: f64 = 100.0;

/// What an ADSR takes where its spec names none: its release, decay and attack in seconds, and its sustain level.
const DEFAULT_RELEASE: f64 = 0.2;
const DEFAULT_SUSTAIN: f64 = 0.6;
const DEFAULT_DECAY: f64 = 0.3;
const DEFAULT_ATTACK: f64 = 0.005;

/// How an envelope of the ADSR's sound shapes its note: every stage, an attack falling at once (the AR), or an attack
/// held at full while the key is (the ASR).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    EveryStage,
    Struck,
    Held,
}

/// An envelope of the ADSR's sound from its spec, shaped as its type is.
pub fn compiled(spec: &Value, shape: Shape) -> EnvelopePart {
    let struck = shape == Shape::Struck;
    let release = number(spec, spec::RELEASE, DEFAULT_RELEASE).max(SHORTEST_TIME) / T60;
    let mut sustain = number(spec, spec::SUSTAIN, DEFAULT_SUSTAIN);
    let mut decay = number(spec, spec::DECAY, DEFAULT_DECAY).max(SHORTEST_TIME) / T60;
    if struck {
        sustain = 0.0;
        decay = release;
    } else if shape == Shape::Held {
        // An ASR holds full while the key is held, and has no decay of its own: its release stands in.
        sustain = 1.0;
        decay = release;
    }
    let curve = number(spec, spec::ATTACK_CURVE, TIMER_CURVE);
    let target = (curve > STRAIGHT)
        .then(|| 1.0 + TIMER_TARGET_SHARE * (TIMER_CURVE / curve).powf(CURVE_POWER));
    let bend = (curve < -STRAIGHT).then(|| SWELL_BEND * -curve / PERCENT);
    EnvelopePart::Adsr {
        attack: number(spec, spec::ATTACK, DEFAULT_ATTACK).max(SHORTEST_ATTACK),
        hold: number(spec, spec::HOLD, 0.0),
        decay,
        sustain,
        release,
        snap: number(spec, spec::SNAP, 0.0),
        target,
        bend,
        struck,
    }
}

impl EnvelopePart {
    pub(crate) fn adsr_level(
        &self,
        state: &mut EnvelopeState,
        note: NoteTime,
        short: Option<f64>,
    ) -> f64 {
        let EnvelopePart::Adsr {
            release,
            struck,
            attack,
            ..
        } = self
        else {
            return 0.0;
        };
        if *struck {
            let level = self.held(note.age, short, state.start_level);
            if note.age > *attack && level < SILENT {
                state.done = true;
            }
            return level;
        }
        let Some(released) = note.released else {
            return self.held(note.age, short, state.start_level);
        };
        let from = *state
            .released_from
            .get_or_insert_with(|| self.held(released, short, state.start_level));
        let since = note.age - released;
        if since < 0.0 {
            return self.held(note.age, short, state.start_level);
        }
        let falling = from * (-since / release).exp();
        if falling < SILENT {
            state.done = true;
        }
        falling
    }

    /// The ADSR while its note is held: the attack from where it starts, the hold at the top, then the decay to the
    /// sustain.
    pub(crate) fn held(&self, age: f64, short: Option<f64>, from: f64) -> f64 {
        let EnvelopePart::Adsr {
            attack,
            hold,
            decay,
            sustain,
            snap,
            target,
            bend,
            ..
        } = self
        else {
            return 0.0;
        };
        if age < *attack {
            let x = (age / attack).min(1.0);
            let rising = match (target, bend) {
                (Some(target), _) => target * (1.0 - ((target - 1.0) / target).powf(x)),
                (None, Some(bend)) => ((bend * x).exp() - 1.0) / (bend.exp() - 1.0),
                _ => x,
            };
            // A restruck note rises from the level it had reached, so the attack never starts from a jump to silence.
            return from + (1.0 - from) * rising;
        }
        let decay = short.map(|time| time / T60).unwrap_or(*decay);
        let gone = (age - attack - hold).max(0.0);
        let mut fall = (-gone / decay).exp();
        if *snap > 0.0 {
            fall = (1.0 - snap) * fall + snap * (-gone * (SNAP_SPEED / decay)).exp();
        }
        sustain + (1.0 - sustain) * fall
    }
}
