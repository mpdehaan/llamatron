// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the synths' tests share, those of every control and those of one part: an instrument of a sound, its notes
//! played by the patch or by the engine, the energy of what it plays, and a Mod Matrix route.

use llamatron_backend::constants::wire::event::NOTE_ON;
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::voice::{NoteStart, Voice};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::{Instrument, SOUND};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::sound::SynthSound;
use llamatron_tests::sounds::{built_in, sent_spec, settings};

/// The sample rate the notes are played at, the note, its velocity, how long it is held and how long it rings after.
pub(crate) const RATE: f64 = 48000.0;

pub(crate) const PITCH: f64 = 45.0;

pub(crate) const VELOCITY: f64 = 0.9;

/// The scenario's first note: the test pitch struck at the very start, at the test velocity, on the first instrument.
pub(crate) fn first_note() -> NoteStart {
    NoteStart { id: 1, instrument: 0, pitch: PITCH, start: 0, level: VELOCITY, hit: None }
}

pub(crate) const HELD_SECONDS: f64 = 0.5;

pub(crate) const RINGING_SECONDS: f64 = 0.5;

pub(crate) const CHUNK: usize = 256;

/// How different two playings must be, as a share of the louder's energy, to count as a different sound.
pub(crate) const LEAST_CHANGE: f64 = 1e-6;

/// An instrument playing a sound built as data.
pub(crate) fn instrument(sound: Data) -> Instrument {
    built_in(sound)
}

/// A sound's settings, each a name and a value.
pub(crate) fn sound(pairs: &[(&str, Data)]) -> Data {
    settings(pairs)
}

/// A setting's text value.
pub(crate) fn text(value: &str) -> Data {
    Data::text(value)
}

/// A setting's whole-number value.
pub(crate) fn whole(value: i128) -> Data {
    Data::Whole(value)
}

/// A setting switched off.
pub(crate) fn switched_off() -> Data {
    Data::Bool(false)
}

/// A part of a sound by its type alone.
pub(crate) fn typed(kind: &str) -> Data {
    sound(&[(spec::TYPE, text(kind))])
}

/// A Mod Matrix slot from a source to a destination at an amount in percent, with no via.
pub(crate) fn route(source: &str, destination: &str, amount: i128) -> Data {
    sound(&[
        (spec::SOURCE, text(source)),
        (spec::VIA, text(spec::NONE)),
        (spec::DESTINATION, text(destination)),
        (spec::AMOUNT, whole(amount)),
    ])
}

/// The instrument with its sound replaced.
pub(crate) fn with_sound(instrument: &Instrument, sound: &Data) -> Instrument {
    let mut changed = instrument.clone();
    changed.set(&SOUND, Some(SynthSound::from_data(sound))).expect("a sound the synth plays");
    changed
}

/// One note of an instrument, held and released, sample by sample.
pub(crate) fn played(instrument: &Instrument) -> Vec<f32> {
    played_notes(instrument, &[PITCH])
}

/// Notes of an instrument one after another, each held and released, the next starting as the last ends, sample by
/// sample, so that what one note leaves the next can be heard.
pub(crate) fn played_notes(instrument: &Instrument, pitches: &[f64]) -> Vec<f32> {
    let spec = sent_spec(instrument);
    let mut patch = Patch::compiled(&spec, RATE);
    let note_samples = ((HELD_SECONDS + RINGING_SECONDS) * RATE) as i64;
    let held = (HELD_SECONDS * RATE) as i64;
    let mut out = Vec::new();
    for (number, pitch) in pitches.iter().enumerate() {
        let begins = number as i64 * note_samples;
        let mut voice = Voice::new(NoteStart {
            id: number as u64 + 1,
            pitch: *pitch,
            start: begins,
            ..first_note()
        });
        patch.begin(&mut voice);
        let mut start = begins;
        while start < begins + note_samples {
            let frames = CHUNK.min((begins + note_samples - start) as usize);
            if start + frames as i64 > begins + held && voice.release_at.is_none() {
                voice.release_at = Some(begins + held);
            }
            patch.ready(frames);
            patch.buffer[..frames].fill(0.0);
            patch.play(&mut voice, start, frames);
            patch.finish(frames);
            out.extend_from_slice(&patch.buffer[..frames]);
            start += frames as i64;
        }
    }
    out
}

/// An engine playing an instrument as playback sends it.
pub(crate) fn engine_of(instrument: &Instrument) -> AudioEngine {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(instrument), RATE)));
    engine
}

/// What the engine plays of an instrument holding a note for some seconds: its left and right.
pub(crate) fn held_for(instrument: &Instrument, pitch: f64, seconds: f64) -> (Vec<f32>, Vec<f32>) {
    let mut engine = engine_of(instrument);
    engine.schedule(struck(pitch));
    rendered(&mut engine, (seconds * RATE) as i64)
}

/// A note struck at the start, for the engine to play.
pub(crate) fn struck(pitch: f64) -> EngineEvent {
    EngineEvent {
        sample: 0,
        order: 0,
        kind: NOTE_ON,
        instrument: 0,
        pitch,
        velocity: VELOCITY * MAX_VELOCITY,
        hit: None,
    }
}

/// What an engine plays up to a sample: its left and right.
pub(crate) fn rendered(engine: &mut AudioEngine, end: i64) -> (Vec<f32>, Vec<f32>) {
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let (mut lefts, mut rights) = (Vec::new(), Vec::new());
    let mut start = 0;
    while start < end {
        engine.render(start, &mut left, &mut right);
        lefts.extend_from_slice(&left);
        rights.extend_from_slice(&right);
        start += CHUNK as i64;
    }
    (lefts, rights)
}

/// The left and right summed, as a mono speaker plays them.
pub(crate) fn mono(left: &[f32], right: &[f32]) -> Vec<f64> {
    left.iter().zip(right).map(|(left, right)| f64::from(*left) + f64::from(*right)).collect()
}

/// The energy of samples at one frequency, read by one bin of a Fourier transform.
pub(crate) fn energy_of_bin(samples: &[f64], hertz: f64) -> f64 {
    let turn = std::f64::consts::TAU * hertz / RATE;
    let (real, imaginary) =
        samples.iter().enumerate().fold((0.0, 0.0), |(real, imaginary), (place, sample)| {
            let angle = turn * place as f64;
            (real + sample * angle.cos(), imaginary + sample * angle.sin())
        });
    squared(real) + squared(imaginary)
}

/// A value squared.
pub(crate) fn squared(value: f64) -> f64 {
    value * value
}

/// The energy of some samples: the sum of their squares.
pub(crate) fn energy_of(samples: &[f32]) -> f64 {
    samples.iter().map(|sample| squared(*sample as f64)).sum()
}

/// The weights of four samples in a row whose sum is their third difference.
const THIRD_DIFFERENCE: [f32; 4] = [-1.0, 3.0, -3.0, 1.0];

/// The sharpest turn of some samples: their largest third difference, which a slow tone hardly moves and a step or a cut
/// moves by its whole jump.
pub(crate) fn sharpest_turn(samples: &[f32]) -> f64 {
    let turn = |four: &[f32]| {
        let weighted = four.iter().zip(THIRD_DIFFERENCE).map(|(sample, weight)| sample * weight);
        f64::from(weighted.sum::<f32>().abs())
    };
    samples.windows(THIRD_DIFFERENCE.len()).map(turn).fold(0.0, f64::max)
}

/// Whether two playings differ by more than LEAST_CHANGE of the louder's energy.
pub(crate) fn differs(first: &[f32], second: &[f32]) -> bool {
    let difference: f64 =
        first.iter().zip(second).map(|(a, b)| squared(*a as f64 - *b as f64)).sum();
    let louder = energy_of(first).max(energy_of(second));
    louder > 0.0 && difference > LEAST_CHANGE * louder
}

/// Whether moving an envelope's Attack changes how a sound plays: whether the envelope reaches anything heard.
pub(crate) fn envelope_heard(base: &Data, envelope: &str) -> bool {
    let slow_attack = 400;
    let adsr = llamatron_synthesis::synth::envelopes::adsr::ADSR.name;
    let plain = instrument(base.clone());
    let typed_envelope = Sound::of(&plain).with_part_value(envelope, spec::TYPE, text(adsr));
    let typed = with_sound(&plain, &typed_envelope);
    let moved = Sound::of(&typed).with_part_value(envelope, spec::ATTACK, whole(slow_attack));
    differs(&played(&typed), &played(&with_sound(&typed, &moved)))
}

/// A sound of the basic engine with its Filter and Amp of the given types, and its connections as given.
pub(crate) fn routed(filter: &str, amp: &str, connections: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(SoundWords::FILTER, typed(filter)), (spec::AMP, typed(amp))];
    pairs.extend(connections.iter().cloned());
    sound(&pairs)
}
