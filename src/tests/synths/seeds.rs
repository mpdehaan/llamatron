// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Each instrument's random sources are its own: two instruments of one sound, a note struck on both at once, start
//! apart, as the engine plays them, in one play.

use llamatron_backend::constants::wire::event;
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::dsp::{PlaySeed, MAX_VELOCITY};
use llamatron_synthesis::synth::note_details::NoteDetails;
use llamatron_tests::sounds::sent_spec;
use llamatron_tests::synth_playing::{
    differs, instrument, sound, text, with_sound, CHUNK, PITCH, RATE, VELOCITY,
};

/// How long the note is heard, in chunks.
const CHUNKS: usize = 40;

/// What one instrument of the engine plays of a sound with no filter, its note struck at the start, alone, in a play.
fn played_as(number: usize, seed: PlaySeed) -> Vec<f32> {
    let plain = instrument(sound(&[]));
    let unfiltered =
        Sound::of(&plain).with_part_value(SoundWords::FILTER, spec::TYPE, text(spec::NONE));
    let written = sent_spec(&with_sound(&plain, &unfiltered));
    let no_bin = None;
    let mut engine = AudioEngine::new(RATE, no_bin);
    engine.set_play_seed(seed);
    engine.set_instrument(number, Box::new(Patch::compiled(&written, RATE)));
    engine.schedule(EngineEvent {
        sample: 0,
        order: 0,
        kind: event::NOTE_ON,
        instrument: number,
        pitch: PITCH,
        velocity: VELOCITY * MAX_VELOCITY,
        hit: None,
        lands_before: 0,
        details: NoteDetails::default(),
    });
    let (mut left, mut right) = (vec![0.0; CHUNK * CHUNKS], vec![0.0; CHUNK * CHUNKS]);
    for (place, (left, right)) in left.chunks_mut(CHUNK).zip(right.chunks_mut(CHUNK)).enumerate() {
        engine.render((place * CHUNK) as i64, left, right);
    }
    left
}

#[test]
fn two_instruments_of_one_sound_start_a_note_apart() {
    let (first, second, seed) = (0, 1, 7);
    let play = PlaySeed::new(seed);
    assert!(differs(&played_as(first, play), &played_as(second, play)));
    assert!(
        !differs(&played_as(first, play), &played_as(first, play)),
        "one instrument plays alike twice"
    );
}
