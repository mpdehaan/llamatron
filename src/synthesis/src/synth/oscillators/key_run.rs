// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Keys of an oscillator part played a sample at a time as an instrument plays them, with nothing after the
//! oscillators: each key started as a note starts, the shared source worked out a span at a time where the type has
//! one, and each key's table band chosen again every span.

use llamatron_core::data::Data;

use super::source::{SourceSpan, SOURCE_SPAN};
use super::{
    compiled, organ, placed_together, CompiledOscillators, OscillatorModulation, OscillatorSample,
    OscillatorState, SampledNote, BAND_SPAN,
};
use crate::dsp::smoother::SETTLED;
use crate::dsp::Random;
use crate::synth::note_details::{NoteMarks, NoteStyle};

/// The seed that an instrument's oscillators' parts are drawn from, and the seed of the random numbers its notes draw.
pub(crate) const INSTRUMENT_SEED: u64 = 7;
const NOTES_SEED: u64 = 11;

/// Keys of one oscillator part, all down from the first sample on.
pub(crate) struct KeyRun {
    part: CompiledOscillators,
    keys: Vec<PlayedKey>,
    bend: f64,
    rate: f64,
    next: usize,
}

/// One key: its pitch and its voice's state.
struct PlayedKey {
    pitch: f64,
    state: OscillatorState,
}

impl KeyRun {
    /// Keys of some pitches of the oscillators a spec describes started together at full velocity, placed as a chord
    /// where the type plays in lanes, the shared source bent by some semitones where the type has one.
    pub(crate) fn new(spec: &Data, pitches: &[f64], bend: f64, rate: f64) -> KeyRun {
        let mut part = compiled(spec, rate);
        part.seed_unit(INSTRUMENT_SEED);
        let mut random = Random::new(NOTES_SEED);
        let styles = placed_styles(spec, pitches);
        let started = |(place, (pitch, style)): (usize, (&f64, NoteStyle))| PlayedKey {
            pitch: *pitch,
            state: started_state(&part, StartedKey { pitch: *pitch, style, place }, &mut random),
        };
        let keys = pitches.iter().zip(styles).enumerate().map(started).collect();
        KeyRun { part, keys, bend, rate, next: 0 }
    }

    /// The keys with the swell that a type starts each note with already over, where it has one.
    pub(crate) fn past_swell(mut self) -> KeyRun {
        for key in &mut self.keys {
            self.part.end_swell(&mut key.state);
        }
        self
    }

    /// Each key's next sample.
    pub(crate) fn next_samples(&mut self) -> impl Iterator<Item = OscillatorSample> + '_ {
        let KeyRun { part, keys, bend, rate, next } = self;
        let (place, rate) = (*next, *rate);
        *next += 1;
        let at = place % SOURCE_SPAN;
        if at == 0 {
            let span = SourceSpan { at, first: place as i64, count: SOURCE_SPAN, bend: *bend };
            part.run_source(span, keys.iter().map(|key| key.pitch));
        }
        let part = &*part;
        keys.iter_mut().map(move |key| {
            if place as i64 % BAND_SPAN == 0 {
                part.choose_band(&mut key.state, key.pitch, 0.0);
            }
            let note = SampledNote {
                pitch: key.pitch,
                seconds: place as f64 / rate,
                released: None,
                ended: None,
                rested: None,
                moves: OscillatorModulation::default(),
                rate,
                at,
                edit_left: SETTLED,
            };
            part.sample(&mut key.state, note)
        })
    }
}

/// The random number that a note of a run draws first, from -1 to 1.
pub(crate) fn first_draw() -> f64 {
    Random::new(NOTES_SEED).between(-1.0, 1.0)
}

/// A key as it is started: its pitch, the style its note is placed with, and its place among the keys down.
#[derive(Clone, Copy)]
struct StartedKey {
    pitch: f64,
    style: NoteStyle,
    place: usize,
}

/// The style each key's note is played with: its place in a lane where the type plays in lanes, the keys placed
/// together as one chord.
fn placed_styles(spec: &Data, pitches: &[f64]) -> Vec<NoteStyle> {
    let notes: Vec<(f64, NoteMarks)> =
        pitches.iter().map(|pitch| (*pitch, NoteMarks::default())).collect();
    placed_together(spec, &notes).iter().map(|marks| marks.style).collect()
}

/// The state of a key's note started as an instrument starts one, at full velocity: placed where its type plays in
/// lanes, begun at its pitch, its free-running oscillators set going at phases drawn from the note's random number, and
/// told whether other keys were down.
fn started_state(
    part: &CompiledOscillators,
    key: StartedKey,
    random: &mut Random,
) -> OscillatorState {
    let mut state = OscillatorState {
        placed: part.placed(key.pitch, key.style, 1.0),
        ..OscillatorState::default()
    };
    part.begin(&mut state, key.pitch, None);
    part.free_run(&mut state, random.between(-1.0, 1.0), 0.0);
    part.begin_among(&mut state, keys_down(key.place));
    state
}

/// Whether the other keys were all up as a key goes down: the first key pressed finds them up, every later one down.
fn keys_down(place: usize) -> organ::KeysDown {
    if place == 0 {
        organ::KeysDown::AllUp
    } else {
        organ::KeysDown::OthersHeld
    }
}
