// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The noises of the hands on the Guitar's strings, as loud as Pick noise and Finger noise say: the pick's scrape before
//! each note it plays, the squeak of a finger that moves along a wound string, and the knock of a finger on a fret.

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
use llamatron_synthesis::dsp::testing::note_readings::NoteSpectrum;
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::note_details::Techniques;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS, BASS_PLAYED_WITH, FINGERS, FINGER_NOISE, HARDNESS, NAME, PICK_NOISE, PLECTRUM, POSITION,
};
use llamatron_synthesis::synth::sound::editor;
use llamatron_tests::sounds::{list, sent_spec};

use crate::synths::guitar_lines::{between, decibels, placed_line, sample_at, LineNote, SIXTEENTH};
use crate::synths::guitar_plucks::played;
use crate::synths::held_keys::{guitar_set, lead_synth, playback_on, rendered_keys, CHANNELS};
use crate::synths::testing::{
    energy_of, instrument, rendered, route, slot_named, sound, struck, text, whole, NoteAtSample,
    RATE,
};

/// The open low E string; and G2, A2 and C3 on it, two and five frets from the first.
const LOW_E: f64 = 40.0;
const LOW_G: f64 = 43.0;
const LOW_A: f64 = 45.0;
const LOW_C: f64 = 48.0;
/// The open strings, the lowest first, how far under its own note a pick scrapes on each, in decibels, three wound and
/// three plain, and how near that it is.
const OPEN_STRINGS: [(f64, f64); 6] =
    [(LOW_E, 19.4), (45.0, 19.3), (50.0, 21.7), (55.0, 37.0), (59.0, 38.0), (64.0, 38.9)];
const SCRAPE_WITHIN: f64 = 0.5;
/// E3 and A3 on the D string, five frets apart; E4 and A4 on the B string, a plain one, five frets apart; and A4 and D5 on
/// the high E string, another.
const D_STRING_E: f64 = 52.0;
const D_STRING_A: f64 = 57.0;
const B_STRING_E: f64 = 64.0;
const HIGH_A: f64 = 69.0;
const HIGH_D: f64 = 74.0;
/// The hand's place at which both notes of each pair are on one string, and at the nut.
const UP_THE_NECK: i128 = 5;
const HIGHER: i128 = 8;
const AT_THE_NUT: i128 = 0;
const TWELFTH_FRET: i128 = 12;
/// How hard a note is played, at velocity 100, and too softly to hear, from 0 to 1.
const TOUCH: f64 = 0.8;
const VELOCITY_100: f64 = 100.0 / 127.0;
const UNHEARD: f64 = 1e-9;
/// How long a pick scrapes and a hand moves before a note, in seconds, and how long a note's start is read.
const SCRAPES: f64 = 0.008;
const MOVES: f64 = 0.060;
const START: f64 = 0.015;
const SQUEAKED_NOTE: f64 = 0.100;
/// How many notes a scrape's level is the mean of.
const NOTES_READ: usize = 16;
/// How finely a slide is read, how long one lasts, a sixteenth at the starting tempo, and when one of five frets passes
/// the first of them: half a fret along a raised cosine, all in seconds.
const RUB_STEP: f64 = 0.005;
const SLIDES: f64 = 0.125;
/// How long the rubbing of a slide takes to grow from nothing, as the hand starts to move, in seconds.
const RUB_GROWS: f64 = 0.030;
const FIRST_FRET_PASSED: f64 = 0.0256;
/// Everything a person hears, and the bands the noises are read in, in hertz.
const HEARD: Range<f64> = 20.0..20_000.0;
const ABOVE_THE_STRING: Range<f64> = 3_200.0..20_000.0;
const SQUEAKING: Range<f64> = 2_000.0..8_000.0;
const KNOCKING: Range<f64> = 3_200.0..6_400.0;
/// From when until when a knock is read, in seconds.
const KNOCK_READ: (f64, f64) = (0.0, 0.010);

/// Pick noise and Finger noise, or Hardness, at its most and at half of it, in percent.
const FULL: i128 = 100;
const HALF: i128 = 50;

/// The Guitar with its hand at a fret, Pick noise and Finger noise at percentages, and some of its own settings.
fn guitar(position: i128, (pick, finger): (i128, i128), own: &[(&str, Data)]) -> Instrument {
    let mut pairs = vec![
        (TYPE, text(NAME)),
        (POSITION, whole(position)),
        (PICK_NOISE, whole(pick)),
        (FINGER_NOISE, whole(finger)),
    ];
    pairs.extend(own.iter().cloned());
    instrument(sound(&[(OSCILLATORS, sound(&pairs))]))
}

/// A quarter note, in sixteenths; and when the second of two quarter notes starts, in seconds.
const QUARTER: i128 = 4;
const SECOND: f64 = QUARTER as f64 * SIXTEENTH;

/// Two quarter notes, one after the other.
fn two_notes(first: f64, second: f64) -> [LineNote; PAIR] {
    let plain = LineNote { pitch: first, start: 0, end: QUARTER, ..LineNote::default() };
    [plain, LineNote { pitch: second, start: QUARTER, end: 2 * QUARTER, ..plain }]
}

/// What a Guitar plays of a line, each note at a touch, until the last has ended.
fn line_of(guitar: &Instrument, line: &[LineNote], touches: &[f64]) -> Vec<f32> {
    let notes: Vec<NoteAtSample> = line
        .iter()
        .zip(placed_line(guitar, line))
        .zip(touches)
        .map(|((note, marks), touch)| NoteAtSample {
            pitch: note.pitch,
            marks,
            start: sample_at(note.start) as usize,
            end: sample_at(note.end) as usize,
            velocity: *touch,
        })
        .collect();
    let end = notes.iter().map(|note| note.end).max().unwrap_or(0);
    played(guitar, &notes, end)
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

/// How far a pick's scrape on the low E string is under its note, how much quieter it is at half of Pick noise, how far a
/// squeak and a rub are under the notes after them, and how far over a tap its knock is, on a soft fingertip and a plain
/// one, in decibels.
const SCRAPE_UNDER: RangeInclusive<f64> = 18.0..=22.0;
const QUIETER_AT_HALF: RangeInclusive<f64> = 5.0..=7.0;
const SQUEAK_UNDER: RangeInclusive<f64> = 26.0..=34.0;
const RUB_UNDER: RangeInclusive<f64> = 13.0..=21.0;
const SOFT_KNOCK_OVER: RangeInclusive<f64> = -4.0..=7.0;
const PLAIN_KNOCK_OVER: RangeInclusive<f64> = -16.0..=-8.0;

#[test]
fn a_pick_scrapes_before_its_note_as_loud_as_pick_noise_says_and_softer_on_a_plain_string() {
    let scrape = |pick: i128, pitch: f64| {
        let guitar = guitar(AT_THE_NUT, (pick, 0), &[]);
        scrape_and_note(&guitar, pitch)
    };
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
        let guitar = guitar(AT_THE_NUT, (FULL, 0), &[(HARDNESS, whole(hardness))]);
        let [_, second] = two_notes(LOW_E, LOW_E);
        let line = [second];
        let playing = line_of(&guitar, &line, &[TOUCH]);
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
        let bass = guitar(AT_THE_NUT, (FULL, 0), &bass_played_with(way));
        scrape_and_note(&bass, LOW_E).0
    };
    assert!(before_a_note(PLECTRUM) > 0.0);
    assert!(before_a_note(FINGERS) == 0.0);
}

/// The squeak and the note after it, of two notes on one string of which only the second is heard.
fn squeaked(position: i128, [first, second]: [f64; PAIR]) -> Vec<f32> {
    let guitar = guitar(position, (0, FULL), &[]);
    line_of(&guitar, &two_notes(first, second), &[UNHEARD, TOUCH])
}

#[test]
fn a_finger_squeaks_along_a_wound_string_and_not_along_a_plain_one() {
    let playing = squeaked(UP_THE_NECK, [LOW_G, LOW_C]);
    let mean = |from: f64, to: f64| energy_of(between(&playing, from, to)) / (to - from);
    let start = SECOND - MOVES;
    let under = decibels(mean(SECOND, SECOND + SQUEAKED_NOTE), mean(start, SECOND));
    assert!(SQUEAK_UNDER.contains(&under), "{under} dB under its note");
    let whole = power_in(&playing, &HEARD, (start, SECOND));
    let strongest = power_in(&playing, &SQUEAKING, (start, SECOND));
    assert!(strongest > whole / 2.0, "{strongest} of {whole} from 2 to 8 kHz");
    let plain = squeaked(UP_THE_NECK, [HIGH_A, HIGH_D]);
    let [on_wound, on_plain] =
        [&playing, &plain].map(|playing| energy_of(between(playing, start, SECOND)));
    let unheard_share = 1e-6;
    assert!(on_plain < on_wound * unheard_share, "{on_plain} on plain");
}

/// What Finger noise alone gives a line on the Guitar with its hand at a fret: the line at full noise less the same line at
/// none, sample by sample.
fn finger_noise_of(position: i128, line: &[LineNote], touches: &[f64]) -> Vec<f32> {
    let playing = |finger: i128| line_of(&guitar(position, (0, finger), &[]), line, touches);
    playing(FULL).iter().zip(playing(0)).map(|(noisy, clean)| noisy - clean).collect()
}

/// The first, the middle and the last of a squeak, from when until when, in seconds, and how many times higher the middle
/// is than the others.
const PARTS_OF_SQUEAK: [(f64, f64); 3] = [(0.0, 0.015), (0.02, 0.04), (0.045, 0.06)];
const TIMES_HIGHER: f64 = 1.5;

#[test]
fn a_squeaks_pitch_rises_and_falls_with_the_hands_speed() {
    let line = two_notes(LOW_G, LOW_A);
    let squeak = finger_noise_of(UP_THE_NECK, &line, &[UNHEARD, UNHEARD]);
    let start = SECOND - MOVES;
    let [first, middle, last] = PARTS_OF_SQUEAK.map(|(from, to)| {
        NoteSpectrum::new(between(&squeak, start + from, start + to), RATE).strongest_hertz()
    });
    let is_highest = middle >= first.max(last) * TIMES_HIGHER;
    assert!(is_highest, "{first}, {middle}, {last} hertz");
}

#[test]
fn a_finger_that_moves_a_fret_or_to_another_string_does_not_squeak() {
    let (low_g_sharp, next_string) = (44.0, 50.0);
    for second in [low_g_sharp, next_string] {
        let playing = |finger: i128| {
            let guitar = guitar(UP_THE_NECK, (0, finger), &[]);
            line_of(&guitar, &two_notes(LOW_G, second), &[TOUCH, TOUCH])
        };
        let before = |playing: &[f32]| between(playing, 0.0, SECOND).to_vec();
        assert_eq!(before(&playing(FULL)), before(&playing(0)), "{second}");
    }
}

#[test]
fn a_tapping_finger_knocks_on_its_fret_heard_most_under_a_soft_fingertip() {
    let (pitch, plain_hardness) = (76.0, 70);
    // The level of the knock alone over the tap's, at a Hardness.
    let louder = |hardness: i128| {
        let tapped = |finger: i128| {
            let guitar = guitar(TWELFTH_FRET, (0, finger), &[(HARDNESS, whole(hardness))]);
            let techniques = Techniques::default().with(slot_named(&guitar, "Tap"));
            let note = LineNote { pitch, end: QUARTER, techniques, ..LineNote::default() };
            line_of(&guitar, &[note], &[VELOCITY_100])
        };
        let (knocked, silent) = (tapped(FULL), tapped(0));
        let knock: Vec<f32> = knocked.iter().zip(&silent).map(|(all, tap)| all - tap).collect();
        let level = |playing: &[f32]| power_in(playing, &KNOCKING, KNOCK_READ);
        decibels(level(&knock), level(&silent))
    };
    let (soft, plain) = (louder(0), louder(plain_hardness));
    let is_heard = SOFT_KNOCK_OVER.contains(&soft) && PLAIN_KNOCK_OVER.contains(&plain);
    assert!(is_heard, "over the tap by {soft} dB at Hardness 0%, {plain} dB at 70%");
}

/// Two quarter notes, the first gliding into the second.
fn slide_between(first: f64, second: f64) -> [LineNote; PAIR] {
    let [first, second] = two_notes(first, second);
    [LineNote { glide: true, ..first }, second]
}

#[test]
fn a_finger_that_slides_along_a_wound_string_rubs_it_all_the_way() {
    let line = slide_between(D_STRING_E, D_STRING_A);
    let rub = finger_noise_of(AT_THE_NUT, &line, &[TOUCH, TOUCH]);
    let note = line_of(&guitar(AT_THE_NUT, (0, 0), &[]), &line, &[TOUCH, TOUCH]);
    let mean =
        |playing: &[f32], from: f64, to: f64| energy_of(between(playing, from, to)) / (to - from);
    let note = mean(&note, SECOND, SECOND + SQUEAKED_NOTE);
    let under = decibels(note, mean(&rub, SECOND, SECOND + SLIDES));
    assert!(RUB_UNDER.contains(&under), "{under} dB under its note");
    let grown = SECOND + RUB_GROWS;
    let steps = ((SLIDES - RUB_GROWS) / RUB_STEP) as usize;
    let step_starts = (0..steps).map(|step| grown + step as f64 * RUB_STEP);
    let quietest = step_starts.map(|from| mean(&rub, from, from + RUB_STEP)).fold(note, f64::min);
    let under = decibels(mean(&rub, grown, SECOND + SLIDES), quietest);
    let most_under = 12.0;
    assert!(under <= most_under, "the quietest 5 ms are {under} dB under their mean");
}

#[test]
fn a_finger_that_slides_along_a_plain_string_is_first_heard_at_the_first_fret_it_passes() {
    let line = slide_between(B_STRING_E, HIGH_A);
    let knocks = finger_noise_of(UP_THE_NECK, &line, &[TOUCH, TOUCH]);
    let first = knocks.iter().position(|sample| *sample != 0.0).expect("a knock");
    let first = first as f64 / RATE - SECOND;
    let near = 0.002;
    assert!((first - FIRST_FRET_PASSED).abs() < near, "{first} s into the slide");
    let after = between(&knocks, SECOND + first, SECOND + SLIDES);
    assert!(after.chunks((RUB_STEP * RATE) as usize).all(|step| energy_of(step) > 0.0));
}

#[test]
fn a_route_to_pick_noise_or_finger_noise_makes_that_noise_louder() {
    let (pick_noise, finger_noise, least_louder) = ((25, 0), (0, 20), 6.0);
    let picked = (two_notes(D_STRING_E, D_STRING_A), SECOND - SCRAPES, SECOND);
    let slid = (slide_between(D_STRING_E, D_STRING_A), SECOND, SECOND + SLIDES);
    let cases = [(PICK_NOISE, pick_noise, picked), (FINGER_NOISE, finger_noise, slid)];
    for (noise, noises, (line, from, to)) in cases {
        let playing = |guitar: &Instrument| line_of(guitar, &line, &[TOUCH, TOUCH]);
        let clean = playing(&guitar(AT_THE_NUT, (0, 0), &[]));
        let noise_at = |amount: i128| {
            let mut routed = Sound::of(&guitar(AT_THE_NUT, noises, &[])).synth().to_data();
            routed.set(MATRIX, list(vec![route(VELOCITY, noise, amount)]));
            let noisy = playing(&instrument(routed));
            let apart = noisy.iter().zip(&clean).map(|(noisy, clean)| noisy - clean);
            energy_of(between(&apart.collect::<Vec<f32>>(), from, to))
        };
        let louder = decibels(noise_at(HALF), noise_at(0));
        assert!(louder >= least_louder, "{noise}: {louder} dB louder");
    }
}

/// What the keys G1 and then C2 on the low E string play, the second pressed as the first is let go.
fn keys_along_a_string(noises: (i128, i128)) -> Vec<f32> {
    let velocity = 100;
    let document = guitar_set(guitar(HIGHER, noises, &[]));
    let clock = TestClock::default();
    let mut playback = playback_on(&clock);
    for pitch in [LOW_G, LOW_C] {
        let struck = SoundingKey { note: pitch as u8, velocity };
        playback.press_key(&document, &lead_synth(&document), struck).expect("it sounds");
        clock.advance(Duration::from_secs_f64(SECOND));
        playback.release_key(pitch as u8);
    }
    let samples = rendered_keys(playback.key_transport(KeyEngine::Song), 2.0 * SECOND);
    samples.iter().step_by(CHANNELS).copied().collect()
}

#[test]
fn a_key_has_its_picks_scrape_and_no_squeak() {
    let before_the_note = 0.007;
    let scraped = keys_along_a_string((FULL, 0));
    assert!(energy_of(between(&scraped, 0.0, SCRAPES)) > 0.0, "the scrape follows the key");
    let clean = keys_along_a_string((0, 0));
    assert!(energy_of(between(&clean, 0.0, before_the_note)) == 0.0);
    assert_eq!(keys_along_a_string((0, FULL)), clean, "a finger is not heard moving");
}
