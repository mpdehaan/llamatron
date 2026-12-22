// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every oscillator, filter and effect, each setting its page shows at each end of its range and at each of its
//! choices, keeps to a speaker's limits as the engine plays it through the output guard: C1, C2 and C4 held two
//! seconds each, then let go (QUALITY_RESEARCH.md, section 14). Run only with the integration tests
//! (development/scripts/test_scope.sh), since it plays hours of sound.

use llamatron_backend::constants::wire::event::NOTE_OFF;
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{EFFECTS, OSCILLATORS};
use llamatron_synthesis::dsp::testing::speaker_limits::SpeakerLimit;
use llamatron_synthesis::dsp::testing::threads::map_on_threads;
use llamatron_synthesis::effects;
use llamatron_synthesis::effects::chain::{ChainInput, EffectChain};
use llamatron_synthesis::synth::sound::SynthSound;
use llamatron_tests::sounds::{list, moved, sent_spec};

use crate::synths::testing::{engine_of, instrument, rendered_while, sound, struck, RATE};
use crate::synths::tried::{effect_rows, every_tried_setting, stored, EffectRow, TriedRow};

/// The notes played, C1, C2 and C4, one after another, each held two seconds.
const NOTES: [f64; 3] = [24.0, 36.0, 60.0];
const NOTE_SECONDS: f64 = 2.0;
/// How long every sound is played after its last note, a part with no tail of its own falling away within it, and
/// the longest one is played after it while the engine still plays it: past the longest tail a setting gives, Texture
/// Space's two minutes.
const LEAST_SECONDS_AFTER: f64 = 2.0;
const MOST_SECONDS_AFTER: f64 = 150.0;
/// The limits every part keeps; the sustained bass's and treble's are the examples', whose songs play long enough.
const LIMITS: [SpeakerLimit; 4] = [
    SpeakerLimit::SteadyLevel,
    SpeakerLimit::Subsonic,
    SpeakerLimit::TruePeak,
    SpeakerLimit::Ultrasonic,
];

/// An instrument a part is tried in at one value of one of its settings, and the trial's name.
struct ExtremeTrial {
    name: String,
    instrument: Instrument,
}

impl ExtremeTrial {
    /// What the trial's sound measures past the limits on either side, by the trial's name; None where it keeps to
    /// them. A sound an effect holds is not held to its tail.
    fn breaches(&self) -> Option<String> {
        let holding = holding(&self.instrument);
        let (left, right) = played(&self.instrument, holding);
        let mut limits = LIMITS.to_vec();
        if holding == Holding::FallsAway {
            limits.push(SpeakerLimit::Tail);
        }
        let seconds = left.len() as f64 / RATE;
        let breaches: Vec<String> = [left, right]
            .iter()
            .flat_map(|side| limits.iter().filter_map(|limit| limit.breach(side, RATE)))
            .map(|breach| {
                format!("{:?} {:.1} over {:.1}", breach.limit, breach.measured, breach.most)
            })
            .collect();
        let name = &self.name;
        (!breaches.is_empty()).then(|| format!("{name}, {seconds:.1} s: {}", breaches.join(", ")))
    }
}

/// Every oscillator's and filter's trials: each setting its page shows, at each value it is moved to.
fn part_trials() -> Vec<ExtremeTrial> {
    let mut trials = Vec::new();
    for (part, part_type, setting) in every_tried_setting() {
        if part != OSCILLATORS && part != SoundWords::FILTER {
            continue;
        }
        let Some(Ok(tried)) = TriedRow::of(part, part_type, setting) else {
            continue;
        };
        for value in tried.values() {
            if let Some(instrument) = tried.with_value(&value) {
                let name = format!("{part_type} {setting} {value:?}");
                trials.push(ExtremeTrial { name, instrument });
            }
        }
    }
    trials
}

/// Every effect's trials, walked from its registry at full Mix: each setting its page shows, at each value it is
/// moved to, in the first company it shows in.
fn effect_trials() -> Vec<ExtremeTrial> {
    effects::REGISTRY
        .iter()
        .flat_map(|entry| effect_rows(entry.name).into_iter().map(|row| (entry.name, row)))
        .flat_map(|(effect, row)| setting_trials(effect, &row))
        .collect()
}

/// The trials of one setting of an effect: its block with the setting at each value it is moved to, as the page
/// stores it, the effect alone on a sound.
fn setting_trials(effect: &str, tried: &EffectRow) -> Vec<ExtremeTrial> {
    let EffectRow { editor, block, row } = tried;
    let setting = row.facts.setting.unwrap_or_default();
    moved(&row.facts)
        .into_iter()
        .filter_map(|value| {
            let changed = stored(editor, block, row.key, &value)?;
            let instrument = instrument(sound(&[(EFFECTS, list(vec![changed]))]));
            Some(ExtremeTrial { name: format!("{effect} {setting} {value:?}"), instrument })
        })
        .collect()
}

/// Whether an effect of a sound holds it, so that it never falls away, or the sound falls away once its notes end.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Holding {
    Holds,
    FallsAway,
}

/// Whether an effect of an instrument's sound, as the engine compiles its effects, holds the sound.
fn holding(instrument: &Instrument) -> Holding {
    let effects = SynthSound::from_data(&sent_spec(instrument)).items(EFFECTS);
    if EffectChain::compiled(&effects, ChainInput::Mono, RATE).is_holding() {
        Holding::Holds
    } else {
        Holding::FallsAway
    }
}

/// What the engine plays of an instrument, C1, C2 and C4 each held two seconds and let go, then two seconds more and on
/// while the engine still plays it, at most two and a half minutes; two seconds alone where an effect holds its sound,
/// which never stops: its left and right.
fn played(instrument: &Instrument, holding: Holding) -> (Vec<f32>, Vec<f32>) {
    let mut engine = engine_of(instrument);
    let held = (NOTE_SECONDS * RATE) as i64;
    for (number, pitch) in NOTES.iter().enumerate() {
        let on = number as i64 * held;
        engine.schedule(EngineEvent { sample: on, ..struck(*pitch) });
        engine.schedule(EngineEvent { sample: on + held, kind: NOTE_OFF, ..struck(*pitch) });
    }
    let least = NOTES.len() as i64 * held + (LEAST_SECONDS_AFTER * RATE) as i64;
    let after = match holding {
        Holding::Holds => LEAST_SECONDS_AFTER,
        Holding::FallsAway => MOST_SECONDS_AFTER,
    };
    let ended = NOTES.len() as i64 * held;
    let goes_on = |engine: &AudioEngine, start: i64| start < least || engine.is_busy();
    rendered_while(&mut engine, ended + (after * RATE) as i64, goes_on)
}

/// Every oscillator, filter and effect, each setting its page shows at each end of its range and at each of its
/// choices, played C1, C2 and C4 two seconds each through the output guard, keeps to a speaker's limits on each side:
/// a steady level under 0.1 % of full scale, the energy under 10 Hz 50 dB under the whole at any moment, its first
/// seconds read as fully as the rest, no point between the
/// samples over -1 dB of full scale, nothing over 20 kHz above -50 dBFS, and, unless an effect holds its sound, its
/// last 50 ms, two seconds after its last note or when the engine stops playing it if later, 60 dB under its
/// loudest: a tail that falls away before the engine stops it, and never runs on. The trials are shared
/// among threads.
#[test]
fn every_part_at_its_extremes_keeps_to_a_speakers_limits() {
    let trials: Vec<ExtremeTrial> = part_trials().into_iter().chain(effect_trials()).collect();
    assert!(!trials.is_empty(), "the parts' settings are walked");
    let failures: Vec<String> =
        map_on_threads(&trials, ExtremeTrial::breaches).into_iter().flatten().collect();
    assert!(failures.is_empty(), "{} of {} trials: {failures:#?}", failures.len(), trials.len());
}
