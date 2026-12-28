// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When the notes of a chord's keys start on the Guitar and when their strings are plucked, as a key's press moves notes
//! of its chord to other strings: a note starts once they have left theirs, and is plucked once, when the strum reaches
//! its string.

use llamatron_model::objects::instrument::Instrument;
use llamatron_playback::realtime::timeline::TimelineEvent;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::synth::note_details::CUT_FADE_SECONDS;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::strokes::JoiningKey;

use super::guitar_chord_keys::{is_moved_start, is_start, place_of};
use super::guitar_moved_strums::{
    ending_with_its_keys, pluck_count, StrummedKeys, SEEDS, STRUMMING_HANDS,
};

/// Two chords some of whose notes move as their keys land in this order: four notes and six.
const FOUR_NOTES: [u8; 4] = [62, 69, 74, 78];
const SIX_NOTES: [u8; 6] = [64, 59, 56, 52, 47, 40];
/// Six notes with a string each, the lowest first.
const A_STRING_EACH: [u8; 6] = [40, 47, 52, 56, 59, 64];
/// How far apart their keys land, in seconds.
const APART: [f64; 5] = [0.0, 0.001, 0.002, 0.005, 0.010];
/// The most that a string is plucked after the strum was to reach it, in seconds.
const MOST_LATE: f64 = 0.010;
/// The least difference between two times that counts, in seconds.
const NEAR: f64 = 1e-9;

/// Whether an event is one of the two by which a sounding note moves.
fn is_move(event: &TimelineEvent) -> bool {
    event.details.marks.style.moved
}

/// The starts of keys' notes on a string that a note which leaves it still sounds on, as faults.
fn starts_on_taken_strings(sent: &[TimelineEvent]) -> Vec<String> {
    let mut faults = Vec::new();
    for left in sent.iter().filter(|event| !is_start(event) && is_move(event)) {
        let string = place_of(left).0;
        let came = sent.iter().rfind(|event| {
            let is_its = is_start(event) && event.number == left.number;
            is_its && place_of(event).0 == string && event.seconds <= left.seconds
        });
        let taken = came.expect("it was there").seconds..left.seconds + CUT_FADE_SECONDS - NEAR;
        let is_too_soon = |event: &&TimelineEvent| {
            let is_keys = is_start(event) && !is_move(event) && event.number != left.number;
            is_keys && place_of(event).0 == string && taken.contains(&event.seconds)
        };
        faults.extend(sent.iter().filter(is_too_soon).map(|event| {
            format!(
                "{} starts at {} and {} leaves at {}",
                event.number, event.seconds, left.number, left.seconds
            )
        }));
    }
    faults
}

/// A note of a chord as its key was sent: how long after its press the hand lands on its string, how long after its press
/// the note starts, and how much later than the strum was to reach its string, as the key was pressed, it is plucked, all
/// in seconds.
#[derive(Clone, Copy, Debug)]
struct SentKey {
    hand: f64,
    waits: f64,
    late: f64,
}

/// Each note of a chord as its key was sent.
fn sent_keys<const KEYS: usize>(
    strum: &StrummedKeys<KEYS>,
    sent: &[TimelineEvent],
) -> [SentKey; KEYS] {
    let placer = strum.guitar.note_placer().expect("a Guitar plays in lanes");
    std::array::from_fn(|place| {
        let is_note =
            |event: &TimelineEvent, note: u8| is_start(event) && event.number == i64::from(note);
        let is_own = |event: &TimelineEvent| is_note(event, strum.chord[place]);
        let own = sent.iter().position(is_own).expect("the key starts its note");
        let start = &sent[own];
        // Where the first key's note is once this key's press has moved what it moves, which is sent before its start.
        let is_first = |event: &&TimelineEvent| is_note(event, strum.chord[0]);
        let first = sent[..=own].iter().rfind(is_first).expect("the first key");
        let reached = placer.strum_key(JoiningKey {
            strings_apart: place_of(start).0.abs_diff(place_of(first).0),
            keys_before: place,
            since_first: strum.down[place] - strum.down[0],
        });
        let hand = placer.lands_before(&start.details.marks.style);
        // The start it is plucked from: its last before it has been.
        let is_unplucked = |event: &&TimelineEvent| {
            is_own(event) && event.details.marks.style.plucked_before().is_none()
        };
        let plucked = sent.iter().rfind(is_unplucked).expect("it is plucked");
        let plucked = plucked.seconds + plucked.details.marks.style.strum.seconds();
        let pressed = strum.down[place];
        SentKey {
            hand,
            waits: start.seconds - pressed,
            late: plucked - (pressed + hand + reached.seconds()),
        }
    })
}

/// The strums of a chord whose keys land so far apart on a Guitar, one for each number that its notes' random numbers
/// start from.
fn strums<const KEYS: usize>(
    guitar: &Instrument,
    chord: [u8; KEYS],
    apart: f64,
) -> Vec<StrummedKeys<KEYS>> {
    let down = std::array::from_fn(|place| place as f64 * apart);
    let up = 0.25;
    let strum = |seed| StrummedKeys { guitar: guitar.clone(), chord, down, up, seed };
    (0..SEEDS).map(strum).collect()
}

/// What is wrong with a chord some of whose notes move as its keys land so far apart: a start on a string that is still
/// taken, a string plucked too late, or a note not plucked once.
fn strum_faults<const KEYS: usize>(
    guitar: &Instrument,
    chord: [u8; KEYS],
    apart: f64,
) -> Vec<String> {
    let strums = strums(guitar, chord, apart);
    let sent = strums[0].sent();
    let mut faults = starts_on_taken_strings(&sent);
    let keys = sent_keys(&strums[0], &sent);
    if !sent.iter().any(|event| is_moved_start(&event)) {
        faults.push("no note moves".to_string());
    }
    if keys.iter().any(|key| key.late > MOST_LATE + NEAR) {
        faults.push(format!("plucked {:?} s late", keys.map(|key| key.late)));
    }
    let plucked = map_on_threads(&strums, |strum| {
        let (_, alone) = strum.whole_and_each(&sent);
        let notes = chord.iter().zip(&alone);
        let count = |(note, heard): (&u8, &Vec<f32>)| {
            (*note, pluck_count(heard, frequency_of(f64::from(*note))))
        };
        notes.map(count).filter(|(_, count)| *count != 1).collect::<Vec<(u8, usize)>>()
    });
    let wrong = plucked.iter().enumerate().filter(|(_, notes)| !notes.is_empty());
    faults.extend(wrong.map(|(seed, notes)| format!("seed {seed}: plucked {notes:?}")));
    faults
}

#[test]
fn a_key_that_moves_notes_starts_its_own_once_they_have_left_and_is_plucked_as_the_strum_has_it() {
    let mut faults = Vec::new();
    for hand in STRUMMING_HANDS {
        let guitar = ending_with_its_keys(hand);
        for apart in APART {
            let mut found = strum_faults(&guitar, FOUR_NOTES, apart);
            found.extend(strum_faults(&guitar, SIX_NOTES, apart));
            faults.extend(found.into_iter().map(|what| format!("{hand}, {apart} s apart: {what}")));
        }
    }
    assert!(faults.is_empty(), "{} faults: {faults:#?}", faults.len());
}

#[test]
fn keys_with_a_string_each_wait_only_for_the_hand() {
    for guitar in STRUMMING_HANDS.map(ending_with_its_keys) {
        for apart in APART {
            let strum = &strums(&guitar, A_STRING_EACH, apart)[0];
            let sent = strum.sent();
            assert_eq!(sent.iter().filter(is_moved_start).count(), 0, "{apart} s apart: no move");
            for key in sent_keys(strum, &sent) {
                let longer = key.waits - key.hand;
                assert!(longer.abs() < NEAR, "{apart} s apart: {longer} s longer than the hand");
            }
        }
    }
}
