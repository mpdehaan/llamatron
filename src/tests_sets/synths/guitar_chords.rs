// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the Guitar's hand plays the notes of one chord: a pick and a thumb cross the strings one after another while Strum
//! chords is on, and the strings start together while it is off.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec::{MODE, OSCILLATORS, TYPE, VOLUME};
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS, BASS_PLAYED_WITH, FINGERS, MUTED_THUMB, NAME, PICK_NOISE, PLAYED_WITH, SLAP, STRUM_CHORDS,
};
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::synth_playing::{
    instrument, sound, text, whole, NoteAtSample, RATE, UNDER_THE_LIMITER,
};

use crate::synths::guitar_lines::{line_note, placed_line, sample_at, LineNote};
use crate::synths::guitar_presets::played;

/// The six open strings; and a bass's four open strings and two notes of it.
const OPEN_STRINGS: [f64; 6] = [40.0, 45.0, 50.0, 55.0, 59.0, 64.0];
const BASS_STRINGS: [f64; 4] = [28.0, 33.0, 38.0, 43.0];
const BASS_FIFTH: [f64; 2] = [28.0, 35.0];
/// The step a chord is written on, in sixteenths, on a beat; and one between two beats, after a note on the beat.
const ON_THE_BEAT: i128 = 4;
const BETWEEN_BEATS: i128 = 6;
/// How hard a chord is played, and so softly that its string is silent, from 0 to 1.
const TOUCH: f64 = 0.8;
const UNHEARD: f64 = 1e-9;
/// A millisecond, in seconds.
const MILLISECOND: f64 = 0.001;

/// Whether a Guitar's Strum chords is on.
#[derive(Clone, Copy)]
enum StrumChords {
    On,
    Off,
}

/// A Guitar played a way in a mode, with no Pick noise, its Strum chords on or off.
fn guitar(own: &[(&str, Data)], strums: StrumChords) -> PlayedInstrument {
    let mut pairs = vec![
        (TYPE, text(NAME)),
        (STRUM_CHORDS, Data::Bool(matches!(strums, StrumChords::On))),
        (PICK_NOISE, whole(0)),
    ];
    pairs.extend(own.iter().cloned());
    instrument(sound(&[(OSCILLATORS, sound(&pairs)), (VOLUME, whole(UNDER_THE_LIMITER))]))
}

/// The bass played a way, by its file word.
fn bass(way: &str) -> Vec<(&'static str, Data)> {
    vec![(MODE, text(BASS)), (BASS_PLAYED_WITH, text(way))]
}

/// When each string of a chord written on a step starts after it, in milliseconds, a silent note on the beat before: when
/// what the chord plays first differs from what it plays with that string played too softly to hear.
fn string_starts(guitar: &PlayedInstrument, chord: &[f64], step: i128) -> Vec<f64> {
    let beat = [line_note(chord[0], ON_THE_BEAT, BETWEEN_BEATS)];
    let before = if step > ON_THE_BEAT { &beat[..] } else { &[] };
    let written = chord.iter().map(|pitch| line_note(*pitch, step, step + ON_THE_BEAT));
    let line: Vec<LineNote> = before.iter().copied().chain(written).collect();
    let marks = placed_line(guitar, &line);
    let playing = |silent: Option<usize>| -> Vec<f32> {
        let is_silent = |place: usize| place < before.len() || Some(place) == silent;
        let note = |(place, (note, marks)): (usize, (&LineNote, _))| NoteAtSample {
            pitch: note.pitch,
            marks,
            start: sample_at(note.start),
            end: sample_at(note.end),
            velocity: if is_silent(place) { UNHEARD } else { TOUCH },
        };
        let notes: Vec<NoteAtSample> =
            line.iter().zip(marks.iter().copied()).enumerate().map(note).collect();
        played(guitar, &notes, sample_at(step + ON_THE_BEAT))
    };
    let whole = playing(None);
    let from = sample_at(step);
    let start = |place: usize| {
        let without = playing(Some(before.len() + place));
        let mut samples = whole[from..].iter().zip(&without[from..]);
        let first = samples.position(|(all, others)| all != others);
        first.expect("the string sounds") as f64 / RATE / MILLISECOND
    };
    (0..chord.len()).map(start).collect()
}

/// How far from its wait a string starts at the most: a share of the wait, and a millisecond.
const SHARE_OF_WAIT: f64 = 0.1;

/// Assert that each string starts at its wait.
fn assert_starts(starts: &[f64], waits: &[f64], what: &str) {
    assert_eq!(starts.len(), waits.len(), "{what}");
    for (start, wait) in starts.iter().zip(waits) {
        let near = wait * SHARE_OF_WAIT + 1.0;
        assert!((start - wait).abs() <= near, "{what}: {starts:?} ms, not {waits:?}");
    }
}

/// A way a Guitar is played, as the settings that say so.
type PlayedWay = fn() -> Vec<(&'static str, Data)>;

/// A chord on a step, a way it is played, and when its strings start after the step, in milliseconds.
struct CrossedChord {
    way: PlayedWay,
    chord: &'static [f64],
    step: i128,
    waits: &'static [f64],
}

/// The electric guitar as it is without a setting, played with a pick, and played with the fingers; and the bass played
/// with a muted thumb and slapped.
const PICKED_ELECTRIC: PlayedWay = Vec::new;
const FINGERED_ELECTRIC: PlayedWay = || vec![(PLAYED_WITH, text(FINGERS))];
const THUMBED_BASS: PlayedWay = || bass(MUTED_THUMB);
const SLAPPED_BASS: PlayedWay = || bass(SLAP);

const CROSSED_CHORDS: [CrossedChord; 7] = [
    CrossedChord {
        way: PICKED_ELECTRIC,
        chord: &OPEN_STRINGS,
        step: ON_THE_BEAT,
        waits: &[0.0, 7.0, 14.0, 21.0, 28.0, 35.0],
    },
    CrossedChord {
        way: PICKED_ELECTRIC,
        chord: &OPEN_STRINGS,
        step: BETWEEN_BEATS,
        waits: &[35.0, 28.0, 21.0, 14.0, 7.0, 0.0],
    },
    CrossedChord {
        way: PICKED_ELECTRIC,
        chord: &[40.0, 45.0],
        step: ON_THE_BEAT,
        waits: &[0.0, 7.0],
    },
    CrossedChord {
        way: PICKED_ELECTRIC,
        chord: &[40.0, 64.0],
        step: ON_THE_BEAT,
        waits: &[0.0, 35.0],
    },
    CrossedChord {
        way: THUMBED_BASS,
        chord: &BASS_STRINGS,
        step: ON_THE_BEAT,
        waits: &[0.0, 10.0, 20.0, 30.0],
    },
    CrossedChord {
        way: THUMBED_BASS,
        chord: &BASS_STRINGS,
        step: BETWEEN_BEATS,
        waits: &[0.0, 10.0, 20.0, 30.0],
    },
    CrossedChord { way: SLAPPED_BASS, chord: &BASS_FIFTH, step: ON_THE_BEAT, waits: &[0.0, 0.0] },
];

#[test]
fn a_pick_and_a_thumb_cross_the_strings_of_a_chord_one_after_another() {
    for CrossedChord { way, chord, step, waits } in CROSSED_CHORDS {
        let own = way();
        let starts = string_starts(&guitar(&own, StrumChords::On), chord, step);
        assert_starts(&starts, waits, &format!("{own:?} {chord:?} at {step}"));
    }
}

#[test]
fn a_chords_strings_start_together_with_strum_chords_off() {
    let hands: &[(PlayedWay, &[f64])] = &[
        (PICKED_ELECTRIC, &OPEN_STRINGS),
        (FINGERED_ELECTRIC, &OPEN_STRINGS),
        (THUMBED_BASS, &BASS_STRINGS),
    ];
    for (way, chord) in hands {
        let own = way();
        let starts = string_starts(&guitar(&own, StrumChords::Off), chord, ON_THE_BEAT);
        assert!(starts.iter().all(|start| *start <= 1.0), "{own:?}: {starts:?} ms");
    }
}
