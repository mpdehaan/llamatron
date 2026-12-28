// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Chords from the keys of a MIDI keyboard on the Guitar, whichever of their keys lands first: every note on a string of
//! its own within the hand's reach, a note that has begun to sound moving to another string where the chord needs it
//! there, with no second pluck and no click, and ending with its key.

use llamatron_math::constants::units::PAIR;
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::objects::instrument::Instrument;
use llamatron_playback::realtime::keys::KeyEngine;
use llamatron_playback::realtime::timeline::TimelineEvent;
use llamatron_synthesis::dsp::testing::largest_jump;
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks, NoteStyle};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    FINGER_NOISE, PICK_NOISE, PLAYED_WITH, PLECTRUM, POSITION, STRINGS_RING, TAPPING, WRITTEN,
};

use super::guitar_lines::{between, decibels};
use super::guitar_noises::power_in;
use super::guitar_plucks::{played, preset_named, preset_with, PICKED};
use super::guitar_ringing::{key, playback_of, pressed_on, TimedKey};
use super::testing::{
    cents, energy_of, partial_near, power_at, squared, text, whole, NoteAtSample, RATE,
};

/// The strings, by their places from the lowest, and the fret the hand is at.
pub(crate) const D_STRING: usize = 2;
pub(crate) const G_STRING: usize = 3;
pub(crate) const B_STRING: usize = 4;
pub(crate) const HIGH_E: usize = 5;
pub(crate) const FIFTH_FRET: i128 = 5;
/// How far apart the frets of one hand are at the most.
pub(crate) const REACH: i64 = 4;
/// How many notes a chord of three has, and such a chord, the lowest note first.
const TRIAD: usize = 3;
pub(crate) type Triad = [u8; TRIAD];
/// C major, D minor and E major around middle C.
pub(crate) const C_MAJOR: Triad = [60, 64, 67];
pub(crate) const D_MINOR: Triad = [62, 65, 69];
pub(crate) const E_MAJOR: Triad = [64, 68, 71];
/// How long after another a key of a rolled chord lands, how long after another one lands while the first is still to be
/// plucked, and when a chord's keys come up, in seconds.
pub(crate) const ROLLED: f64 = 0.008;
const BEFORE_THE_PLUCK: f64 = 0.0005;
const UP: f64 = 0.5;
/// How long the sound around a move is read, and how long a chord with a move is heard, in seconds.
const AROUND: f64 = 0.020;
const MOVE_HEARD: f64 = 0.3;

/// A place on a string: the string, counted from the lowest, and the fret.
pub(crate) type OnString = (usize, i64);
/// The places of a chord's notes, the lowest note's first.
pub(crate) type TriadShape = [OnString; TRIAD];

/// The first Electric sound with its hand at the fifth fret and no noise of its hands, played with a word of Played with.
pub(crate) fn electric(played_with: &str) -> Instrument {
    let own = [
        (PICK_NOISE, whole(0)),
        (FINGER_NOISE, whole(0)),
        (POSITION, whole(FIFTH_FRET)),
        (PLAYED_WITH, text(played_with)),
    ];
    preset_with(PICKED, &own)
}

/// A chord's keys pressed one after another in the order given, all up together.
pub(crate) fn rolled(chord: Triad, apart: f64) -> Vec<TimedKey> {
    (0..).zip(chord).map(|(place, note)| key(note, f64::from(place) * apart, UP)).collect()
}

/// A chord's keys in another order: the places of the first, the second and the third to land.
fn ordered(chord: Triad, order: [usize; TRIAD]) -> Triad {
    order.map(|place| chord[place])
}

/// The notes that some keys on a Guitar are sent as, each start and each end.
pub(crate) fn sent(guitar: &Instrument, keys: &[TimedKey]) -> Vec<TimelineEvent> {
    let playback = playback_of(guitar, keys);
    let kinds = [NOTE_ON, NOTE_OFF].map(i64::from);
    let transport = playback.key_transport(KeyEngine::Song);
    let sent = transport.sent_events().iter().filter(|event| kinds.contains(&event.kind));
    sent.cloned().collect()
}

/// Whether an event starts a note.
pub(crate) fn is_start(event: &TimelineEvent) -> bool {
    event.kind == i64::from(NOTE_ON)
}

/// Whether an event starts a note where it moves to.
pub(crate) fn is_moved_start(event: &&TimelineEvent) -> bool {
    is_start(event) && event.details.marks.style.moved
}

/// The string and the fret an event's note is on.
pub(crate) fn place_of(event: &TimelineEvent) -> OnString {
    let place = event.details.marks.style.place.expect("a string reaches it");
    (place.lane(), place.position())
}

/// Where each note that some keys on a Guitar play is in the end, in the order of the keys, and how many of them moved.
pub(crate) fn last_places(guitar: &Instrument, keys: &[TimedKey]) -> (Vec<OnString>, usize) {
    let sent = sent(guitar, keys);
    let mut places: Vec<(i64, OnString)> = Vec::new();
    for event in sent.iter().filter(|event| is_start(event)) {
        let is_of_note = |(note, _): &&mut (i64, OnString)| *note == event.number;
        let moving = places.iter_mut().rev().find(is_of_note).filter(|_| is_moved_start(&event));
        match moving {
            Some((_, place)) => *place = place_of(event),
            None => places.push((event.number, place_of(event))),
        }
    }
    let moved = sent.iter().filter(is_moved_start).count();
    (places.into_iter().map(|(_, place)| place).collect(), moved)
}

/// The orders that a chord's keys land in: from the lowest, from the highest, and the middle one first.
const RISING: [usize; TRIAD] = [0, 1, 2];
const FALLING: [usize; TRIAD] = [2, 1, 0];
const MIDDLE_FIRST: [usize; TRIAD] = [1, 2, 0];
/// The shapes that those chords are played in, the lowest note's place first.
pub(crate) const LOW_C: TriadShape = [(G_STRING, 5), (B_STRING, 5), (HIGH_E, 3)];
const HIGH_C: TriadShape = [(D_STRING, 10), (G_STRING, 9), (B_STRING, 8)];
pub(crate) const D_SHAPE: TriadShape = [(G_STRING, 7), (B_STRING, 6), (HIGH_E, 5)];
pub(crate) const E_SHAPE: TriadShape = [(G_STRING, 9), (B_STRING, 9), (HIGH_E, 7)];
/// Chords, each the order its keys land in, its shape in the end and how many of its notes move.
const LANDED_CHORDS: [(Triad, [usize; TRIAD], TriadShape, usize); 9] = [
    (C_MAJOR, RISING, LOW_C, 0),
    (C_MAJOR, FALLING, HIGH_C, 0),
    (C_MAJOR, MIDDLE_FIRST, LOW_C, 0),
    (D_MINOR, RISING, D_SHAPE, 0),
    (D_MINOR, FALLING, D_SHAPE, 0),
    (D_MINOR, MIDDLE_FIRST, D_SHAPE, 0),
    (E_MAJOR, RISING, E_SHAPE, 2),
    (E_MAJOR, FALLING, E_SHAPE, 0),
    (E_MAJOR, MIDDLE_FIRST, E_SHAPE, 0),
];

#[test]
fn a_chord_of_keys_is_whole_in_the_hands_reach_whichever_key_lands_first() {
    for guitar in [PLECTRUM, TAPPING].map(electric) {
        for (chord, order, shape, moved) in LANDED_CHORDS {
            let keys = rolled(ordered(chord, order), ROLLED);
            let expected = order.map(|place| shape[place]).to_vec();
            let read = last_places(&guitar, &keys);
            assert_eq!(read, (expected, moved), "{chord:?} in the order {order:?}");
        }
    }
}

/// The level of the first partial of each note of a chord a tenth of a second after its first key.
fn levels_of(playing: &[f32], chord: Triad) -> [f64; TRIAD] {
    let (from, to) = (0.1, 0.2);
    chord.map(|note| power_at(between(playing, from, to), frequency_of(f64::from(note))))
}

#[test]
fn every_note_of_a_picked_chord_is_as_loud_whichever_key_lands_first() {
    let guitar = electric(PLECTRUM);
    let [rising, falling] = [RISING, FALLING].map(|order| {
        let keys = rolled(ordered(E_MAJOR, order), ROLLED);
        levels_of(&pressed_on(&guitar, &keys, MOVE_HEARD), E_MAJOR)
    });
    for (note, (rising, falling)) in E_MAJOR.iter().zip(rising.iter().zip(falling)) {
        let louder = decibels(*rising, falling);
        assert!(louder.abs() <= 1.0, "note {note}: {louder} dB louder with the lowest key first");
    }
}

/// How many of each chord are picked one after another.
const REPEATS: usize = 4;

#[test]
fn chords_picked_one_after_another_start_alike() {
    // Eighth notes at 100 beats a minute, the keys of a chord down together; the pick rests 8 ms.
    let (apart, down, rests, start) = (0.3, 0.25, 0.008, 0.050);
    let (most_from_mean, highest_peak) = (2.0, 4.0);
    let chords: Vec<Triad> =
        [C_MAJOR, D_MINOR, E_MAJOR].iter().flat_map(|chord| [*chord; REPEATS]).collect();
    let at: Vec<f64> = (0..chords.len()).map(|place| place as f64 * apart).collect();
    let keys: Vec<TimedKey> = chords
        .iter()
        .zip(&at)
        .flat_map(|(chord, at)| chord.map(|note| key(note, *at, at + down)))
        .collect();
    let playing = pressed_on(&preset_named(PICKED), &keys, chords.len() as f64 * apart);
    let starts = |seconds: f64| {
        let of_chord = |at: &f64| between(&playing, at + rests, at + rests + seconds);
        at.iter().map(of_chord).collect::<Vec<&[f32]>>()
    };
    let largest = |samples: &&[f32]| samples.iter().fold(0.0, |most: f32, one| most.max(one.abs()));
    let levels: Vec<f64> = starts(start).iter().map(|one| decibels(energy_of(one), 1.0)).collect();
    let peaks: Vec<f64> = starts(apart - rests)
        .iter()
        .map(|one| decibels(squared(f64::from(largest(one))), 1.0))
        .collect();
    let mean = |values: &[f64]| values.iter().sum::<f64>() / values.len() as f64;
    let [level, peak] = [&levels, &peaks].map(|values| mean(values));
    let is_even = levels.iter().all(|one| (one - level).abs() <= most_from_mean);
    assert!(is_even, "{levels:?}, their mean {level}");
    let has_no_peak = peaks.iter().all(|one| one - peak <= highest_peak);
    assert!(has_no_peak, "{peaks:?}, their mean {peak}");
}

/// What a Guitar plays of the notes that some keys are sent as with every note where it is in the end from its first
/// start, or, where it moves before it is plucked, from its move.
fn played_unmoved(guitar: &Instrument, sent: &[TimelineEvent], seconds: f64) -> Vec<f32> {
    let sample = |seconds: f64| (seconds * RATE).round() as usize;
    let starts = sent.iter().filter(|event| is_start(event) && !event.details.marks.style.moved);
    let notes: Vec<NoteAtSample> = starts
        .map(|first| {
            let moved =
                sent.iter().filter(is_moved_start).rfind(|event| event.number == first.number);
            let last = moved.unwrap_or(first);
            let style = last.details.marks.style;
            let starts = if style.moved && style.moved_since == 0 { last } else { first };
            let style = NoteStyle { moved: false, moved_since: 0, ..style };
            NoteAtSample {
                pitch: first.number as f64,
                marks: NoteMarks { style, ..NoteMarks::default() },
                start: sample(starts.seconds),
                end: sample(UP),
                velocity: first.value as f64 / MAX_VELOCITY,
            }
        })
        .collect();
    played(guitar, &notes, sample(seconds))
}

/// The first E major on a Guitar whose keys land so long after one another that a note moves: what its keys are sent as,
/// and when that note moves, in seconds.
fn moved_chord(guitar: &Instrument, apart: f64) -> (Vec<TimelineEvent>, f64) {
    let sent = sent(guitar, &rolled(E_MAJOR, apart));
    let moved = sent.iter().find(is_moved_start).expect("a note moves").seconds;
    (sent, moved)
}

#[test]
fn a_note_moves_to_another_string_with_no_click_and_no_second_pluck() {
    let (largest_step, most_highs, highs) = (1.5, 3.0, (2_000.0, 5_000.0));
    // The keys far enough apart that every note that moves has been plucked, and so near that one still waits for it.
    for apart in [ROLLED, BEFORE_THE_PLUCK] {
        for played_with in [PLECTRUM, TAPPING] {
            let guitar = electric(played_with);
            let (sent, moved) = moved_chord(&guitar, apart);
            let playing = pressed_on(&guitar, &rolled(E_MAJOR, apart), MOVE_HEARD);
            let unmoved = played_unmoved(&guitar, &sent, MOVE_HEARD);
            let half = AROUND / 2.0;
            let step = largest_jump(between(&playing, moved - half, moved + half));
            let own = largest_jump(between(&unmoved, moved - half, moved + half));
            let [heard, beside] = [&playing, &unmoved]
                .map(|heard| power_in(heard, &(highs.0..highs.1), (moved, moved + AROUND)));
            let louder = decibels(heard, beside);
            let what = format!("{played_with}, keys {apart} s apart");
            assert!(step <= largest_step * own, "{what}: a step of {step} against {own}");
            assert!(louder <= most_highs, "{what}: {louder} dB more highs");
        }
    }
}

#[test]
fn a_note_that_has_moved_has_the_pitch_it_has_played_there_from_its_start() {
    let (read_for, most_cents) = (0.1, 5.0);
    for played_with in [PLECTRUM, TAPPING] {
        let guitar = electric(played_with);
        let (sent, moved) = moved_chord(&guitar, ROLLED);
        let playing = pressed_on(&guitar, &rolled(E_MAJOR, ROLLED), MOVE_HEARD);
        let unmoved = played_unmoved(&guitar, &sent, MOVE_HEARD);
        for note in E_MAJOR {
            let hertz = frequency_of(f64::from(note));
            let from = moved + AROUND;
            let [read, own] = [&playing, &unmoved]
                .map(|heard| partial_near(between(heard, from, from + read_for), hertz));
            let apart = cents(read, own);
            assert!(apart.abs() <= most_cents, "note {note}, {played_with}: {apart} cents");
        }
    }
}

#[test]
fn every_note_of_a_chord_whose_notes_moved_ends_with_its_key() {
    let (after, softest, highest_left) = ((1.0, 1.2), (0.1, 0.3), -80.0);
    for played_with in [PLECTRUM, TAPPING] {
        let (_, moves) = last_places(&electric(played_with), &rolled(E_MAJOR, ROLLED));
        assert!(moves > 0, "a note moves");
        let own = [
            (STRINGS_RING, text(WRITTEN)),
            (POSITION, whole(FIFTH_FRET)),
            (PLAYED_WITH, text(played_with)),
        ];
        let ending = preset_with(PICKED, &own);
        let playing = pressed_on(&ending, &rolled(E_MAJOR, ROLLED), UP + after.1);
        let left = energy_of(between(&playing, UP + after.0, UP + after.1));
        let sounding = energy_of(between(&playing, softest.0, softest.1));
        let louder = decibels(left, sounding);
        assert!(louder <= highest_left, "{played_with}: {louder} dB");
    }
}

#[test]
fn a_key_let_go_before_its_chord_is_whole_ends_on_its_own_string() {
    let [first, second, third] = E_MAJOR;
    let (first_up, second_down, third_down) = (0.020, 0.008, 0.030);
    let keys =
        [key(first, 0.0, first_up), key(second, second_down, UP), key(third, third_down, UP)];
    let guitar = electric(PLECTRUM);
    let sent = sent(&guitar, &keys);
    let of_first = sent.iter().filter(|event| event.number == i64::from(first));
    let places: Vec<OnString> = of_first.map(place_of).collect();
    assert_eq!(places, [LOW_C[1]; PAIR], "its start and its end");
    let (places, _) = last_places(&guitar, &keys);
    let [(second_string, second_fret), (third_string, third_fret)] = [places[1], places[PAIR]];
    assert_ne!(second_string, third_string, "{places:?}");
    assert!((second_fret - third_fret).abs() <= REACH, "{places:?}");
}

#[test]
fn a_note_that_still_waits_for_its_pluck_as_it_moves_is_plucked_once_as_the_strum_reaches_it() {
    // The pick takes 7 ms from one string to the next.
    let (second_pluck, least_apart) = (0.007, 0.0002);
    let sent = sent(&electric(PLECTRUM), &rolled(E_MAJOR, BEFORE_THE_PLUCK));
    let first = sent.iter().find(|event| is_start(event)).expect("the first note");
    let [_, second, _] = E_MAJOR.map(i64::from);
    let mut moved = sent.iter().filter(is_moved_start);
    let waiting = moved.find(|event| event.number == second).expect("the second note moves");
    let style = waiting.details.marks.style;
    assert_eq!(style.moved_since, 0, "it is still to be plucked");
    let (string, fret) = E_SHAPE[1];
    assert_eq!(style.place, Some(LanePlace::new(string, fret)));
    let plucked = waiting.seconds + style.strum.seconds() - first.seconds;
    let is_on_time = (plucked - second_pluck).abs() < least_apart;
    assert!(is_on_time, "plucked {plucked} after the first string");
}
