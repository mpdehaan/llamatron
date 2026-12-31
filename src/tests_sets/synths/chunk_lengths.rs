// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The same notes played in chunks of every length a sound card might ask for: sample for sample the same sound as a
//! WAV export's, whatever moves in it.

use llamatron_backend::constants::wire::event::{NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_math::Rational;
use llamatron_synthesis::constants::file_format::{FilterSharingWords, SoundWords};
use llamatron_synthesis::constants::spec::{
    self, EFFECT, EFFECTS, FILTER_SHARING, LFOS, OSCILLATORS,
};
use llamatron_synthesis::effects::tilt_eq;
use llamatron_synthesis::synth::note_details::{NoteDetails, NoteMarks};
use llamatron_synthesis::synth::oscillators::speech::{LineFit, SaidLine};
use llamatron_synthesis::synth::oscillators::{self, Suitability};
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::sounds::list;
use llamatron_tests_sound::synth_playing::{
    energy_of, engine_of, instrument, placed_chord, route, sound, struck, text, typed, whole, PITCH,
};

/// The lengths of the chunks a sound is played in, each run over and over: one sample at a time, lengths no span goes
/// into evenly, the length the sound card is asked for, longer ones, and lengths that change from chunk to chunk.
const CHUNK_RUNS: [&[usize]; 7] =
    [&[1], &[37], &[100], &[128], &[256], &[1024], &[300, 17, 512, 64, 5]];
/// How many samples are played, a quarter of a second; the chord held, in semitones over the test note; how many
/// samples pass between its notes; and the sample they are let go at.
const PLAYED: usize = 12_000;
const CHORD: [f64; 4] = [0.0, 4.0, 7.0, 12.0];
const NOTES_APART: i64 = 777;
const LET_GO: i64 = 9_001;

/// An engine's sound at full Volume with everything in it that moves once a span: a fast LFO turning a tilt
/// equalizer's Tilt and bending the pitch, and a resonant ladder the notes share.
fn moving_sound(engine: &str) -> Data {
    let (fastest, turned, bent, resonance, full) = (100, 80, 30, 60, 100);
    let (lfo, tilt) = ("lfo1", "fx1_tilt");
    let fast = sound(&[(spec::ON, Data::Bool(true)), (spec::RATE_PERCENT, whole(fastest))]);
    let ladder = sound(&[(spec::TYPE, text(spec::LADDER)), (spec::RESONANCE, whole(resonance))]);
    sound(&[
        (OSCILLATORS, typed(engine)),
        (SoundWords::FILTER, ladder),
        (FILTER_SHARING, text(FilterSharingWords::SHARED)),
        (spec::VOLUME, whole(full)),
        (LFOS, list(vec![fast])),
        (spec::MATRIX, list(vec![route(lfo, tilt, turned), route(lfo, spec::PITCH, bent)])),
        (EFFECTS, list(vec![sound(&[(EFFECT, text(tilt_eq::constants::NAME))])])),
    ])
}

/// The chord's notes on an instrument, one after another, each on a sample of its own, placed together as a chord where
/// it plays in lanes, and all let go, over a line of Words, which Speech alone plays.
fn chord(instrument: &PlayedInstrument) -> Vec<EngineEvent> {
    let unmarked: Vec<(f64, NoteMarks)> =
        CHORD.iter().map(|above| (PITCH + above, NoteMarks::default())).collect();
    let placed = placed_chord(instrument, &unmarked);
    let notes = CHORD.iter().zip(placed).zip(0..).flat_map(|((above, marks), place)| {
        let pitch = PITCH + above;
        let starts = EngineEvent {
            sample: place * NOTES_APART,
            kind: NOTE_ON,
            details: marks.into(),
            ..struck(pitch)
        };
        [starts, EngineEvent { sample: LET_GO + place, kind: NOTE_OFF, ..struck(pitch) }]
    });
    let line = SaidLine { line: 0, length: Rational::whole(1), fit: LineFit::Natural };
    let said = NoteDetails { words_line: Some(line), ..NoteDetails::default() };
    std::iter::once(EngineEvent { details: said, ..struck(PITCH) }).chain(notes).collect()
}

/// The chord on a sound, its left and right, asked for in chunks of a run of lengths over and over.
fn played_in(moving: &Data, lengths: &[usize]) -> (Vec<f32>, Vec<f32>) {
    let played = instrument(moving.clone());
    let mut engine = engine_of(&played);
    for event in chord(&played) {
        engine.schedule(event);
    }
    let (mut left, mut right) = (vec![0.0; PLAYED], vec![0.0; PLAYED]);
    let mut start = 0;
    for length in lengths.iter().cycle() {
        let end = (start + length).min(PLAYED);
        engine.render(start as i64, &mut left[start..end], &mut right[start..end]);
        start = end;
        if start == PLAYED {
            break;
        }
    }
    (left, right)
}

/// Every engine a track takes plays the same samples, both sides, in chunks of every length as in one chunk of the
/// whole, which is how a WAV export asks for them: a fast LFO on an effect's knob moves as finely on a sound card with
/// long chunks as in the export.
#[test]
fn every_engine_plays_the_same_samples_in_chunks_of_every_length() {
    let taken = |name: &&str| oscillators::is_taken(name, Suitability::Any);
    let mut apart = Vec::new();
    for engine in oscillators::REGISTRY.iter().map(|entry| entry.name).filter(taken) {
        let moving = moving_sound(engine);
        let whole = played_in(&moving, &[PLAYED]);
        assert!(energy_of(&whole.0) > 0.0, "{engine} is heard");
        for lengths in CHUNK_RUNS {
            if played_in(&moving, lengths) != whole {
                apart.push(format!("{engine} in chunks of {lengths:?}"));
            }
        }
    }
    assert!(apart.is_empty(), "not the same sound: {apart:#?}");
}
