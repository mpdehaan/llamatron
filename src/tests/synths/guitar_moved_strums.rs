// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Strums of a MIDI keyboard's keys on the Guitar in which a note moves to another string while the strum goes on: every
//! note is plucked once, on the string it is on as the strum reaches it, and ends with its key.

use llamatron_backend::constants::wire::event;
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::Instrument;
use llamatron_playback::realtime::timeline::TimelineEvent;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::dsp::{Biquad, MILLISECONDS_A_SECOND};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    FINGERS, FINGER_NOISE, PICK_NOISE, PLAYED_WITH, PLECTRUM, POSITION, STRINGS_RING, WRITTEN,
};
use llamatron_tests::sounds::sent_spec;

use super::guitar_chord_keys::{is_moved_start, is_start, last_places, place_of, sent, FIFTH_FRET};
use super::guitar_lines::{between, decibels};
use super::guitar_plucks::{preset_with, PICKED};
use super::guitar_ringing::{key, TimedKey};
use super::testing::{energy_of, power_at, rendered, struck, text, whole, RATE};

/// What strums a chord one string after another.
pub(crate) const STRUMMING_HANDS: [&str; PAIR] = [PLECTRUM, FINGERS];
/// How many random numbers a Guitar whose notes move is played from.
pub(crate) const SEEDS: usize = 16;

/// The first Electric sound played with a word of Played with, its hands without noise and its strings ringing as long as
/// written.
pub(crate) fn ending_with_its_keys(hand: &str) -> Instrument {
    let own = [
        (PICK_NOISE, whole(0)),
        (FINGER_NOISE, whole(0)),
        (POSITION, whole(FIFTH_FRET)),
        (STRINGS_RING, text(WRITTEN)),
        (PLAYED_WITH, text(hand)),
    ];
    preset_with(PICKED, &own)
}

/// How hard a note is struck where it is too soft to hear, as a share of its own touch.
const UNHEARD: f64 = 1e-9;

/// How hard an event strikes its note where one note, if any, is too soft to hear.
fn touch_with_silent(event: &TimelineEvent, silent: Option<u8>) -> f64 {
    let is_silent = silent.is_some_and(|note| event.number == i64::from(note));
    event.value as f64 * if is_silent { UNHEARD } else { 1.0 }
}

/// The keys of a strummed chord, when each lands and when all come up, in seconds, on a Guitar whose number is the seed
/// that its notes' random numbers start from.
pub(crate) struct StrummedKeys<const KEYS: usize> {
    pub(crate) guitar: Instrument,
    pub(crate) chord: [u8; KEYS],
    pub(crate) down: [f64; KEYS],
    pub(crate) up: f64,
    pub(crate) seed: usize,
}

impl<const KEYS: usize> StrummedKeys<KEYS> {
    /// Its keys.
    fn keys(&self) -> Vec<TimedKey> {
        let keys = self.chord.into_iter().zip(self.down);
        keys.map(|(note, down)| key(note, down, self.up)).collect()
    }

    /// The notes that its keys are sent as.
    pub(crate) fn sent(&self) -> Vec<TimelineEvent> {
        sent(&self.guitar, &self.keys())
    }

    /// From when until when the strings are heard after the keys come up, in seconds.
    fn after(&self) -> (f64, f64) {
        let (from, to) = (1.0, 1.2);
        (self.up + from, self.up + to)
    }

    /// What some events play, each struck as hard as it is to be, from 0 to 127.
    fn playing<'a>(&self, events: impl Iterator<Item = (&'a TimelineEvent, f64)>) -> Vec<f32> {
        let mut engine = AudioEngine::new(RATE, None);
        let patch = Patch::compiled(&sent_spec(&self.guitar), RATE);
        engine.set_instrument(self.seed, Box::new(patch));
        for (event, velocity) in events {
            engine.schedule(EngineEvent {
                sample: (event.seconds * RATE).round() as i64,
                kind: if is_start(event) { event::NOTE_ON } else { event::NOTE_OFF },
                instrument: self.seed,
                velocity,
                details: event.details,
                ..struck(event.number as f64)
            });
        }
        let (_, to) = self.after();
        rendered(&mut engine, (to * RATE) as i64).0
    }

    /// What a string plays of one note of those sent.
    fn string_of(&self, sent: &[TimelineEvent], note: i64, string: usize) -> Vec<f32> {
        let is_its = |event: &&TimelineEvent| event.number == note && place_of(event).0 == string;
        self.playing(sent.iter().filter(is_its).map(|event| (event, event.value as f64)))
    }

    /// What the notes sent play, and each note of the chord alone: what they all play less what they play with that note
    /// too soft to hear, so that every note has the random number it has in the chord.
    pub(crate) fn whole_and_each(&self, sent: &[TimelineEvent]) -> (Vec<f32>, [Vec<f32>; KEYS]) {
        let with_silent = |silent: Option<u8>| {
            self.playing(sent.iter().map(|event| (event, touch_with_silent(event, silent))))
        };
        let whole = with_silent(None);
        let alone = self.chord.map(|note| {
            whole.iter().zip(&with_silent(Some(note))).map(|(all, others)| all - others).collect()
        });
        (whole, alone)
    }

    /// What is wrong with how a note that moves is plucked: on the string it leaves where it is still to be, or not
    /// there where it has been; on either string twice; not at all where it goes; or sounding with the keys up.
    fn faults(&self, sent: &[TimelineEvent], moved: &TimelineEvent) -> Vec<String> {
        let is_first = |event: &&TimelineEvent| is_start(event) && event.number == moved.number;
        let first = sent.iter().find(is_first).expect("it starts before it moves");
        let was_plucked = moved.details.marks.style.moved_since > 0;
        let hertz = frequency_of(moved.number as f64);
        let [left, reached] =
            [first, moved].map(|event| self.string_of(sent, moved.number, place_of(event).0));
        let has_sounded = energy_of(between(&left, 0.0, moved.seconds)) > 0.0;
        let (from, to) = self.after();
        let after = between(&reached, from, to);
        let faults = [
            (was_plucked && !has_sounded, "it moves as plucked and is not yet"),
            (
                !was_plucked && energy_of(&left) > 0.0,
                "it moves as not plucked and is plucked there",
            ),
            (pluck_count(&left, hertz) > 1, "it is plucked twice where it was"),
            (pluck_count(&reached, hertz) != 1, "it does not sound once where it goes"),
            (energy_of(after) > 0.0, "it sounds with the keys up"),
        ];
        let StrummedKeys { down, seed, .. } = self;
        let named = |what| format!("keys at {down:?}, seed {seed}, {}: {what}", moved.number);
        faults.into_iter().filter(|(is_wrong, _)| *is_wrong).map(|(_, what)| named(what)).collect()
    }
}

/// How often a string is plucked: how often its level at a pitch, in windows of a few cycles, rises past half its
/// highest.
pub(crate) fn pluck_count(playing: &[f32], hertz: f64) -> usize {
    let (quality, window) = (8.0, 240);
    let mut stages = [Biquad::band_pass(hertz, quality, RATE); PAIR];
    let mut at_pitch = |sample: &f32| {
        stages.iter_mut().fold(f64::from(*sample), |value, stage| stage.process(value)).abs()
    };
    let filtered: Vec<f64> = playing.iter().map(&mut at_pitch).collect();
    let largest = |samples: &[f64]| samples.iter().copied().fold(0.0, f64::max);
    let half = largest(&filtered) / 2.0;
    let over: Vec<bool> = filtered.chunks(window).map(|window| largest(window) > half).collect();
    let rises = over.windows(PAIR).filter(|pair| !pair[0] && pair[1]).count();
    rises + usize::from(over[0])
}

/// How many keys each of these strums has.
const FOUR_KEYS: usize = 4;
/// An E major chord whose third note, the last plucked of the first three, moves for the fourth: its notes, when the
/// first three land, in seconds, and each millisecond that the fourth lands at, until after the third string is plucked
/// by the slower of the two hands, the pick, at the latest.
const MOVED_FOR_FOURTH: [u8; FOUR_KEYS] = [52, 59, 64, 68];
const FIRST_THREE: [f64; 3] = [0.0, 0.0005, 0.001];
const FOURTH_LANDS: std::ops::RangeInclusive<u32> = 2..=34;

#[test]
fn a_note_that_moves_at_any_moment_of_a_strum_is_plucked_once() {
    let up = 0.2;
    let hands = STRUMMING_HANDS.map(ending_with_its_keys);
    let moments = |guitar| FOURTH_LANDS.map(move |last| (guitar, last));
    let strums: Vec<StrummedKeys<FOUR_KEYS>> = hands
        .iter()
        .flat_map(moments)
        .flat_map(|strum| (0..SEEDS).map(move |seed| (strum, seed)))
        .map(|((guitar, last), seed)| {
            let [first, second, third] = FIRST_THREE;
            let down = [first, second, third, f64::from(last) / MILLISECONDS_A_SECOND];
            StrummedKeys { guitar: guitar.clone(), chord: MOVED_FOR_FOURTH, down, up, seed }
        })
        .collect();
    let read = map_on_threads(&strums, |strum| {
        let sent = strum.sent();
        let moved: Vec<&TimelineEvent> = sent.iter().filter(is_moved_start).collect();
        let faults = moved.iter().flat_map(|note| strum.faults(&sent, note)).collect();
        (moved.len(), faults)
    });
    let (moved, faults): (Vec<usize>, Vec<Vec<String>>) = read.into_iter().unzip();
    let faults = faults.concat();
    assert!(moved.iter().all(|count| *count > 0), "a note moves in every strum: {moved:?}");
    assert!(faults.is_empty(), "{} faults: {faults:#?}", faults.len());
}

/// A chord a note of which moves twice, and when its keys land, in seconds.
const MOVED_TWICE: [u8; FOUR_KEYS] = [62, 69, 74, 78];
const TWICE_LANDS: [f64; FOUR_KEYS] = [0.0, 0.005, 0.010, 0.015];
/// From when until when after the last key a note's level is read, in seconds, and the most by which a note that moved is
/// louder or softer than one that did not, in decibels.
const LEVEL_READ: (f64, f64) = (0.1, 0.5);
const MOST_LOUDER: f64 = 1.0;

/// How often each note of those sent moves, in the order of a chord.
fn moves_of(sent: &[TimelineEvent], chord: [u8; FOUR_KEYS]) -> [usize; FOUR_KEYS] {
    chord.map(|note| {
        sent.iter().filter(|event| is_moved_start(event) && event.number == i64::from(note)).count()
    })
}

/// What is wrong with a chord a note of which moves twice, against the same chord whose keys land on one sample: a note
/// that is not plucked once, or is louder or softer by its first partial; or a string that sounds with the keys up.
fn twice_moved_faults(strum: &StrummedKeys<FOUR_KEYS>) -> Vec<String> {
    let last = strum.down[FOUR_KEYS - 1];
    let (whole, alone) = strum.whole_and_each(&strum.sent());
    let down = [0.0; FOUR_KEYS];
    let together = StrummedKeys { guitar: strum.guitar.clone(), down, ..*strum };
    let (_, unmoved) = together.whole_and_each(&together.sent());
    let mut faults = Vec::new();
    for (note, (heard, unmoved)) in strum.chord.iter().zip(alone.iter().zip(&unmoved)) {
        let hertz = frequency_of(f64::from(*note));
        let plucked = pluck_count(heard, hertz);
        if plucked != 1 {
            faults.push(format!("{note} is plucked {plucked} times"));
        }
        let (from, to) = LEVEL_READ;
        let level = |playing: &[f32]| power_at(between(playing, last + from, last + to), hertz);
        let louder = decibels(level(heard), level(unmoved));
        if louder.abs() > MOST_LOUDER {
            faults.push(format!("{note} is {louder} dB louder than where nothing moves"));
        }
    }
    let (from, to) = strum.after();
    if energy_of(between(&whole, from, to)) > 0.0 {
        faults.push("it sounds with the keys up".to_string());
    }
    faults.into_iter().map(|what| format!("seed {}: {what}", strum.seed)).collect()
}

#[test]
fn a_note_that_moves_twice_in_a_strum_is_plucked_once_and_sounds_as_loud_as_one_that_does_not() {
    let (chord, down, up) = (MOVED_TWICE, TWICE_LANDS, 0.6);
    let mut faults = Vec::new();
    for hand in STRUMMING_HANDS {
        let guitar = ending_with_its_keys(hand);
        let strum = |seed| StrummedKeys { guitar: guitar.clone(), chord, down, up, seed };
        let strums: Vec<StrummedKeys<FOUR_KEYS>> = (0..SEEDS).map(strum).collect();
        let moves = moves_of(&strums[0].sent(), chord);
        assert!(moves.iter().any(|count| *count > 1), "{hand}: a note moves twice: {moves:?}");
        let (places, _) = last_places(&guitar, &strums[0].keys());
        let mut strings: Vec<usize> = places.iter().map(|(string, _)| *string).collect();
        strings.sort_unstable();
        strings.dedup();
        assert_eq!(strings.len(), chord.len(), "{hand}: each on a string of its own: {places:?}");
        let found = map_on_threads(&strums, twice_moved_faults).concat();
        faults.extend(found.into_iter().map(|what| format!("{hand}, {what}")));
    }
    assert!(faults.is_empty(), "{} faults: {faults:#?}", faults.len());
}
