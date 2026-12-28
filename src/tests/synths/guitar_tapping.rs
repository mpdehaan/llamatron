// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tapped Guitar as a person plays it: each tap in tune and near as loud as a pick as a whole, louder on a thicker
//! string, for a harder touch and a harder fingertip, the same each time it is played again, and the lower note of a
//! string springing from under the finger that leaves it.

use std::ops::{Range, RangeInclusive};

use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::dsp::testing::loudness::WeightedSound;
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks, NoteStyle, Techniques};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    FINGER_NOISE, HARDNESS, PICK_NOISE, PLAYED_WITH, POSITION, TAPPING,
};
use llamatron_synthesis::synth::oscillators::guitar::fingering::{OpenTuning, HIGHEST_FRET};

use super::guitar_chord_keys::{
    OnString, Triad, TriadShape, B_STRING, C_MAJOR, D_MINOR, D_STRING, E_MAJOR, E_SHAPE,
    FIFTH_FRET, G_STRING, HIGH_E, LOW_C,
};
use super::guitar_lines::{between, decibels, line_note, placed_line, LineNote};
use super::guitar_noises::power_in;
use super::guitar_plucks::{played, preset_named, preset_with, PICKED};
use super::guitar_presets::ELECTRIC_TAPPED;
use super::held_keys::CHANNELS;
use super::testing::{
    cents, energy_of, partial_near, slot_named, squared, text, whole, NoteAtSample, RATE,
};

/// The techniques' names, as the Keyswitch Map shows them.
const TAP: &str = "Tap";
const LEGATO: &str = "Legato";
/// The lowest string, by its place.
const LOW_E: usize = 0;
/// Velocity 100, of 127, and other velocities as shares of the greatest.
const TOUCH: f64 = 100.0 / MAX_VELOCITY;
const SOFTEST: f64 = 30.0 / MAX_VELOCITY;
const SOFT: f64 = 60.0 / MAX_VELOCITY;
const HARDEST: f64 = 1.0;
/// When a note's pitch is read, in seconds from its start to the middle of a window, and how long the windows are.
pub(crate) const SETTLED: f64 = 0.050;
pub(crate) const WINDOW: f64 = 0.050;
const SHORT_WINDOW: f64 = 0.020;
/// How long a note's start is read, in seconds.
const START: f64 = 0.050;
/// The end of bounds that have only a least, and the start of ones that have only a most.
const NO_MOST: f64 = f64::INFINITY;
const NO_LEAST: f64 = f64::NEG_INFINITY;
/// The bands a note is compared in, in hertz.
const HIGH: Range<f64> = 2_000.0..5_000.0;
const HEARD: Range<f64> = 20.0..20_000.0;
/// How long a quarter note lasts, in sixteenths.
const QUARTER: i128 = 4;
/// How long a note played alone sounds, in seconds.
const ALONE: f64 = 0.4;

/// The first Electric sound with its hand at the fifth fret, no noise of its hands, and some of its own settings.
pub(crate) fn electric(own: &[(&str, Data)]) -> Instrument {
    let silent = [(PICK_NOISE, whole(0)), (FINGER_NOISE, whole(0)), (POSITION, whole(FIFTH_FRET))];
    preset_with(PICKED, &[&silent[..], own].concat())
}

/// The same tapped.
pub(crate) fn tapped(own: &[(&str, Data)]) -> Instrument {
    electric(&[&[(PLAYED_WITH, text(TAPPING))][..], own].concat())
}

/// The pitch of a fret of a string in standard tuning.
fn pitch_on(string: usize, fret: i64) -> f64 {
    (OpenTuning::Standard.open_strings()[string] + fret) as f64
}

/// The marks of a note played at a fret of a string.
pub(crate) fn marks_on(string: usize, fret: i64) -> NoteMarks {
    let place = Some(LanePlace::new(string, fret));
    NoteMarks { style: NoteStyle { place, ..NoteStyle::NONE }, ..NoteMarks::default() }
}

/// The sample a time in seconds is at.
pub(crate) fn sample(seconds: f64) -> usize {
    (seconds * RATE).round() as usize
}

/// What a Guitar plays of one note at a fret of a string at rest, for ALONE seconds.
fn one_note(guitar: &Instrument, on: OnString, velocity: f64) -> Vec<f32> {
    one_marked_note(guitar, on, velocity, Techniques::default())
}

/// The same of a note marked with techniques.
fn one_marked_note(
    guitar: &Instrument,
    (string, fret): OnString,
    velocity: f64,
    techniques: Techniques,
) -> Vec<f32> {
    let (start, end) = (0, sample(ALONE));
    let plain = marks_on(string, fret);
    let marks = NoteMarks { style: NoteStyle { techniques, ..plain.style }, ..plain };
    let note = NoteAtSample { pitch: pitch_on(string, fret), marks, start, end, velocity };
    played(guitar, &[note], end)
}

/// What a Guitar plays of notes at frets of one string, one after another, each so many seconds and ending as the next
/// starts.
fn along_string(guitar: &Instrument, string: usize, frets: &[i64], seconds: f64) -> Vec<f32> {
    let note = |(place, fret): (usize, &i64)| NoteAtSample {
        pitch: pitch_on(string, *fret),
        marks: marks_on(string, *fret),
        start: sample(place as f64 * seconds),
        end: sample((place + 1) as f64 * seconds),
        velocity: TOUCH,
    };
    let notes: Vec<NoteAtSample> = frets.iter().enumerate().map(note).collect();
    played(guitar, &notes, sample(frets.len() as f64 * seconds))
}

/// How far the first partial of a playing is above a pitch, in cents, in a window of a length around a time.
pub(crate) fn cents_at(playing: &[f32], (seconds, window): (f64, f64), pitch: f64) -> f64 {
    let half = window / 2.0;
    let hertz = frequency_of(pitch);
    cents(partial_near(between(playing, seconds - half, seconds + half), hertz), hertz)
}

/// The largest sample of a stretch, squared.
pub(crate) fn peak(samples: &[f32]) -> f64 {
    let largest = samples.iter().fold(0.0_f32, |most, sample| most.max(sample.abs()));
    squared(f64::from(largest))
}

/// The energy of a playing's START from a time.
fn start_energy(playing: &[f32], from: f64) -> f64 {
    energy_of(between(playing, from, from + START))
}

/// Assert that every reading of a table is within its bounds, showing each that is not.
pub(crate) fn assert_within(readings: &[(String, f64, Range<f64>)]) {
    let is_outside = |(_, read, bounds): &&(String, f64, Range<f64>)| {
        !(bounds.start..=bounds.end).contains(read)
    };
    let shown = |(what, read, bounds): &(String, f64, Range<f64>)| {
        format!("{what}: {read:.2}, not {:.1} to {:.1}", bounds.start, bounds.end)
    };
    let outside: Vec<String> = readings.iter().filter(is_outside).map(shown).collect();
    assert!(outside.is_empty(), "{} of {} outside: {outside:#?}", outside.len(), readings.len());
}

/// How far a tapped note is above its pitch, on the plain G string and on any other, and above the same note picked, in
/// cents.
const G_STRING_CENTS: Range<f64> = -1.0..10.0;
const CENTS: Range<f64> = -1.0..7.0;
const CENTS_OVER_PICK: Range<f64> = NO_LEAST..2.0;

#[test]
fn a_tapped_note_is_on_the_string_of_the_picked_one_in_tune_with_it() {
    let (tapped, picked) = (tapped(&[]), electric(&[]));
    let chord = |(place, notes): (i128, Triad)| {
        let start = place * QUARTER;
        notes.map(|note| line_note(f64::from(note), start, start + QUARTER))
    };
    let line: Vec<LineNote> = (0..).zip([C_MAJOR, D_MINOR, E_MAJOR]).flat_map(chord).collect();
    let places = |guitar: &Instrument| -> Vec<Option<LanePlace>> {
        placed_line(guitar, &line).iter().map(|marks| marks.style.place).collect()
    };
    assert_eq!(places(&tapped), places(&picked));
    let mut readings = Vec::new();
    for (note, place) in line.iter().zip(places(&tapped)) {
        let place = place.expect("a string reaches it");
        let on = (place.lane(), place.position());
        let [of_tap, of_pick] = [&tapped, &picked]
            .map(|guitar| cents_at(&one_note(guitar, on, TOUCH), (SETTLED, WINDOW), note.pitch));
        let in_tune = if on.0 == G_STRING { G_STRING_CENTS } else { CENTS };
        readings.push((format!("{on:?}, cents"), of_tap, in_tune));
        readings.push((format!("{on:?}, cents over the pick"), of_tap - of_pick, CENTS_OVER_PICK));
    }
    assert_within(&readings);
}

/// The fret over which the two lowest strings are far up; and how far a tap there is above its pitch and above the same
/// note picked, in cents.
const FAR_UP: i64 = 12;
const FAR_UP_CENTS: Range<f64> = NO_LEAST..18.0;
const FAR_UP_CENTS_OVER_PICK: Range<f64> = NO_LEAST..9.0;

#[test]
fn a_tap_is_no_sharper_than_a_pick_but_on_the_low_strings_top_frets() {
    let (tapped, picked) = (tapped(&[]), electric(&[]));
    // From 5 ms after the note's start, over 60 ms.
    let read_at = (0.035, 0.060);
    let frets_of = |string: usize| (1..=HIGHEST_FRET).map(move |fret| (string, fret));
    let mut readings = Vec::new();
    for on @ (string, fret) in (LOW_E..=HIGH_E).flat_map(frets_of) {
        let is_far_up_a_low_string = string < D_STRING && fret > FAR_UP;
        let over_the_pick =
            if is_far_up_a_low_string { FAR_UP_CENTS_OVER_PICK } else { CENTS_OVER_PICK };
        let [of_tap, of_pick] = [&tapped, &picked]
            .map(|guitar| cents_at(&one_note(guitar, on, TOUCH), read_at, pitch_on(string, fret)));
        let over = of_tap - of_pick;
        readings.push((format!("{on:?}, cents over the pick"), over, over_the_pick));
        if is_far_up_a_low_string {
            readings.push((format!("{on:?}, cents"), of_tap, FAR_UP_CENTS));
        }
    }
    assert_within(&readings);
}

/// The frets a tap is compared with a pick at, and how long its loudness is read, in seconds.
const COMPARED_FRETS: [i64; 3] = [5, 12, 17];
const LOUDNESS_READ: Range<f64> = 0.0..0.300;
/// How much louder taps are than the same notes picked, as a mean over the strings and frets, in decibels.
const AS_LOUD_AS_PICK: Range<f64> = -2.5..2.5;
/// How much louder a note marked Tap on a picked Guitar is than one that Played with taps, on each string, the lowest
/// first, in decibels, as the strings of a picked Guitar are, and how near that it is.
const MARKED_LOUDER: [f64; 6] = [-0.65, -0.75, -0.75, 1.25, 0.75, 0.15];
const MARKED_WITHIN: f64 = 0.5;

/// A playing at a rate as the ear hears it from both sides.
pub(crate) fn heard_sound(playing: &[f32], rate: f64) -> WeightedSound {
    let both: Vec<f64> = playing.iter().flat_map(|sample| [f64::from(*sample); CHANNELS]).collect();
    WeightedSound::new(&both, rate)
}

/// How loud the ear hears a stretch of a playing, in seconds, in decibels of full scale.
pub(crate) fn heard_decibels(playing: &[f32], stretch: &Range<f64>) -> f64 {
    decibels(heard_sound(playing, RATE).power(stretch), 1.0)
}

/// How loud the ear hears the start of a playing, in decibels of full scale.
fn start_decibels(playing: &[f32]) -> f64 {
    heard_decibels(playing, &LOUDNESS_READ)
}

pub(crate) fn mean_of(numbers: &[f64]) -> f64 {
    numbers.iter().sum::<f64>() / numbers.len() as f64
}

#[test]
fn tapped_notes_are_as_loud_to_the_ear_as_picked_ones_as_a_whole() {
    let (tapped, picked) = (tapped(&[]), electric(&[]));
    let techniques = Techniques::default().with(slot_named(&picked, TAP));
    let mut readings = Vec::new();
    let mut over_picks = Vec::new();
    for on in (LOW_E..=HIGH_E).flat_map(|string| COMPARED_FRETS.map(|fret| (string, fret))) {
        let tap = start_decibels(&one_note(&tapped, on, TOUCH));
        let marked = start_decibels(&one_marked_note(&picked, on, TOUCH, techniques));
        let louder = marked - tap - MARKED_LOUDER[on.0];
        let near = -MARKED_WITHIN..MARKED_WITHIN;
        readings.push((format!("{on:?}, marked, dB over its string's"), louder, near));
        over_picks.push(tap - start_decibels(&one_note(&picked, on, TOUCH)));
    }
    readings.push(("over the picked notes, dB".into(), mean_of(&over_picks), AS_LOUD_AS_PICK));
    assert_within(&readings);
}

/// How loud the ear hears each string's taps against the mean of these strings', in decibels, and how far from that they
/// may be.
const TAPS_BY_STRING: [(usize, f64); 4] =
    [(D_STRING, 2.6), (G_STRING, 0.9), (B_STRING, -0.7), (HIGH_E, -2.8)];
const NEAR: f64 = 1.0;

#[test]
fn taps_at_one_velocity_are_louder_the_thicker_their_string() {
    let guitar = preset_named(ELECTRIC_TAPPED);
    let level = |(string, _): (usize, f64)| {
        let at_fret = |fret: i64| start_decibels(&one_note(&guitar, (string, fret), TOUCH));
        mean_of(&COMPARED_FRETS.map(at_fret))
    };
    let levels = TAPS_BY_STRING.map(level);
    let mean = mean_of(&levels);
    let reading = |((string, louder), level): (&(usize, f64), &f64)| {
        (format!("string {string}, dB"), level - mean, louder - NEAR..louder + NEAR)
    };
    let readings: Vec<_> = TAPS_BY_STRING.iter().zip(&levels).map(reading).collect();
    assert_within(&readings);
}

/// The velocities that taps are played at, one after another, and how much louder each is than the one before, in
/// decibels.
const EVERY_VELOCITY: RangeInclusive<i32> = 40..=127;
const NO_SOFTER: Range<f64> = -0.3..NO_MOST;

#[test]
fn a_tap_is_louder_the_harder_it_is_at_every_velocity() {
    let guitar = tapped(&[]);
    let (frets, read) = ([12, 17, 22], 0.100);
    let mut readings = Vec::new();
    for fret in frets {
        let level = |velocity: i32| {
            let playing = one_note(&guitar, (HIGH_E, fret), f64::from(velocity) / MAX_VELOCITY);
            energy_of(between(&playing, 0.0, read))
        };
        let levels: Vec<f64> = EVERY_VELOCITY.map(level).collect();
        for (velocity, pair) in EVERY_VELOCITY.skip(1).zip(levels.windows(PAIR)) {
            let louder = decibels(pair[1], pair[0]);
            readings.push((format!("fret {fret}, velocity {velocity}"), louder, NO_SOFTER));
        }
    }
    assert_within(&readings);
}

/// One tap on a silent string, at a string's fret, and the most cents it is above its pitch.
const TAPS_IN_TUNE: [(usize, i64, f64); 12] = [
    (HIGH_E, 1, 4.0),
    (HIGH_E, 12, 4.0),
    (HIGH_E, 22, 4.0),
    (B_STRING, 1, 4.0),
    (B_STRING, 12, 4.0),
    (B_STRING, 22, 4.0),
    (G_STRING, 1, 6.0),
    (G_STRING, 12, 8.0),
    (G_STRING, 22, 12.0),
    (LOW_E, 1, 15.0),
    (LOW_E, 12, 22.0),
    (LOW_E, 22, 45.0),
];
/// How many times as many cents above its pitch the hardest tap is as a plain one.
const TIMES_AS_SHARP: Range<f64> = NO_LEAST..2.1;

#[test]
fn a_tap_on_a_silent_string_is_in_tune() {
    let guitar = tapped(&[]);
    let mut readings = Vec::new();
    for (string, fret, most) in TAPS_IN_TUNE {
        let [plain, hardest] = [TOUCH, HARDEST].map(|velocity| {
            let playing = one_note(&guitar, (string, fret), velocity);
            cents_at(&playing, (SETTLED, WINDOW), pitch_on(string, fret))
        });
        readings.push((format!("string {string}, fret {fret}"), plain, -most..most));
        let harder = hardest / plain.max(1.0);
        let cents = format!("{hardest:.1} cents against {plain:.1}");
        let name = format!("string {string}, fret {fret}, hardest, {cents}, times as many");
        readings.push((name, harder, TIMES_AS_SHARP));
    }
    assert_within(&readings);
}

/// How much louder a tap up the neck is than one near the nut, on a silent string, and than one lower down on a string
/// that sounds at a lower fret still, in decibels.
const ALONG_SILENT_STRING: Range<f64> = -10.0..10.0;
const ALONG_SOUNDING_STRING: Range<f64> = -8.0..8.0;

#[test]
fn taps_are_about_as_loud_along_the_neck() {
    let guitar = tapped(&[]);
    let (near_the_nut, fifth, eighth, twelfth, seventeenth) = (3, 5, 8, 12, 17);
    let alone = |fret: i64| peak(&one_note(&guitar, (G_STRING, fret), TOUCH));
    let second = 0.2;
    let from_fifth = |fret: i64| {
        let playing = along_string(&guitar, G_STRING, &[fifth, fret], second);
        peak(between(&playing, second, second + START))
    };
    let mut readings = Vec::new();
    for fret in [eighth, twelfth, seventeenth] {
        let louder = decibels(alone(fret), alone(near_the_nut));
        readings.push((format!("fret {fret} over fret 3"), louder, ALONG_SILENT_STRING));
    }
    let louder = decibels(from_fifth(twelfth), from_fifth(eighth));
    readings.push(("fret 12 over fret 8, from fret 5".into(), louder, ALONG_SOUNDING_STRING));
    assert_within(&readings);
}

/// How far each tap of a repeated one is from the second in level and from the first, in decibels, and from the second in
/// pitch, in cents.
const AS_LOUD_AS_SECOND: Range<f64> = -2.0..2.0;
const AS_LOUD_AS_FIRST: Range<f64> = -3.0..3.0;
const AS_SHARP_AS_SECOND: Range<f64> = -3.0..3.0;

#[test]
fn a_note_tapped_over_and_over_is_the_same_note_each_time() {
    let (fret, apart, taps) = (17, 0.125, 16);
    let playing = along_string(&tapped(&[]), HIGH_E, &vec![fret; taps], apart);
    let at = |tap: usize| tap as f64 * apart;
    let level = |tap: usize| start_energy(&playing, at(tap));
    let cents_of =
        |tap: usize| cents_at(&playing, (at(tap) + SETTLED, WINDOW), pitch_on(HIGH_E, fret));
    let mut readings = Vec::new();
    for tap in 1..taps {
        let over = |other: usize| decibels(level(tap), level(other));
        readings.push((format!("tap {tap}, dB"), over(1), AS_LOUD_AS_SECOND));
        readings.push((format!("tap {tap}, dB over the first"), over(0), AS_LOUD_AS_FIRST));
        let sharper = cents_of(tap) - cents_of(1);
        readings.push((format!("tap {tap}, cents"), sharper, AS_SHARP_AS_SECOND));
    }
    assert_within(&readings);
}

/// How often a note's pitch is read, in seconds; and how much louder the lower note that springs from a string is than
/// the tap before it, in decibels, and how far its pitch moves, in cents.
const READ_EVERY: f64 = 0.010;
const AS_LOUD_AS_THE_TAP: Range<f64> = -5.0..5.0;
const PITCH_MOVES: Range<f64> = 0.0..5.0;

#[test]
fn the_lower_note_of_a_string_springs_from_under_the_finger_that_leaves_it_as_loud_as_the_tap() {
    let (low, high, apart, readings) = (5, 12, 0.2, 12);
    let playing = along_string(&tapped(&[]), B_STRING, &[low, high, low], apart);
    let lower = 2.0 * apart;
    let louder = decibels(start_energy(&playing, lower), start_energy(&playing, apart));
    let read = |step: u32| {
        let middle = lower + f64::from(step) * READ_EVERY + WINDOW / 2.0;
        cents_at(&playing, (middle, WINDOW), pitch_on(B_STRING, low))
    };
    let cents: Vec<f64> = (1..=readings).map(read).collect();
    let most = cents.iter().copied().fold(f64::MIN, f64::max);
    let least = cents.iter().copied().fold(f64::MAX, f64::min);
    assert_within(&[
        ("the lower note, dB".into(), louder, AS_LOUD_AS_THE_TAP),
        ("its pitch moves, cents".into(), most - least, PITCH_MOVES),
    ]);
}

/// A note at a fret of a string from one time to another, in seconds.
fn note_between((string, fret): OnString, start: f64, end: f64) -> NoteAtSample {
    NoteAtSample {
        pitch: pitch_on(string, fret),
        marks: marks_on(string, fret),
        start: sample(start),
        end: sample(end),
        velocity: TOUCH,
    }
}

/// How much louder a chord is after another than on its own, in decibels.
const AS_LOUD_AS_ALONE: Range<f64> = -2.0..2.0;

#[test]
fn a_chord_tapped_below_the_one_before_it_after_a_pause_is_as_loud_as_on_silent_strings() {
    let (first_ends, starts, ends) = (0.3, 0.9, 1.2);
    let chord = |shape: TriadShape, (from, to): (f64, f64)| {
        shape.map(|on| note_between(on, from, to)).to_vec()
    };
    let e_major = chord(E_SHAPE, (0.0, first_ends));
    let c_major = chord(LOW_C, (starts, ends));
    let start_of_c_major = |notes: Vec<NoteAtSample>| {
        start_energy(&played(&tapped(&[]), &notes, sample(ends)), starts)
    };
    let after_e_major = [e_major, c_major.clone()].concat();
    let louder = decibels(start_of_c_major(after_e_major), start_of_c_major(c_major));
    assert_within(&[("after E major over on its own, dB".into(), louder, AS_LOUD_AS_ALONE)]);
}

/// How much louder a low note is after a gap between the keys than without one, in decibels.
const AS_LOUD_WITH_A_GAP: Range<f64> = -1.0..1.0;

#[test]
fn a_fast_lower_note_springs_from_under_the_finger_that_leaves_it_with_a_gap_between_the_keys_too()
{
    let (high, low) = ((HIGH_E, 12), (HIGH_E, 7));
    let (apart, end, gap) = (0.125, 0.3, 0.020);
    let start_of_low = |gap: f64| {
        let line = [note_between(high, 0.0, apart - gap), note_between(low, apart, end)];
        start_energy(&played(&tapped(&[]), &line, sample(end)), apart)
    };
    let louder = decibels(start_of_low(gap), start_of_low(0.0));
    assert_within(&[("with a gap over without, dB".into(), louder, AS_LOUD_WITH_A_GAP)]);
}

/// Where taps are compared, and how much louder in all and in the highs one at velocity 127 is than one at 60, one at 100
/// than one at 30, and in the highs one with the hardest fingertip than with the softest, in decibels.
const TOUCHED: [OnString; 4] = [(LOW_E, 12), (G_STRING, 5), (B_STRING, 12), (HIGH_E, 12)];
const HARDEST_OVER_SOFT: Range<f64> = 3.0..10.0;
const HIGHS_OVER_SOFT: Range<f64> = 3.0..NO_MOST;
const PLAIN_OVER_SOFTEST: Range<f64> = 8.0..NO_MOST;
const HARD_TIP_OVER_SOFT: Range<f64> = 6.0..NO_MOST;
/// The hardest fingertip, in percent.
const HARD_TIP: i128 = 100;

#[test]
fn a_harder_touch_taps_louder_and_brighter_and_a_harder_fingertip_brighter() {
    let start = |playing: &[f32], band: &Range<f64>| power_in(playing, band, (0.0, START));
    let over = |one: &[f32], other: &[f32], band: Range<f64>| {
        decibels(start(one, &band), start(other, &band))
    };
    let mut readings = Vec::new();
    for on in TOUCHED {
        let of_velocity = |velocity: f64| one_note(&tapped(&[]), on, velocity);
        let [softest, soft, plain, hardest] = [SOFTEST, SOFT, TOUCH, HARDEST].map(of_velocity);
        let of_tip = |percent: i128| one_note(&tapped(&[(HARDNESS, whole(percent))]), on, TOUCH);
        let level = over(&hardest, &soft, HEARD);
        let highs = over(&hardest, &soft, HIGH);
        let plain = over(&plain, &softest, HEARD);
        let of_hardness = over(&of_tip(HARD_TIP), &of_tip(0), HIGH);
        readings.extend([
            (format!("{on:?}, 127 over 60, dB"), level, HARDEST_OVER_SOFT),
            (format!("{on:?}, 127 over 60, dB of highs"), highs, HIGHS_OVER_SOFT),
            (format!("{on:?}, 100 over 30, dB"), plain, PLAIN_OVER_SOFTEST),
            (format!("{on:?}, Hardness 100 over 0, dB"), of_hardness, HARD_TIP_OVER_SOFT),
        ]);
    }
    assert_within(&readings);
}

/// Tapped lines with no mark, one note at a time: a figure of leaps on one string and a scale; how long each note lasts,
/// and the window its pitch is read in, in seconds, long enough for some eighteen cycles of its lowest note where the
/// note lasts that long.
const PLAIN_LINES: [(&[f64], f64, f64); 2] = [
    (&[76.0, 69.0, 72.0, 76.0, 69.0, 72.0, 77.0, 69.0, 72.0, 79.0, 71.0, 74.0], 0.0714, 0.040),
    (&[60.0, 62.0, 64.0, 65.0, 67.0, 69.0, 71.0, 72.0], 0.25, 0.070),
];
/// How far a note of a tapped line is above its pitch, on the plain G string and on any other, and how far it rises from
/// one reading to the next, in cents.
const LINE_G_STRING_CENTS: Range<f64> = -2.0..8.0;
const LINE_CENTS: Range<f64> = -2.0..5.0;
const RISES: Range<f64> = NO_LEAST..1.0;

#[test]
fn a_tapped_line_stays_on_its_notes_from_soon_after_each_starts_to_its_end() {
    let guitar = tapped(&[]);
    let mut readings = Vec::new();
    for (pitches, lasts, window) in PLAIN_LINES {
        let steps: Vec<LineNote> =
            (0..).zip(pitches).map(|(step, pitch)| line_note(*pitch, step, step + 1)).collect();
        let at = |place: usize| place as f64 * lasts;
        let note = |(place, marks): (usize, NoteMarks)| NoteAtSample {
            pitch: pitches[place],
            marks,
            start: sample(at(place)),
            end: sample(at(place + 1)),
            velocity: TOUCH,
        };
        let notes: Vec<NoteAtSample> =
            placed_line(&guitar, &steps).into_iter().enumerate().map(note).collect();
        let playing = played(&guitar, &notes, sample(at(pitches.len())));
        for (place, note) in notes.iter().enumerate() {
            let on_g = note.marks.style.place.is_some_and(|place| place.lane() == G_STRING);
            let in_tune = if on_g { LINE_G_STRING_CENTS } else { LINE_CENTS };
            let last = lasts - window / 2.0;
            let times = (0..).map(|step| SETTLED + f64::from(step) * READ_EVERY);
            let read: Vec<(f64, f64)> = times
                .take_while(|time| *time <= last)
                .map(|time| (time, cents_at(&playing, (at(place) + time, window), note.pitch)))
                .collect();
            let name = |time: f64| format!("note {place}, {}, at {time:.3} s", note.pitch);
            let above = |(time, read): &(f64, f64)| {
                (format!("{}, cents", name(*time)), *read, in_tune.clone())
            };
            readings.extend(read.iter().map(above));
            readings.extend(read.windows(PAIR).map(|pair| {
                let rise = pair[1].1 - pair[0].1;
                (format!("{}, rises by cents", name(pair[1].0)), rise, RISES)
            }));
        }
    }
    assert_within(&readings);
}

/// The energy that the second of two notes on a string starts with, a second each, the second marked with a technique.
fn second_marked(
    guitar: &Instrument,
    string: usize,
    frets: [i64; PAIR],
    name: Option<&str>,
) -> f64 {
    let marked = |techniques: Techniques, name: &str| techniques.with(slot_named(guitar, name));
    let techniques = name.into_iter().fold(Techniques::default(), marked);
    let note = |place: usize, techniques: Techniques| {
        let marks = marks_on(string, frets[place]);
        NoteAtSample {
            pitch: pitch_on(string, frets[place]),
            marks: NoteMarks { style: NoteStyle { techniques, ..marks.style }, ..marks },
            start: sample(place as f64),
            end: sample((place + 1) as f64),
            velocity: TOUCH,
        }
    };
    let notes = [note(0, Techniques::default()), note(1, techniques)];
    start_energy(&played(guitar, &notes, sample(1.0 + ALONE)), 1.0)
}

/// How much louder a hammer-on is than a tap, and a note that a finger pulls off to than one it only lets go to, in
/// decibels.
const HAMMERED_OVER_TAPPED: Range<f64> = -10.7..-4.7;
const PULLED_OVER_LET_GO: Range<f64> = 2.0..NO_MOST;

#[test]
fn a_hammer_on_is_softer_than_a_tap_and_a_pull_off_flicks_the_string_besides() {
    let (picked, tapped) = (electric(&[]), tapped(&[]));
    let (up, down) = ([5, 7], [12, 5]);
    let hammered = |name: &str| second_marked(&picked, G_STRING, up, Some(name));
    let pulled = |name: Option<&str>| second_marked(&tapped, B_STRING, down, name);
    let hammered = decibels(hammered(LEGATO), hammered(TAP));
    let pulled = decibels(pulled(Some(LEGATO)), pulled(None));
    assert_within(&[
        ("hammered over tapped, dB".into(), hammered, HAMMERED_OVER_TAPPED),
        ("pulled off over let go, dB".into(), pulled, PULLED_OVER_LET_GO),
    ]);
}

/// How much louder a picked note is than the one at the first fret, in decibels, and how far one at the highest fret is
/// from its pitch soon after its start, in cents.
const AS_LOUD_AS_FIRST_FRET: Range<f64> = -3.0..3.0;
const HIGHEST_FRET_CENTS: Range<f64> = -14.0..14.0;

#[test]
fn a_picked_note_is_as_loud_and_in_tune_all_along_a_string() {
    let guitar = electric(&[]);
    let (middle, soon) = (12, 0.005);
    let at_fret = |fret: i64| one_note(&guitar, (G_STRING, fret), TOUCH);
    let [first, middle, highest] = [1, middle, HIGHEST_FRET].map(at_fret);
    let louder = |note: &[f32]| decibels(peak(note), peak(&first));
    let early = (soon + SHORT_WINDOW / 2.0, SHORT_WINDOW);
    let cents = cents_at(&highest, early, pitch_on(G_STRING, HIGHEST_FRET));
    assert_within(&[
        ("fret 12, dB".into(), louder(&middle), AS_LOUD_AS_FIRST_FRET),
        ("fret 22, dB".into(), louder(&highest), AS_LOUD_AS_FIRST_FRET),
        ("fret 22, cents".into(), cents, HIGHEST_FRET_CENTS),
    ]);
}
