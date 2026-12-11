// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the synths' tests share, those of every control and those of one part: an instrument of a sound, its notes
//! played, the energy of what it plays, and a Mod Matrix route.

use llamatron_backend::instrument::patch::voice::{NoteStart, Voice};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::{Instrument, SOUND};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::sound::SynthSound;
use llamatron_tests::sounds::{built_in, settings, DRUMS_FROM};
use llamatron_tracker::playback::instrument_sound::Sound;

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
    let spec =
        llamatron_tracker::playback::sound_spec::synth_spec(&Sound::of(instrument), DRUMS_FROM);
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

/// A value squared.
pub(crate) fn squared(value: f64) -> f64 {
    value * value
}

/// The energy of some samples: the sum of their squares.
pub(crate) fn energy_of(samples: &[f32]) -> f64 {
    samples.iter().map(|sample| squared(*sample as f64)).sum()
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
    let mut pairs = vec![
        (SoundWords::ENGINE, text(spec::BASIC)),
        (SoundWords::FILTER, typed(filter)),
        (spec::AMP, typed(amp)),
    ];
    pairs.extend(connections.iter().cloned());
    sound(&pairs)
}
