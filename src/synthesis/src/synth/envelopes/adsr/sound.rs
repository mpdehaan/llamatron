// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The snappy ADSR, and the AR and ASR it reads as: attack, hold, decay, sustain and release, with its curves.

use crate::dsp::smoother::GlidingValue;
use crate::dsp::PERCENT;
use crate::synth::envelopes::{
    CompiledEnvelope, EnvelopeState, NoteTime, CURVE_POWER, SHORTEST_ATTACK, SHORTEST_TIME, SILENT,
    SNAP_SPEED, STRAIGHT, SWELL_BEND, T60, TIMER_CURVE,
};

/// How far above full a timer's target stands, as a share, at the curve's timing; and a curve's percent.
const TIMER_TARGET_SHARE: f64 = 0.5;

/// How an envelope of the ADSR's sound shapes its note: every stage, an attack falling at once (the AR), or an attack
/// held at full while the key is (the ASR).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EnvelopeStages {
    EveryStage,
    Struck,
    Held,
}

/// An envelope's stages as the ADSR's sound reads them: its times in seconds, its snap and sustain as shares, and its
/// attack's curve from -100 (a swell) to 100 (a punch). An AR or an ASR gives its attack and release, and its shape
/// stands in for the stages it does not have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stages {
    pub(crate) attack: f64,
    pub(crate) curve: f64,
    pub(crate) hold: f64,
    pub(crate) decay: f64,
    pub(crate) snap: f64,
    pub(crate) sustain: f64,
    pub(crate) release: f64,
}

impl Stages {
    /// An attack and a release alone, as an AR or an ASR has them.
    pub(crate) fn two(attack: f64, curve: f64, release: f64) -> Stages {
        Stages { attack, curve, hold: 0.0, decay: release, snap: 0.0, sustain: 0.0, release }
    }
}

/// A moment of a held ADSR: how far into its note, in seconds, the level its attack rises from, and how much of an edit's
/// move its Sustain has still to go.
#[derive(Clone, Copy)]
struct HeldAt {
    age: f64,
    from: f64,
    edit_left: f64,
}

/// An envelope of the ADSR's sound from its stages, shaped as its type is.
pub(crate) fn compiled(stages: Stages, shape: EnvelopeStages) -> CompiledEnvelope {
    let struck = shape == EnvelopeStages::Struck;
    let release = stages.release.max(SHORTEST_TIME) / T60;
    let mut sustain = stages.sustain;
    let mut decay = stages.decay.max(SHORTEST_TIME) / T60;
    if struck {
        sustain = 0.0;
        decay = release;
    } else if shape == EnvelopeStages::Held {
        // An ASR holds full while the key is held, and has no decay of its own: its release stands in.
        sustain = 1.0;
        decay = release;
    }
    let curve = stages.curve;
    let target = (curve > STRAIGHT)
        .then(|| 1.0 + TIMER_TARGET_SHARE * (TIMER_CURVE / curve).powf(CURVE_POWER));
    let bend = (curve < -STRAIGHT).then(|| SWELL_BEND * -curve / PERCENT);
    CompiledEnvelope::Adsr {
        attack: stages.attack.max(SHORTEST_ATTACK),
        hold: stages.hold,
        decay,
        sustain: GlidingValue::new(sustain),
        release,
        snap: stages.snap,
        target,
        bend,
        struck,
    }
}

impl CompiledEnvelope {
    pub(crate) fn adsr_level(
        &self,
        state: &mut EnvelopeState,
        note: NoteTime,
        edit_left: f64,
    ) -> f64 {
        let CompiledEnvelope::Adsr { release, struck, attack, .. } = self else {
            return 0.0;
        };
        let from = state.start_level;
        let held = |age: f64| self.held(HeldAt { age, from, edit_left });
        if *struck {
            let level = held(note.age);
            if note.age > *attack && level < SILENT {
                state.done = true;
            }
            return level;
        }
        let Some(released) = note.released else {
            return held(note.age);
        };
        if note.age < released {
            return held(note.age);
        }
        let released_from = *state.released_from.get_or_insert_with(|| held(released));
        let since = note.age - released;
        let falling = released_from * (-since / release).exp();
        if falling < SILENT {
            state.done = true;
        }
        falling
    }

    /// The ADSR while its note is held: the attack from where it starts, the hold at the top, then the decay to the
    /// sustain.
    fn held(&self, at: HeldAt) -> f64 {
        let CompiledEnvelope::Adsr { attack, hold, decay, sustain, snap, target, bend, .. } = self
        else {
            return 0.0;
        };
        let HeldAt { age, from, edit_left } = at;
        let sustain = sustain.value(edit_left);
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
        let gone = (age - attack - hold).max(0.0);
        let mut fall = (-gone / decay).exp();
        if *snap > 0.0 {
            fall = (1.0 - snap) * fall + snap * (-gone * (SNAP_SPEED / *decay)).exp();
        }
        sustain + (1.0 - sustain) * fall
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use crate::constants::spec;
    use crate::dsp::PERCENT;
    use crate::synth::envelopes::compiled;
    use crate::synth::envelopes::testing::{play, spec, HALF_PERCENT};

    #[test]
    fn an_adsr_peaks_at_its_attack_holds_its_sustain_and_releases_to_silence() {
        let (attack, decay, release) = (10, 200, 100);
        let part = compiled(&spec(&[
            (spec::TYPE, Data::text(spec::ADSR)),
            (spec::ATTACK, Data::whole(attack)),
            (spec::DECAY, Data::whole(decay)),
            (spec::SUSTAIN, Data::whole(HALF_PERCENT)),
            (spec::RELEASE, Data::whole(release)),
        ]));
        let released = 0.5;
        let half = HALF_PERCENT as f64 / PERCENT;
        let (levels, done) = play(&part, Some(released), 1.0);
        let (after_attack, before_release, near_top, near_sustain) = (10, 499, 0.05, 0.01);
        assert!((levels[after_attack] - 1.0).abs() < near_top);
        assert!((levels[before_release] - half).abs() < near_sustain);
        assert!(done);
    }
}
