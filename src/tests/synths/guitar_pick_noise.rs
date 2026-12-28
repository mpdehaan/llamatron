// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The scrape of the Guitar's pick on a string before each note it plays, as loud as Pick noise says.

use std::ops::{Range, RangeInclusive};
use std::time::Duration;

use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::sound::Sound;
use llamatron_model::objects::instrument::Instrument;
use llamatron_playback::realtime::keys::{KeyEngine, SoundingKey};
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_synthesis::constants::spec::{MATRIX, MODE, OSCILLATORS, TYPE, VELOCITY};
use llamatron_synthesis::dsp::testing::loudness::WeightedSound;
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS, BASS_PLAYED_WITH, FINGERS, HARDNESS, NAME, PICK_NOISE, PLECTRUM, POSITION,
};
use llamatron_synthesis::synth::sound::editor;
use llamatron_tests::sounds::{list, sent_spec};

use crate::synths::guitar_lines::{between, decibels, placed_line, sample_at, LineNote, SIXTEENTH};
use crate::synths::guitar_plucks::played;
use crate::synths::held_keys::{guitar_set, lead_synth, playback_on, rendered_keys, CHANNELS};
use crate::synths::testing::{
    energy_of, instrument, rendered, route, sound, struck, text, whole, NoteAtSample, RATE,
};

/// The open low E string, and E3, two frets up the D string.
const LOW_E: f64 = 40.0;
const D_STRING_E: f64 = 52.0;
/// The open strings, the lowest first, how far under its own note a pick scrapes on each, in decibels, three wound and
/// three plain, and how near that it is.
const OPEN_STRINGS: [(f64, f64); 6] =
    [(LOW_E, 19.4), (45.0, 19.3), (50.0, 21.7), (55.0, 37.0), (59.0, 38.0), (64.0, 38.9)];
const SCRAPE_WITHIN: f64 = 0.5;
/// The hand's place at the nut.
const AT_THE_NUT: i128 = 0;
/// How hard a note is played, from 0 to 1.
const TOUCH: f64 = 0.8;
/// How long a pick scrapes before a note, in seconds, and how long a note's start is read.
const SCRAPES: f64 = 0.008;
const START: f64 = 0.015;
/// How many notes a scrape's level is the mean of.
const NOTES_READ: usize = 16;
/// Everything a person hears, and the band over the string's own sound, in hertz.
const HEARD: Range<f64> = 20.0..20_000.0;
const ABOVE_THE_STRING: Range<f64> = 3_200.0..20_000.0;

/// Pick noise, or Hardness, at its most, at half of it and at a quarter, in percent.
const FULL: i128 = 100;
const HALF: i128 = 50;
const QUARTER_NOISE: i128 = 25;

/// The Guitar with its hand at the nut, Pick noise at a percentage, and some of its own settings.
fn guitar(pick_noise: i128, own: &[(&str, Data)]) -> Instrument {
    let mut pairs =
        vec![(TYPE, text(NAME)), (POSITION, whole(AT_THE_NUT)), (PICK_NOISE, whole(pick_noise))];
    pairs.extend(own.iter().cloned());
    instrument(sound(&[(OSCILLATORS, sound(&pairs))]))
}

/// A quarter note, in sixteenths; and when a note that a quarter note's rest precedes starts, in seconds.
const QUARTER: i128 = 4;
const SECOND: f64 = QUARTER as f64 * SIXTEENTH;

/// What a Guitar plays of a quarter note after a quarter note's rest, until it has ended.
fn note_after_rest(guitar: &Instrument, pitch: f64) -> Vec<f32> {
    let note = LineNote { pitch, start: QUARTER, end: 2 * QUARTER, ..LineNote::default() };
    let marks = placed_line(guitar, &[note])[0];
    let [start, end] = [note.start, note.end].map(|time| sample_at(time) as usize);
    played(guitar, &[NoteAtSample { pitch, marks, start, end, velocity: TOUCH }], end)
}

/// The power of a playing in a band between two times, in seconds.
pub(crate) fn power_in(playing: &[f32], band: &Range<f64>, (from, to): (f64, f64)) -> f64 {
    let pairs: Vec<f64> =
        playing.iter().flat_map(|sample| [f64::from(*sample); CHANNELS]).collect();
    WeightedSound::from_flat_band(&pairs, RATE, band.clone()).power(&(from..to))
}

/// What a Guitar plays of one note that starts at SECOND on a string at rest, as the instrument of a number, whose notes
/// draw their own chance.
fn note_of_instrument(guitar: &Instrument, pitch: f64, number: usize) -> Vec<f32> {
    let marks = placed_line(guitar, &[LineNote { pitch, end: QUARTER, ..LineNote::default() }])[0];
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(number, Box::new(Patch::compiled(&sent_spec(guitar), RATE)));
    engine.schedule(EngineEvent {
        sample: sample_at(QUARTER),
        instrument: number,
        details: marks.into(),
        velocity: TOUCH * MAX_VELOCITY,
        ..struck(pitch)
    });
    rendered(&mut engine, sample_at(2 * QUARTER)).0
}

/// A picked note's scrape and the note's own start, played on a string at rest: the mean power of each over several notes,
/// each scrape its own chance.
fn scrape_and_note(guitar: &Instrument, pitch: f64) -> (f64, f64) {
    let playings: Vec<Vec<f32>> =
        (0..NOTES_READ).map(|number| note_of_instrument(guitar, pitch, number)).collect();
    let mean = |from: f64, to: f64| {
        let energy = playings.iter().map(|playing| energy_of(between(playing, from, to)));
        energy.sum::<f64>() / (to - from) / NOTES_READ as f64
    };
    (mean(SECOND - SCRAPES, SECOND), mean(SECOND, SECOND + START))
}

/// How far a pick's scrape on the low E string is under its note, and how much quieter it is at half of Pick noise, in
/// decibels.
const SCRAPE_UNDER: RangeInclusive<f64> = 18.0..=22.0;
const QUIETER_AT_HALF: RangeInclusive<f64> = 5.0..=7.0;

#[test]
fn a_pick_scrapes_before_its_note_as_loud_as_pick_noise_says_and_softer_on_a_plain_string() {
    let scrape = |pick: i128, pitch: f64| scrape_and_note(&guitar(pick, &[]), pitch);
    let (loudest, note) = scrape(FULL, LOW_E);
    let under = decibels(note, loudest);
    assert!(SCRAPE_UNDER.contains(&under), "{under} dB under its note");
    let (half, _) = scrape(HALF, LOW_E);
    let quieter = decibels(loudest, half);
    assert!(QUIETER_AT_HALF.contains(&quieter), "at half {quieter} dB quieter");
    let under = OPEN_STRINGS.map(|(pitch, _)| {
        let (scrape, note) = scrape(FULL, pitch);
        decibels(note, scrape)
    });
    let is_met = |(by, (_, under)): (&f64, &(f64, f64))| (by - under).abs() <= SCRAPE_WITHIN;
    assert!(under.iter().zip(&OPEN_STRINGS).all(is_met), "from the low E string up {under:?} dB");
}

#[test]
fn a_hard_pick_scrapes_brighter_than_a_soft_one() {
    let least_brighter = 6.0;
    let bright_share = |hardness: i128| {
        let guitar = guitar(FULL, &[(HARDNESS, whole(hardness))]);
        let playing = note_after_rest(&guitar, LOW_E);
        let scrape = (SECOND - SCRAPES, SECOND);
        power_in(&playing, &ABOVE_THE_STRING, scrape) / power_in(&playing, &HEARD, scrape)
    };
    let brighter = decibels(bright_share(FULL), bright_share(0));
    assert!(brighter >= least_brighter, "{brighter} dB");
}

/// A bass's settings, played a way.
fn bass_played_with(way: &str) -> [(&'static str, Data); PAIR] {
    [(MODE, text(BASS)), (BASS_PLAYED_WITH, text(way))]
}

/// Whether a bass's page shows Pick noise where it is played a way.
fn shows_pick_noise(way: &str) -> bool {
    let pairs = [vec![(TYPE, text(NAME))], bass_played_with(way).to_vec()].concat();
    let editor = editor(OSCILLATORS, NAME).expect("the Guitar's tab");
    let columns = (editor.columns)(&sound(&pairs), &Data::Null);
    columns.iter().flat_map(|column| &column.rows).any(|row| row.id.name() == PICK_NOISE)
}

#[test]
fn fingers_have_no_pick_noise_on_the_page_or_before_a_note() {
    assert!(shows_pick_noise(PLECTRUM));
    assert!(!shows_pick_noise(FINGERS));
    let before_a_note = |way: &str| {
        let bass = guitar(FULL, &bass_played_with(way));
        scrape_and_note(&bass, LOW_E).0
    };
    assert!(before_a_note(PLECTRUM) > 0.0);
    assert!(before_a_note(FINGERS) == 0.0);
}

#[test]
fn a_route_to_pick_noise_makes_the_scrape_louder() {
    let least_louder = 6.0;
    let scrape_at = |amount: i128| {
        let mut routed = Sound::of(&guitar(QUARTER_NOISE, &[])).synth().to_data();
        routed.set(MATRIX, list(vec![route(VELOCITY, PICK_NOISE, amount)]));
        let playing = note_after_rest(&instrument(routed), D_STRING_E);
        energy_of(between(&playing, SECOND - SCRAPES, SECOND))
    };
    let louder = decibels(scrape_at(HALF), scrape_at(0));
    assert!(louder >= least_louder, "{louder} dB louder");
}

/// What the key E1 plays on the low E string at a Pick noise.
fn key_at(pick_noise: i128) -> Vec<f32> {
    let velocity = 100;
    let document = guitar_set(guitar(pick_noise, &[]));
    let clock = TestClock::default();
    let mut playback = playback_on(&clock);
    let struck = SoundingKey { note: LOW_E as u8, velocity };
    playback.press_key(&document, &lead_synth(&document), struck).expect("it sounds");
    clock.advance(Duration::from_secs_f64(SECOND));
    playback.release_key(LOW_E as u8);
    let samples = rendered_keys(playback.key_transport(KeyEngine::Song), SECOND);
    samples.iter().step_by(CHANNELS).copied().collect()
}

#[test]
fn a_key_has_its_picks_scrape_before_its_note() {
    let before_the_note = 0.007;
    let before = |pick_noise: i128| energy_of(between(&key_at(pick_noise), 0.0, before_the_note));
    assert!(before(FULL) > 0.0, "the scrape follows the key");
    assert!(before(0) == 0.0, "nothing sounds before the note without it");
}
