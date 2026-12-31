// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Guitar playing the plain steps of a pattern: the pattern written from notes with their times, the set that plays it
//! once, and what the set's WAV export plays.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::fundamentals::chord_text::key_degree;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song;
use llamatron_model::objects::track_type::TrackType;
use llamatron_playback::constants::spec::SONG;
use llamatron_tests_sets::exported_sound::exported_set;
use llamatron_tests_sets::scenarios::song_of_pattern;

use super::guitar_lines::PlayedSamples;

/// The tempo at which a whole note lasts a second, in quarter notes a minute.
const WHOLE_NOTE_A_SECOND: i128 = 240;
/// The steps a second is written in, and the parts of one that a note's length is counted in.
const STEPS_A_SECOND: i128 = 400;
const LENGTHS_A_SECOND: i128 = 3_200;
/// The least difference between two times that counts, in seconds.
const NEAR: f64 = 1e-9;

/// A note written on a step: its MIDI number, when it starts and ends, in seconds, and its velocity.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WrittenNote {
    pub(crate) note: u8,
    pub(crate) start: f64,
    pub(crate) end: f64,
    pub(crate) velocity: u8,
}

impl WrittenNote {
    /// The step it starts on.
    fn step(&self) -> usize {
        let step = (self.start * STEPS_A_SECOND as f64).round();
        let is_on_step = (step / STEPS_A_SECOND as f64 - self.start).abs() < NEAR;
        assert!(is_on_step, "{} s is on a step", self.start);
        step as usize
    }

    /// How long it lasts, as a part of a whole note.
    fn length(&self) -> Rational {
        let length = ((self.end - self.start) * LENGTHS_A_SECOND as f64).round() as i128;
        Rational::new(length, LENGTHS_A_SECOND)
    }

    /// Write it, a note of C major, on its step of a pattern.
    fn write_on(&self, pattern: &mut Pattern) {
        let note = i64::from(self.note);
        let (degree, octave, sign) = key_degree(None, note).expect("a note of C major");
        assert!(sign.is_none(), "{note} is a note of C major");
        for (row, value) in [
            (PatternRowWords::DEGREE, Data::whole(degree)),
            (PatternRowWords::OCTAVE, Data::whole(octave)),
            (PatternRowWords::VELOCITY, Data::whole(i64::from(self.velocity))),
            (PatternRowWords::GATE, Data::fraction(self.length())),
        ] {
            pattern.set_value(row, self.step(), Some(value)).expect("the step's value");
        }
    }
}

/// A pattern of steps so many seconds long in all, at the tempo at which a whole note lasts a second, that plays notes at
/// their times.
fn pattern_of_notes(notes: &[WrittenNote], seconds: f64) -> Pattern {
    let steps = (seconds * STEPS_A_SECOND as f64).ceil() as i64;
    let step_size = Rational::new(1, STEPS_A_SECOND);
    let mut pattern = Pattern::blank(steps, None, TrackType::Normal, step_size).expect("a pattern");
    for note in notes {
        note.write_on(&mut pattern);
    }
    pattern
}

/// A set whose one track, a Guitar, plays notes at their times, some seconds long, a whole note lasting a second.
pub(crate) fn set_of_notes(guitar: &Instrument, notes: &[WrittenNote], seconds: f64) -> Setlist {
    let pattern = pattern_of_notes(notes, seconds);
    let mut set = song_of_pattern(pattern, TrackType::Normal, guitar.clone());
    let tempo = Some(Rational::whole(WHOLE_NOTE_A_SECOND));
    set.song_mut(SONG).expect("the song").set(&song::TEMPO, tempo).expect("a tempo");
    set
}

/// What the WAV export of a set plays on the left.
pub(crate) fn exported(set: &Setlist) -> PlayedSamples {
    let (rate, samples) = exported_set(set);
    let samples = samples.iter().step_by(PAIR).map(|sample| *sample as f32).collect();
    PlayedSamples { samples, rate: f64::from(rate) }
}
