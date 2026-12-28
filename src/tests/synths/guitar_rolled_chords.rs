// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Chords of keys rolled into each other on the Guitar, each chord's keys down before the last one's come up: every note
//! within the hand's reach of the others, and in tune.

use std::collections::BTreeMap;
use std::ops::Range;

use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::Instrument;
use llamatron_playback::realtime::timeline::TimelineEvent;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::synth::oscillators::guitar::constants::{PLECTRUM, TAPPING};

use super::guitar_chord_keys::{
    electric, is_moved_start, is_start, place_of, rolled, sent, Triad, C_MAJOR, D_MINOR, E_MAJOR,
    G_STRING, REACH, ROLLED,
};
use super::guitar_ringing::{key, pressed_on, TimedKey};
use super::guitar_tapping::{cents_at, SETTLED, WINDOW};

/// How long after another each key of a chord lands, and each chord after another; and how long after the keys of the
/// next chord have landed those of a chord come up, in seconds.
struct RolledChords {
    keys_apart: f64,
    chords_apart: f64,
    overlap: f64,
}

/// The chords pressed as three chords, and as one run of nine keys.
const ROLLS: [RolledChords; 2] = [
    RolledChords { keys_apart: ROLLED, chords_apart: 0.4, overlap: 0.1 },
    RolledChords { keys_apart: 0.1, chords_apart: 0.3, overlap: 0.05 },
];

impl RolledChords {
    /// The keys of C major, D minor and E major.
    fn keys(&self) -> Vec<TimedKey> {
        let chord = |(place, notes): (u32, Triad)| {
            let lands = f64::from(place) * self.chords_apart;
            (0..).zip(notes).map(move |(finger, note)| {
                let down = lands + f64::from(finger) * self.keys_apart;
                key(note, down, down + self.chords_apart + self.overlap)
            })
        };
        (0..).zip([C_MAJOR, D_MINOR, E_MAJOR]).flat_map(chord).collect()
    }
}

/// The shapes the hand is in, one after each start or end of a note: the fret of each string that a note sounds on.
fn shapes(sent: &[TimelineEvent]) -> Vec<BTreeMap<usize, i64>> {
    let mut sounding: BTreeMap<usize, (i64, i64)> = BTreeMap::new();
    let mut shapes = Vec::new();
    for event in sent {
        let (string, fret) = place_of(event);
        sounding.retain(|_, (note, _)| *note != event.number);
        if is_start(event) {
            sounding.insert(string, (event.number, fret));
        }
        shapes.push(sounding.iter().map(|(string, (_, fret))| (*string, *fret)).collect());
    }
    shapes
}

/// What the chords are played with, and how many hands fret them: with a pick one, tapped both.
const PLAYED_WITH_HANDS: [(&str, usize); 2] = [(PLECTRUM, 1), (TAPPING, 2)];

/// The rolls played with each, and by how many hands they are fretted.
fn rolls_played() -> impl Iterator<Item = ((&'static str, usize), &'static RolledChords)> {
    ROLLS.iter().flat_map(|roll| PLAYED_WITH_HANDS.map(|played| (played, roll)))
}

/// Whether some hands reach every fretted note of a shape.
fn is_reached_by(hands: usize, shape: &BTreeMap<usize, i64>) -> bool {
    let mut frets: Vec<i64> = shape.values().copied().filter(|fret| *fret > 0).collect();
    frets.sort_unstable();
    let mut lowest_of_hands: Vec<i64> = Vec::new();
    for fret in frets {
        if lowest_of_hands.last().is_none_or(|lowest| fret - lowest > REACH) {
            lowest_of_hands.push(fret);
        }
    }
    lowest_of_hands.len() <= hands
}

#[test]
fn chords_rolled_into_each_other_stay_in_the_hands_reach() {
    for ((played_with, hands), roll) in rolls_played() {
        let sent = sent(&electric(played_with), &roll.keys());
        for shape in shapes(&sent) {
            let apart = roll.keys_apart;
            assert!(is_reached_by(hands, &shape), "{hands} hands, {apart} s apart: {shape:?}");
        }
    }
}

/// How often a string's pitch is read, in seconds, and how many times after the first.
const READ_EVERY: f64 = 0.010;
const READINGS: u32 = 20;
/// The most cents that a string is above its pitch by its own swing, the plain G string and any other, and the most
/// that it is under it.
const G_STRING_SWING: f64 = 10.0;
const SWING: f64 = 7.0;
const UNDER_ITS_PITCH: f64 = 2.0;

/// How far a note played alone on a string is above its pitch, in cents, reading after reading from a time, or until the
/// string is another note's.
fn sharpness(alone: &[f32], note: i64, sounds: &Range<f64>) -> Vec<f64> {
    let times = (0..=READINGS).map(|reading| sounds.start + f64::from(reading) * READ_EVERY);
    times
        .take_while(|at| at + WINDOW / 2.0 <= sounds.end)
        .map(|at| cents_at(alone, (at, WINDOW), note as f64))
        .collect()
}

/// What is wrong with how far a note on a string is above its pitch, reading after reading: further than a string is
/// sharp by its own swing, the plain G string the most; under its pitch; or rising, as a bend does and no swing.
fn bend_faults(sharpness: &[f64], string: usize) -> Vec<String> {
    let most = if string == G_STRING { G_STRING_SWING } else { SWING };
    let (lowest, highest) = sharpness
        .iter()
        .fold((f64::MAX, f64::MIN), |(low, high), one| (low.min(*one), high.max(*one)));
    let rise = sharpness.windows(PAIR).map(|pair| pair[1] - pair[0]).fold(f64::MIN, f64::max);
    let faults = [
        (highest > most, format!("{highest:.1} cents high")),
        (lowest < -UNDER_ITS_PITCH, format!("{lowest:.1} cents high at its lowest")),
        (rise > 1.0, format!("rises by {rise:.1} cents between two readings")),
    ];
    faults.into_iter().filter(|(is_wrong, _)| *is_wrong).map(|(_, what)| what).collect()
}

/// The keys of a chord or a run on a Guitar, what it is played with, and the notes they are sent as.
struct Pressed {
    guitar: Instrument,
    played_with: &'static str,
    keys: Vec<TimedKey>,
    sent: Vec<TimelineEvent>,
}

impl Pressed {
    /// Some keys on the Guitar of these tests played with a word of Played with.
    fn new(played_with: &'static str, keys: Vec<TimedKey>) -> Pressed {
        let guitar = electric(played_with);
        let sent = sent(&guitar, &keys);
        Pressed { guitar, played_with, keys, sent }
    }

    /// When a string that a note starts on is another note's, in seconds.
    fn taken(&self, start: &TimelineEvent) -> f64 {
        let is_next = |event: &&TimelineEvent| {
            let is_later = is_start(event) && event.seconds > start.seconds;
            is_later && place_of(event).0 == place_of(start).0
        };
        self.sent.iter().find(is_next).map_or(f64::MAX, |event| event.seconds)
    }

    /// The key whose note an event starts: the last of its pitch that was down by then, by its place.
    fn key_of(&self, start: &TimelineEvent) -> usize {
        let is_its = |key: &TimedKey| key.has_pressed(start.number, start.seconds);
        self.keys.iter().rposition(is_its).expect("a key starts it")
    }

    /// Where the notes that some events start bend, each read from so long after its event.
    fn bends(&self, starts: &[&TimelineEvent], after: f64) -> Vec<String> {
        let seconds = 1.4;
        let whole = pressed_on(&self.guitar, &self.keys, seconds);
        let faults = map_on_threads(starts, |start| {
            let mut without = self.keys.clone();
            let place = self.key_of(start);
            without[place] = self.keys[place].silent();
            let others = pressed_on(&self.guitar, &without, seconds);
            let alone: Vec<f32> = whole.iter().zip(&others).map(|(all, one)| all - one).collect();
            let sounds = start.seconds + after..self.taken(start);
            let high = sharpness(&alone, start.number, &sounds);
            assert!(!high.is_empty(), "it sounds long enough to be read");
            let (played_with, on) = (self.played_with, place_of(start));
            let TimelineEvent { number, seconds, .. } = start;
            let named =
                |what| format!("{played_with}: {number} at {seconds:.3} s on {on:?}: {what}");
            bend_faults(&high, on.0).into_iter().map(named).collect::<Vec<String>>()
        });
        faults.concat()
    }
}

#[test]
fn no_note_of_chords_rolled_into_each_other_bends() {
    let mut faults = Vec::new();
    for ((played_with, _), roll) in rolls_played() {
        let pressed = Pressed::new(played_with, roll.keys());
        let is_first = |event: &&TimelineEvent| is_start(event) && !is_moved_start(event);
        let starts: Vec<&TimelineEvent> = pressed.sent.iter().filter(is_first).collect();
        assert_eq!(starts.len(), pressed.keys.len(), "every key starts a note");
        faults.extend(pressed.bends(&starts, SETTLED));
    }
    assert!(faults.is_empty(), "{} faults: {faults:#?}", faults.len());
}

#[test]
fn no_note_that_moves_to_another_string_bends() {
    let (after, moves) = (0.020, 2);
    let mut faults = Vec::new();
    for (played_with, _) in PLAYED_WITH_HANDS {
        let pressed = Pressed::new(played_with, rolled(E_MAJOR, ROLLED));
        let moved: Vec<&TimelineEvent> = pressed.sent.iter().filter(is_moved_start).collect();
        assert_eq!(moved.len(), moves, "two notes move");
        faults.extend(pressed.bends(&moved, after + WINDOW / 2.0));
    }
    assert!(faults.is_empty(), "{} faults: {faults:#?}", faults.len());
}
