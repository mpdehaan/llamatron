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
use llamatron_tests::exported_sound::exported_set;
use llamatron_tests::scenarios::song_of_pattern;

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

/// Set a row of a pattern on a step.
pub(crate) fn set_step(pattern: &mut Pattern, row: &str, step: usize, value: Data) {
    pattern.set_value(row, step, Some(value)).expect("the step's value");
}

/// Write a note of C major on a step of a pattern, as long as a part of a whole note, at a velocity.
pub(crate) fn write_note(
    pattern: &mut Pattern,
    step: usize,
    (note, velocity): (u8, u8),
    lasts: Rational,
) {
    let (degree, octave, sign) = key_degree(None, i64::from(note)).expect("a note of C major");
    assert!(sign.is_none(), "{note} is a note of C major");
    set_step(pattern, PatternRowWords::DEGREE, step, Data::whole(degree));
    set_step(pattern, PatternRowWords::OCTAVE, step, Data::whole(octave));
    set_step(pattern, PatternRowWords::VELOCITY, step, Data::whole(i64::from(velocity)));
    set_step(pattern, PatternRowWords::GATE, step, Data::fraction(lasts));
}

/// Set a row of a pattern on every step that starts a note.
pub(crate) fn set_on_every_note(pattern: &mut Pattern, row: &str, value: &Data) {
    let steps = pattern.step_count() as usize;
    for step in (0..steps).filter(|step| pattern.has_note(*step)).collect::<Vec<_>>() {
        set_step(pattern, row, step, value.clone());
    }
}

/// A pattern of steps so many seconds long in all, at the tempo at which a whole note lasts a second, that plays notes at
/// their times.
pub(crate) fn pattern_of_notes(notes: &[WrittenNote], seconds: f64) -> Pattern {
    let steps = (seconds * STEPS_A_SECOND as f64).ceil() as i64;
    let step_size = Rational::new(1, STEPS_A_SECOND);
    let mut pattern = Pattern::blank(steps, None, TrackType::Normal, step_size).expect("a pattern");
    for WrittenNote { note, start, end, velocity } in notes {
        let step = (start * STEPS_A_SECOND as f64).round();
        let is_on_step = (step / STEPS_A_SECOND as f64 - start).abs() < NEAR;
        assert!(is_on_step, "{start} s is on a step");
        let length = ((end - start) * LENGTHS_A_SECOND as f64).round() as i128;
        let lasts = Rational::new(length, LENGTHS_A_SECOND);
        write_note(&mut pattern, step as usize, (*note, *velocity), lasts);
    }
    pattern
}

/// A set whose one track, a Guitar, plays notes at their times, some seconds long.
pub(crate) fn set_of_notes(guitar: &Instrument, notes: &[WrittenNote], seconds: f64) -> Setlist {
    at_whole_note_a_second(guitar, pattern_of_notes(notes, seconds))
}

/// A set whose one track, a Guitar, plays a pattern once, a whole note lasting a second.
pub(crate) fn at_whole_note_a_second(guitar: &Instrument, pattern: Pattern) -> Setlist {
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
