// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the Guitar's hand plays the notes of one chord while Strum chords is on: a pick and a thumb cross the strings one
//! after another, the fingers pluck a little apart, and keys pressed together sound as a hand reaches their strings.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_engine::song_events::{timed_track, TimedNote};
use llamatron_math::constants::units::PAIR;
use llamatron_math::Rational;
use llamatron_model::file::constants::file_format::{ChordSymbol, DoublingWords, PatternRowWords};
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::objects::track_type::TrackType;
use llamatron_synthesis::constants::spec::{MODE, OSCILLATORS, TYPE, VOLUME};
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS, BASS_PLAYED_WITH, FINGERS, FINGER_NOISE, MUTED_THUMB, NAME, PICK_NOISE, PLAYED_WITH,
    SLAP, STRUM_CHORDS,
};
use llamatron_tests::scenarios::{self, song_of_pattern};
use llamatron_tests::{exported_track_id, test_names::LEAD};

use crate::synths::guitar_lines::{
    decibels, line_note, placed_line, sample_at, LineNote, PlayedSamples,
};
use crate::synths::guitar_plucks::played;
use crate::synths::guitar_ringing::{key, pressed_on, TimedKey};
use crate::synths::guitar_steps::{
    at_whole_note_a_second, exported, pattern_of_notes, set_on_every_note, write_note, WrittenNote,
};
use crate::synths::testing::{
    energy_of, instrument, sound, text, whole, NoteAtSample, RATE, UNDER_THE_LIMITER,
};

/// The six open strings and four of their notes, and a bass's four open strings and two notes of it.
const OPEN_STRINGS: [f64; 6] = [40.0, 45.0, 50.0, 55.0, 59.0, 64.0];
const FOUR_FINGERS: [f64; 4] = [40.0, 55.0, 59.0, 64.0];
const BASS_STRINGS: [f64; 4] = [28.0, 33.0, 38.0, 43.0];
const BASS_FIFTH: [f64; 2] = [28.0, 35.0];
/// The step a chord is written on, in sixteenths, on a beat; and one between two beats, after a note on the beat.
const ON_THE_BEAT: i128 = 4;
const BETWEEN_BEATS: i128 = 6;
/// How hard a chord is played, and so softly that its string is silent, from 0 to 1.
const TOUCH: f64 = 0.8;
const UNHEARD: f64 = 1e-9;
/// How long a string's first moments are read, in seconds, and a millisecond.
const FIRST_MOMENTS: usize = (0.015 * RATE) as usize;
const MILLISECOND: f64 = 0.001;
/// How much softer each string that a pick or a thumb crosses is than the one before, in decibels, and how near.
const CROSSED_SOFTER: f64 = 0.45;
const NEARLY: f64 = 0.3;

/// Whether a Guitar's Strum chords is on.
#[derive(Clone, Copy)]
enum StrumChords {
    On,
    Off,
}

/// A Guitar played a way in a mode, without the noises of its hands, its Strum chords on or off.
fn guitar(own: &[(&str, Data)], strums: StrumChords) -> Instrument {
    let mut pairs = vec![
        (TYPE, text(NAME)),
        (STRUM_CHORDS, Data::Bool(matches!(strums, StrumChords::On))),
        (PICK_NOISE, whole(0)),
        (FINGER_NOISE, whole(0)),
    ];
    pairs.extend(own.iter().cloned());
    instrument(sound(&[(OSCILLATORS, sound(&pairs)), (VOLUME, whole(UNDER_THE_LIMITER))]))
}

/// A way of playing the electric guitar and the bass, by its file word.
fn electric(way: &str) -> Vec<(&'static str, Data)> {
    vec![(PLAYED_WITH, text(way))]
}

fn bass(way: &str) -> Vec<(&'static str, Data)> {
    vec![(MODE, text(BASS)), (BASS_PLAYED_WITH, text(way))]
}

/// Each string of a chord written on one step, by itself: what the chord plays less what it plays with the string played
/// too softly to hear, from the step on.
struct ChordStrings {
    strings: Vec<Vec<f32>>,
}

impl ChordStrings {
    /// The strings of a chord on a step of a line, after a silent note on the beat before.
    fn new(guitar: &Instrument, chord: &[f64], step: i128) -> ChordStrings {
        let beat = [line_note(chord[0], ON_THE_BEAT, BETWEEN_BEATS)];
        let written = chord.iter().map(|pitch| line_note(*pitch, step, step + ON_THE_BEAT));
        let before = if step > ON_THE_BEAT { &beat[..] } else { &[] };
        let line: Vec<LineNote> = before.iter().copied().chain(written).collect();
        let marks = placed_line(guitar, &line);
        let end = sample_at(step + ON_THE_BEAT) as usize;
        let playing = |silent: usize| -> Vec<f32> {
            let mut touches = vec![TOUCH; line.len()];
            touches[..before.len()].fill(UNHEARD);
            touches.iter_mut().skip(silent).take(1).for_each(|touch| *touch = UNHEARD);
            let note = |(place, (note, marks)): (usize, (&LineNote, _))| NoteAtSample {
                pitch: note.pitch,
                marks,
                start: sample_at(note.start) as usize,
                end: sample_at(note.end) as usize,
                velocity: touches[place],
            };
            let notes: Vec<NoteAtSample> =
                line.iter().zip(marks.iter().copied()).enumerate().map(note).collect();
            played(guitar, &notes, end)
        };
        let whole = playing(usize::MAX);
        let from = sample_at(step) as usize;
        let one = |place: usize| -> Vec<f32> {
            let without = playing(before.len() + place);
            whole[from..].iter().zip(&without[from..]).map(|(all, others)| all - others).collect()
        };
        ChordStrings { strings: (0..chord.len()).map(one).collect() }
    }

    /// The sample each string is first heard at.
    fn first_samples(&self) -> Vec<usize> {
        let first = |string: &Vec<f32>| string.iter().position(|sample| *sample != 0.0);
        self.strings.iter().map(|string| first(string).expect("the string sounds")).collect()
    }

    /// When each string starts after the step, in milliseconds.
    fn starts(&self) -> Vec<f64> {
        let milliseconds = |sample: usize| sample as f64 / RATE / MILLISECOND;
        self.first_samples().into_iter().map(milliseconds).collect()
    }

    /// The energy of each string's first moments.
    fn first_energies(&self) -> Vec<f64> {
        let first =
            |(string, from): (&Vec<f32>, usize)| energy_of(&string[from..from + FIRST_MOMENTS]);
        self.strings.iter().zip(self.first_samples()).map(first).collect()
    }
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
const FINGERED_ELECTRIC: PlayedWay = || electric(FINGERS);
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
        let strings = ChordStrings::new(&guitar(&own, StrumChords::On), chord, step);
        assert_starts(&strings.starts(), waits, &format!("{own:?} {chord:?} at {step}"));
    }
}

#[test]
fn each_string_that_a_pick_or_a_thumb_crosses_is_a_little_softer() {
    let hands: [(PlayedWay, &[f64]); PAIR] =
        [(PICKED_ELECTRIC, &OPEN_STRINGS), (THUMBED_BASS, &BASS_STRINGS)];
    for (way, chord) in hands {
        let own = way();
        let energies = |strums: StrumChords| {
            ChordStrings::new(&guitar(&own, strums), chord, ON_THE_BEAT).first_energies()
        };
        let (crossed, together) = (energies(StrumChords::On), energies(StrumChords::Off));
        for (place, (crossed, together)) in crossed.iter().zip(&together).enumerate() {
            let softer = decibels(*together, *crossed);
            let expected = CROSSED_SOFTER * place as f64;
            assert!((softer - expected).abs() <= NEARLY, "{own:?}, string {place}: {softer} dB");
        }
    }
}

/// When each of four fingers plucks its string after the step, when the thumb brushes the lowest strings, when a finger
/// plucks after the thumb, and when a second finger plucks a bass after the first, in milliseconds.
const FINGERS_PLUCK: [RangeInclusive<f64>; 4] = [0.0..=1.0, 0.5..=5.5, 2.0..=10.0, 3.5..=14.5];
const THUMB_BRUSHES: [f64; 3] = [0.0, 10.0, 20.0];
const AFTER_THE_THUMB: RangeInclusive<f64> = 0.5..=14.5;
const SECOND_ON_BASS: RangeInclusive<f64> = 1.0..=5.5;

#[test]
fn the_fingers_pluck_a_chord_a_little_apart_and_the_thumb_brushes_the_lowest_strings() {
    let hand = guitar(&electric(FINGERS), StrumChords::On);
    let four = ChordStrings::new(&hand, &FOUR_FINGERS, ON_THE_BEAT).starts();
    let is_within = |(start, within): (&f64, RangeInclusive<f64>)| within.contains(start);
    assert!(four.iter().zip(FINGERS_PLUCK).all(is_within), "four fingers: {four:?} ms");
    let six = ChordStrings::new(&hand, &OPEN_STRINGS, ON_THE_BEAT).starts();
    let (brushed, fingers) = six.split_at(THUMB_BRUSHES.len());
    assert_starts(brushed, &THUMB_BRUSHES, "the thumb");
    let last_brushed = brushed[brushed.len() - 1];
    let is_after_thumb = |start: &f64| AFTER_THE_THUMB.contains(&(start - last_brushed));
    assert!(fingers.iter().all(is_after_thumb), "six strings: {six:?} ms");
    let bass = guitar(&bass(FINGERS), StrumChords::On);
    let two = ChordStrings::new(&bass, &BASS_FIFTH, ON_THE_BEAT).starts();
    assert!(SECOND_ON_BASS.contains(&(two[1] - two[0])), "two on a bass: {two:?} ms");
}

#[test]
fn a_finger_plucks_its_string_as_hard_in_a_chord_as_alone() {
    let energies = |strums: StrumChords| {
        let hand = guitar(&electric(FINGERS), strums);
        ChordStrings::new(&hand, &FOUR_FINGERS, ON_THE_BEAT).first_energies()
    };
    for (spread, together) in energies(StrumChords::On).iter().zip(energies(StrumChords::Off)) {
        let softer = decibels(together, *spread);
        assert!(softer.abs() <= NEARLY, "{softer} dB");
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
        let together = guitar(&own, StrumChords::Off);
        let starts = ChordStrings::new(&together, chord, ON_THE_BEAT).starts();
        assert!(starts.iter().all(|start| *start <= 1.0), "{own:?}: {starts:?} ms");
    }
}

/// E3 G3 B3 E4, the lowest first, and the velocity that a written note is played at.
const WRITTEN_CHORD: [u8; 4] = [52, 55, 59, 64];
const VELOCITY: u8 = 100;

/// The notes of some chords, one after another, as the export of the set that plays them has them.
struct ExportedChords {
    guitar: Instrument,
    notes: Vec<NoteAtSample>,
}

impl ExportedChords {
    /// The chord on each of some steps, so many seconds apart, on a Guitar.
    fn new(guitar: Instrument, count: usize, apart: f64) -> ExportedChords {
        let written = |place: usize| {
            let start = place as f64 * apart;
            let [note, ..] = WRITTEN_CHORD;
            WrittenNote { note, start, end: start + apart, velocity: VELOCITY }
        };
        let roots: Vec<WrittenNote> = (0..count).map(written).collect();
        let mut pattern = pattern_of_notes(&roots, count as f64 * apart);
        for (row, value) in [
            (PatternRowWords::CHORD, text(ChordSymbol::SCALE_TRIAD)),
            (PatternRowWords::INVERSION, whole(1)),
            (PatternRowWords::DOUBLE, text(DoublingWords::TOP_DOWN)),
        ] {
            set_on_every_note(&mut pattern, row, &value);
        }
        let set = at_whole_note_a_second(&guitar, pattern);
        let grid = scenarios::rendered(&set);
        let track = exported_track_id(&grid, LEAD);
        let exported = timed_track(&grid, track).expect("the song plays").expect("its track");
        let sample = |note: &TimedNote| (note.seconds * RATE).round() as usize;
        let is_end = |start: &TimedNote, note: &&TimedNote| {
            note.velocity == 0 && note.pitch == start.pitch && note.seconds > start.seconds
        };
        let sent = |start: &TimedNote| {
            let end = exported.notes.iter().find(|note| is_end(start, note));
            NoteAtSample {
                pitch: start.pitch as f64,
                marks: start.details.marks,
                start: sample(start),
                end: sample(end.expect("the note ends")),
                velocity: start.velocity as f64 / MAX_VELOCITY,
            }
        };
        let notes = exported.notes.iter().filter(|note| note.velocity > 0).map(sent).collect();
        ExportedChords { guitar, notes }
    }

    /// The times from the first start of a string to the last in each chord, in milliseconds.
    fn spreads(&self, strings: usize, apart: f64) -> Vec<f64> {
        let end = |place: usize| ((place / strings + 1) as f64 * apart * RATE) as usize;
        let places: Vec<usize> = (0..self.notes.len()).collect();
        let whole = played(&self.guitar, &self.notes, end(self.notes.len() - 1));
        let starts = map_on_threads(&places, |place| {
            let mut without = self.notes.clone();
            without[*place].velocity = UNHEARD;
            let others = played(&self.guitar, &without, end(*place));
            let first = whole.iter().zip(&others).position(|(all, others)| all != others);
            first.expect("the string sounds") as f64 / RATE / MILLISECOND
        });
        let spread = |chord: &[f64]| {
            let last = chord.iter().copied().fold(f64::MIN, f64::max);
            last - chord.iter().copied().fold(f64::MAX, f64::min)
        };
        starts.chunks(strings).map(spread).collect()
    }
}

#[test]
fn the_fingers_pluck_no_two_chords_with_the_same_spread() {
    let (count, apart, least_differ) = (20, 0.25, 10);
    let strings = WRITTEN_CHORD.len();
    let hand = guitar(&electric(FINGERS), StrumChords::On);
    let chords = ExportedChords::new(hand, count, apart);
    let first: Vec<f64> = chords.notes[..strings].iter().map(|note| note.pitch).collect();
    assert_eq!(
        (chords.notes.len(), first),
        (count * strings, WRITTEN_CHORD.map(f64::from).to_vec())
    );
    let spreads = chords.spreads(strings, apart);
    let is_apart = |pair: &&[f64]| (pair[1] - pair[0]).abs() >= 1.0;
    let differ = spreads.windows(PAIR).filter(is_apart).count();
    assert!(differ >= least_differ, "{differ} pairs of neighbors differ: {spreads:?} ms");
}

/// What the export of four notes plays, each so many steps of a sixty-fourth after the one before.
fn exported_notes(guitar: &Instrument, apart: usize) -> PlayedSamples {
    let (steps, steps_a_whole_note, quarters) = (32, 64, 4);
    let (step_size, lasts) = (Rational::new(1, steps_a_whole_note), Rational::new(1, quarters));
    let mut pattern = Pattern::blank(steps, None, TrackType::Normal, step_size).expect("a pattern");
    for (place, note) in WRITTEN_CHORD.into_iter().enumerate() {
        write_note(&mut pattern, place * apart, (note, VELOCITY), lasts);
    }
    exported(&song_of_pattern(pattern, TrackType::Normal, guitar.clone()))
}

#[test]
fn a_chord_written_a_sixty_fourth_apart_sounds_the_same_with_strum_chords_on_and_off() {
    for own in [vec![], electric(FINGERS)] {
        let [on, off] = [StrumChords::On, StrumChords::Off]
            .map(|strums| exported_notes(&guitar(&own, strums), 1));
        assert!(on.first_sound().is_some(), "{own:?}: it is heard");
        assert!(on.samples == off.samples, "{own:?}: the same samples");
    }
}

#[test]
fn two_exports_of_a_guitars_chord_with_one_seed_are_the_same() {
    let chord = || {
        let ([note, ..], end) = (WRITTEN_CHORD, 0.5);
        let chords = [WrittenNote { note, start: 0.0, end, velocity: VELOCITY }];
        let mut pattern = pattern_of_notes(&chords, 1.0);
        set_on_every_note(&mut pattern, PatternRowWords::CHORD, &text(ChordSymbol::SCALE_TRIAD));
        pattern
    };
    for own in [vec![], electric(FINGERS)] {
        let guitar = guitar(&own, StrumChords::On);
        let export = || exported(&at_whole_note_a_second(&guitar, chord()));
        let (first, second) = (export(), export());
        assert!(first.first_sound().is_some(), "{own:?}: it is heard");
        assert!(first.samples == second.samples, "{own:?}: the same samples");
    }
}

/// Keys pressed at moments, in milliseconds, a way the Guitar is played, when each string is plucked after the first, in
/// milliseconds, and the share of that time that chance adds or takes.
struct PressedChord {
    way: PlayedWay,
    pressed: [f64; PRESSED_NOTES.len()],
    plucked: [f64; PRESSED_NOTES.len()],
    chance: f64,
}

/// The notes of the keys, a string each, and how near a string is to when it is to be plucked, in milliseconds.
const PRESSED_NOTES: [u8; 4] = [45, 50, 55, 59];
const NEAR_ITS_PLUCK: f64 = 1.5;

const PRESSED_CHORDS: [PressedChord; 3] = [
    PressedChord {
        way: PICKED_ELECTRIC,
        pressed: [0.0, 1.0, 2.0, 4.0],
        plucked: [0.0, 7.0, 14.0, 21.0],
        chance: 0.1,
    },
    PressedChord {
        way: PICKED_ELECTRIC,
        pressed: [0.0, 10.0, 20.0, 30.0],
        plucked: [0.0, 10.0, 20.0, 30.0],
        chance: 0.0,
    },
    PressedChord {
        way: FINGERED_ELECTRIC,
        pressed: [0.0, 0.5, 1.0, 2.0],
        plucked: [0.0, 3.0, 6.0, 9.0],
        chance: 0.5,
    },
];

#[test]
fn keys_pressed_together_are_plucked_as_a_hand_reaches_their_strings() {
    let (seconds, down) = (0.4, 0.3);
    for PressedChord { way, pressed, plucked, chance } in PRESSED_CHORDS {
        let own = way();
        let hand = guitar(&own, StrumChords::On);
        let keys: Vec<TimedKey> = PRESSED_NOTES
            .iter()
            .zip(pressed)
            .map(|(note, at)| key(*note, at * MILLISECOND, down))
            .collect();
        let whole = pressed_on(&hand, &keys, seconds);
        let first = |place: usize| {
            let mut without = keys.clone();
            without[place] = keys[place].silent();
            let others = pressed_on(&hand, &without, seconds);
            let heard = whole.iter().zip(&others).position(|(all, others)| all != others);
            heard.expect("the key sounds") as f64 / RATE / MILLISECOND
        };
        let starts: Vec<f64> = (0..keys.len()).map(first).collect();
        for (start, wait) in starts.iter().zip(plucked) {
            let off = (start - starts[0] - wait).abs();
            let near = NEAR_ITS_PLUCK + chance * wait;
            assert!(off <= near, "{own:?} {pressed:?}: {starts:?} ms");
        }
    }
}
