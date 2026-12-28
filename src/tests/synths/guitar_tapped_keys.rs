// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Keys of a MIDI keyboard tapped one after another on the Guitar: the string and the fret that each goes to, and when
//! its string is stopped.

use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::synth::oscillators::guitar::constants::{PLAYED_AGAIN, STRINGS_RING};

use super::guitar_chord_keys::{
    last_places, OnString, Triad, TriadShape, B_STRING, C_MAJOR, D_MINOR, D_SHAPE, E_MAJOR,
    E_SHAPE, HIGH_E, LOW_C,
};
use super::guitar_ringing::{key, OneString, TimedKey};
use super::guitar_tapping::{electric, tapped};
use super::testing::text;

/// How long after another each of some keys goes down, and how long each is down, in seconds.
#[derive(Clone, Copy)]
struct KeyTimes {
    apart: f64,
    down: f64,
}

/// Fourteen keys a second, each up before the next or down past it; and eight keys a second.
const FAST: KeyTimes = KeyTimes { apart: 0.070, down: 0.060 };
const FAST_OVERLAPPING: KeyTimes = KeyTimes { apart: 0.070, down: 0.090 };
const EVEN: KeyTimes = KeyTimes { apart: 0.125, down: 0.100 };
const EVEN_OVERLAPPING: KeyTimes = KeyTimes { apart: 0.125, down: 0.145 };

/// Keys pressed one after another.
fn keys(notes: &[u8], times: KeyTimes) -> Vec<TimedKey> {
    let one = |(place, note): (usize, &u8)| {
        let at = place as f64 * times.apart;
        key(*note, at, at + times.down)
    };
    notes.iter().enumerate().map(one).collect()
}

/// The strings and frets that some keys on the tapped sound go to in the end.
fn places_of(keys: &[TimedKey]) -> Vec<OnString> {
    last_places(&tapped(&[]), keys).0
}

/// A figure of six keys, the same key four times and four keys that fall, and the string and the fret of each, tapped so
/// that each is up before the next.
const FIGURE: [u8; 6] = [76, 69, 72, 76, 69, 72];
const ALONG_ONE_STRING: [OnString; 6] =
    [(HIGH_E, 12), (HIGH_E, 5), (HIGH_E, 8), (HIGH_E, 12), (HIGH_E, 5), (HIGH_E, 8)];
const ONE_KEY: [u8; 4] = [81; 4];
const ONE_FRET: [OnString; 4] = [(HIGH_E, 17); 4];
const FALLING: [u8; 4] = [76, 71, 67, 64];
const DOWN_THE_NECK: [OnString; 4] = [(HIGH_E, 12), (HIGH_E, 7), (HIGH_E, 3), (B_STRING, 5)];

#[test]
fn a_fast_figure_of_keys_is_tapped_along_one_string() {
    assert_eq!(places_of(&keys(&FIGURE, FAST)), ALONG_ONE_STRING);
    assert_eq!(places_of(&keys(&ONE_KEY, EVEN)), ONE_FRET);
    assert_eq!(places_of(&keys(&FALLING, EVEN)), DOWN_THE_NECK);
}

#[test]
fn tapped_keys_that_overlap_get_a_string_each() {
    let [first, second, third, ..] = FIGURE;
    let places = places_of(&keys(&[first, second, third], FAST_OVERLAPPING));
    for pair in places.windows(PAIR) {
        assert_ne!(pair[0].0, pair[1].0, "{places:?}");
    }
}

/// Chords pressed one after another, and the places of each one's notes.
const CHORDS_AFTER_CHORDS: [(Triad, TriadShape); 5] =
    [(C_MAJOR, LOW_C), (D_MINOR, D_SHAPE), (C_MAJOR, LOW_C), (E_MAJOR, E_SHAPE), (C_MAJOR, LOW_C)];

#[test]
fn a_tapped_chord_of_keys_has_the_same_places_whatever_chord_came_before() {
    let (apart, rolled, down) = (0.25, 0.005, 0.2);
    let pressed: Vec<TimedKey> = (0..)
        .zip(CHORDS_AFTER_CHORDS)
        .flat_map(|(place, (chord, _))| {
            let start = f64::from(place) * apart;
            (0..).zip(chord).map(move |(finger, note)| {
                key(note, start + f64::from(finger) * rolled, start + down)
            })
        })
        .collect();
    let expected = CHORDS_AFTER_CHORDS.map(|(_, shape)| shape).concat();
    assert_eq!(places_of(&pressed), expected);
}

/// A broken chord that climbs, and the string and the fret of each key.
const CLIMBING: [u8; 5] = [69, 72, 76, 81, 84];
const CLIMBS: [OnString; 5] =
    [(HIGH_E, 5), (B_STRING, 13), (HIGH_E, 12), (HIGH_E, 17), (HIGH_E, 20)];

#[test]
fn a_tapped_key_takes_a_sounding_string_before_it_goes_far_up_a_free_one() {
    assert_eq!(places_of(&keys(&CLIMBING, EVEN_OVERLAPPING)), CLIMBS);
}

/// How far under its own fall a stopped string is at the least, and one that rings on at the most, in decibels.
const STOPPED: f64 = 20.0;
const RINGS: f64 = 2.0;

/// A Guitar as its settings make it, and the same one whose strings ring until they are played again.
fn with_ringing(guitar: impl Fn(&[(&str, Data)]) -> Instrument) -> [Instrument; PAIR] {
    [guitar(&[]), guitar(&[(STRINGS_RING, text(PLAYED_AGAIN))])]
}

#[test]
fn an_overlapping_tapped_key_is_stopped_as_it_comes_up() {
    let (place, heard, after_up) = (1, 0.5, 0.060);
    let [first, second, third, fourth, ..] = FIGURE;
    let line = keys(&[first, second, third, fourth], FAST_OVERLAPPING);
    let guitars = with_ringing(tapped);
    let string = OneString::from_guitars(guitars.each_ref(), &line, place, heard);
    let KeyTimes { apart, down } = FAST_OVERLAPPING;
    let under = string.under_its_fall(place as f64 * apart + down + after_up);
    assert!(under >= STOPPED, "{under} dB under its fall");
}

/// A low key, and a high one after it is up.
const LOW_THEN_HIGH: [TimedKey; PAIR] = [key(57, 0.0, 0.3), key(64, 0.4, 0.8)];

#[test]
fn a_later_tapped_note_stops_every_string_whose_key_is_up_and_a_picked_one_only_what_it_clashes_with(
) {
    let (heard, read_at) = (0.8, 0.55);
    let under = |guitars: [Instrument; PAIR]| {
        let string = OneString::from_guitars(guitars.each_ref(), &LOW_THEN_HIGH, 0, heard);
        string.under_its_fall(read_at)
    };
    assert!(under(with_ringing(tapped)) >= STOPPED, "tapped");
    assert!(under(with_ringing(electric)) <= RINGS, "picked");
}
