// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Lines of notes played on a Guitar as a clip plays them, each placed by the Guitar's own fretting hand with its
//! techniques, started and let go at its times; and what the Guitar's tests read from what they play.

use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::dsp::DECIBELS_A_DECADE;
use llamatron_synthesis::synth::note_details::{NoteMarks, NoteStyle, NoteToPlace, Techniques};
use llamatron_synthesis::synth::oscillators::NotePlacer;
use llamatron_tests::synth_playing::{
    energy_of, engine_of, pitch_near, power_at, rendered, schedule_notes, NoteAtSample, RATE,
};

use crate::synths::edited_effects::tempo_at;

/// The tempo the lines are played at, in quarter notes a minute, and a sixteenth at it, in seconds.
const LINE_TEMPO: i64 = 100;
pub(crate) const SIXTEENTH: f64 = 0.15;
/// Sixteenths in a whole note.
const SIXTEENTHS: i128 = 16;
/// How hard each note is played, from 0 to 1: a medium touch, so that a hard pluck's stretch of the string does not
/// raise its pitch.
const PLAYED_VELOCITY: f64 = 0.6;
/// How long a window a pitch is read in, in seconds.
const PITCH_WINDOW: f64 = 0.050;

/// One note of a line: its pitch, its start and end in sixteenths, and its techniques.
#[derive(Clone, Copy)]
pub(crate) struct LineNote {
    pub(crate) pitch: f64,
    pub(crate) start: i128,
    pub(crate) end: i128,
    pub(crate) techniques: Techniques,
}

/// A plain note of a line.
pub(crate) fn line_note(pitch: f64, start: i128, end: i128) -> LineNote {
    LineNote { pitch, start, end, techniques: Techniques::default() }
}

/// The marks each note of a line is sent with, placed by the instrument's own placing as a clip's notes are.
pub(crate) fn placed_line(played: &Instrument, line: &[LineNote]) -> Vec<NoteMarks> {
    let to_place = |note: &LineNote| NoteToPlace {
        start: Rational::new(note.start, SIXTEENTHS),
        end: Rational::new(note.end, SIXTEENTHS),
        written: Rational::new(note.start, SIXTEENTHS),
        pitch: note.pitch as i64,
        marks: NoteMarks {
            style: NoteStyle { techniques: note.techniques, ..NoteStyle::NONE },
            ..NoteMarks::default()
        },
        stays: None,
    };
    let mut notes: Vec<NoteToPlace> = line.iter().map(to_place).collect();
    let spec = Sound::of(played).part(OSCILLATORS);
    NotePlacer::from_spec(&spec).expect("a Guitar plays in lanes").place(&mut notes);
    notes.iter().map(|note| note.marks).collect()
}

/// The sample a time in sixteenths of the line is at.
pub(crate) fn sample_at(sixteenths: i128) -> usize {
    (sixteenths as f64 * SIXTEENTH * RATE) as usize
}

/// What a line of notes plays, each started and let go at its times, for some seconds, the song's tempo sent before the
/// first.
pub(crate) fn played_line(played: &Instrument, line: &[LineNote], seconds: f64) -> Vec<f32> {
    let mut engine = engine_of(played);
    for event in tempo_at(0, LINE_TEMPO) {
        engine.schedule(event);
    }
    let to_send = |(note, marks): (&LineNote, NoteMarks)| NoteAtSample {
        pitch: note.pitch,
        marks,
        start: sample_at(note.start),
        end: sample_at(note.end),
        velocity: PLAYED_VELOCITY,
    };
    let notes: Vec<NoteAtSample> =
        line.iter().zip(placed_line(played, line)).map(to_send).collect();
    schedule_notes(&mut engine, &notes);
    rendered(&mut engine, (seconds * RATE) as i64).0
}

/// The samples of a playing between two times, in seconds.
pub(crate) fn between(playing: &[f32], from: f64, to: f64) -> &[f32] {
    let at = |seconds: f64| ((seconds * RATE) as usize).min(playing.len());
    &playing[at(from)..at(to)]
}

/// What plays for some seconds: its samples, one channel's, and how many of them there are in a second.
pub(crate) struct PlayedSamples {
    pub(crate) samples: Vec<f32>,
    pub(crate) rate: f64,
}

impl PlayedSamples {
    /// The power of one frequency, in hertz, between two times, in seconds.
    pub(crate) fn power(&self, (from, to): (f64, f64), hertz: f64) -> f64 {
        let at_engines_rate = self.rate / RATE;
        let window = between(&self.samples, from * at_engines_rate, to * at_engines_rate);
        power_at(window, hertz * RATE / self.rate)
    }

    /// What this plays less what another plays at the same times.
    pub(crate) fn less(&self, other: &PlayedSamples) -> PlayedSamples {
        let pairs = self.samples.iter().zip(&other.samples);
        PlayedSamples { samples: pairs.map(|(one, other)| one - other).collect(), rate: self.rate }
    }
}

/// The energy of the samples' highs: of their differences from one sample to the next, which rise with frequency.
pub(crate) fn highs_of(samples: &[f32]) -> f64 {
    let differences: Vec<f32> = samples.windows(PAIR).map(|pair| pair[1] - pair[0]).collect();
    energy_of(&differences)
}

/// How much louder one energy is than another, in decibels.
pub(crate) fn decibels(louder: f64, quieter: f64) -> f64 {
    DECIBELS_A_DECADE / 2.0 * (louder / quieter).log10()
}

/// The pitch of a playing in a window around a time, near a frequency.
pub(crate) fn pitch_at(playing: &[f32], seconds: f64, hertz: f64) -> f64 {
    let half = PITCH_WINDOW / 2.0;
    pitch_near(between(playing, seconds - half, seconds + half), hertz)
}
