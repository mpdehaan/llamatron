// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How loud the Guitar's strings are beside each other, as the ear weighs them: at one velocity every open string is as
//! much louder or softer than the others as was chosen by ear, on a guitar and on a bass, a note is as near as that to as
//! loud on each string that plays it, and as loud through dark pickups as through bright ones.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::dsp::testing::loudness::{lufs, WeightedSound};
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks, NoteStyle};
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS_TUNING, FINGERS, FIVE_STRING, FRETLESS, HARDNESS, MIDDLE_BRIDGE, MWAH, PICKUPS,
    PICKUP_TYPE, PICK_POSITION, PLAYED_WITH, PLECTRUM, TONE,
};
use llamatron_synthesis::synth::oscillators::guitar::fingering::HIGHEST_FRET;

use crate::synths::guitar_levels::{each_with_each, every_value, numbers, Changes};
use crate::synths::guitar_plucks::{
    played, preset_sound, BASS_FINGERSTYLE, BASS_FRETLESS, BASS_MUTED_THUMB, BASS_SLAPPED, PICKED,
};
use crate::synths::held_keys::CHANNELS;
use crate::synths::testing::{instrument, text, whole, NoteAtSample, RATE};

/// The open strings of a guitar, of a bass and of a five-string bass, by MIDI number, the lowest first.
pub(crate) const GUITAR_STRINGS: &[i64] = &[40, 45, 50, 55, 59, 64];
pub(crate) const BASS_STRINGS: &[i64] = &[28, 33, 38, 43];
pub(crate) const FIVE_BASS_STRINGS: &[i64] = &[23, 28, 33, 38, 43];
/// The strings of a guitar, of a bass and of a five-string bass, each with how much louder than the mean of them it was
/// chosen to be by ear.
const GUITAR: OpenStrings =
    OpenStrings { notes: GUITAR_STRINGS, louder: &[-0.65, -0.75, -0.75, 1.25, 0.75, 0.15] };
const FOUR_STRING_BASS: OpenStrings =
    OpenStrings { notes: BASS_STRINGS, louder: &[1.5, 0.5, -0.5, -1.5] };
const FIVE_STRING_BASS: OpenStrings =
    OpenStrings { notes: FIVE_BASS_STRINGS, louder: &[1.5, 1.5, 0.5, -0.5, -1.5] };
/// How hard each note is struck, velocity 100, and how long it is heard, in seconds.
const TOUCH: f64 = 100.0 / 127.0;
const HEARD: f64 = 0.3;
/// How far an open string may be from how loud it was chosen to be, and how much louder than that a note at a fret may be
/// than the same note on an open string, in decibels: a shorter string moves over the pickup for more of each cycle.
const CHOSEN_WITHIN: f64 = 1.5;
const LOUDER_AT_A_FRET: RangeInclusive<f64> = -0.5..=3.0;
/// The values of Tone and of Hardness that every note is heard at, and how near as loud as the first sound's a note is,
/// in decibels.
const TONES: [i128; 3] = [0, 20, 100];
const HARDNESSES: [i128; 2] = [0, 70];
const AS_LOUD_WITHIN: f64 = 0.5;
/// How loud the open strings of the first Electric sound are in the mean, in LUFS, and how near that is in decibels.
const MEAN_LOUDNESS: f64 = -33.3;
const MEAN_WITHIN: f64 = 0.5;
/// The notes that several strings play, each as the string and the fret of each place, the open string first: E4, B3, G3,
/// D3 and A2.
const SAME_NOTES: [&[(usize, i64)]; 5] = [
    &[(5, 0), (4, 5), (3, 9)],
    &[(4, 0), (3, 4)],
    &[(3, 0), (2, 5)],
    &[(2, 0), (1, 5)],
    &[(1, 0), (0, 5)],
];

/// The notes of the open strings, the lowest first, by MIDI number, and how much louder each is than their mean, in
/// decibels.
#[derive(Clone, Copy)]
struct OpenStrings {
    notes: &'static [i64],
    louder: &'static [f64],
}

/// An instrument at its preset's own Volume, and its open strings.
struct Strings {
    played: Instrument,
    open: OpenStrings,
}

impl Strings {
    /// A preset with some of its oscillators' settings set, and its open strings.
    fn new(preset: &str, own: &[(&str, Data)], open: OpenStrings) -> Strings {
        Strings { played: instrument(preset_sound(preset, own)), open }
    }

    /// How loud a string is at a fret as the ear weighs its first moments, in LUFS.
    fn loudness(&self, string: usize, fret: i64) -> f64 {
        self.loudness_over(HEARD, string, fret)
    }

    /// How loud a string is at a fret as the ear weighs its first seconds, in LUFS.
    fn loudness_over(&self, seconds: f64, string: usize, fret: i64) -> f64 {
        let place = Some(LanePlace::new(string, fret));
        let end = (seconds * RATE) as usize;
        let note = NoteAtSample {
            pitch: (self.open.notes[string] + fret) as f64,
            marks: NoteMarks {
                style: NoteStyle { place, ..NoteStyle::NONE },
                ..NoteMarks::default()
            },
            start: 0,
            end,
            velocity: TOUCH,
        };
        let both: Vec<f64> = played(&self.played, &[note], end)
            .iter()
            .flat_map(|sample| [f64::from(*sample); CHANNELS])
            .collect();
        lufs(WeightedSound::new(&both, RATE).power(&(0.0..seconds)))
    }

    /// How loud each open string is, the lowest first, and their mean.
    fn open_loudness(&self) -> (Vec<f64>, f64) {
        let every: Vec<f64> =
            (0..self.open.notes.len()).map(|string| self.loudness(string, 0)).collect();
        let mean = every.iter().sum::<f64>() / every.len() as f64;
        (every, mean)
    }

    /// How far each open string is from how loud it was chosen to be beside their mean, in decibels, where one is too
    /// far.
    fn far_from_chosen(&self) -> Option<Vec<f64>> {
        let (every, mean) = self.open_loudness();
        let louder = self.open.louder;
        let apart: Vec<f64> =
            every.iter().zip(louder).map(|(own, louder)| own - mean - louder).collect();
        apart.iter().any(|apart| apart.abs() > CHOSEN_WITHIN).then_some(apart)
    }
}

/// The first Electric sound, with some of its settings.
fn electric(own: &[(&str, Data)]) -> Strings {
    Strings::new(PICKED, own, GUITAR)
}

/// A preset with some of its settings, and its open strings.
type StringsOfPreset<'a> = (&'a str, &'a [(&'a str, Data)], OpenStrings);

#[test]
fn every_open_string_of_a_guitar_and_of_a_bass_is_as_loud_beside_the_others_as_was_chosen() {
    let two_pickups = (PICKUPS, text(MIDDLE_BRIDGE));
    let five_strings = (BASS_TUNING, text(FIVE_STRING));
    let cases: &[StringsOfPreset<'_>] = &[
        (PICKED, &[], GUITAR),
        (PICKED, &[two_pickups], GUITAR),
        (BASS_FINGERSTYLE, &[], FOUR_STRING_BASS),
        (BASS_FINGERSTYLE, &[five_strings], FIVE_STRING_BASS),
    ];
    for (preset, own, open) in cases {
        let far = Strings::new(preset, own, *open).far_from_chosen();
        let what = format!("{preset} {own:?}, from its lowest string up");
        assert!(far.is_none(), "{what}: {far:?} dB from how loud each was chosen to be");
    }
}

/// The fret the lowest and the highest string are compared at.
const COMPARED_FRET: i64 = 5;
/// How much louder the lowest string of a preset is than its highest there, in decibels, 3 of them the ones chosen by
/// ear on every way of playing a bass; and how near that it is.
const LOWEST_OVER_HIGHEST: [(&str, f64); 4] =
    [(BASS_FINGERSTYLE, 2.8), (BASS_SLAPPED, 7.6), (BASS_MUTED_THUMB, 2.9), (BASS_FRETLESS, 2.6)];
const LOWEST_WITHIN: f64 = 0.5;

#[test]
fn the_low_strings_of_a_bass_are_forward_of_its_high_ones_however_it_is_played() {
    let failures: Vec<String> = LOWEST_OVER_HIGHEST
        .iter()
        .filter_map(|(preset, over)| {
            let bass = Strings::new(preset, &[], FOUR_STRING_BASS);
            let highest = BASS_STRINGS.len() - 1;
            let read = bass.loudness(0, COMPARED_FRET) - bass.loudness(highest, COMPARED_FRET);
            let is_near = (read - over).abs() <= LOWEST_WITHIN;
            (!is_near).then(|| format!("{preset}: {read:+.2} dB, not {over:+.2}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn a_note_at_a_fret_is_near_as_loud_as_the_same_note_on_an_open_string() {
    let guitar = electric(&[]);
    let mut failures = Vec::new();
    for places in SAME_NOTES {
        let every: Vec<f64> = places
            .iter()
            .map(|(string, fret)| guitar.loudness(*string, *fret) - GUITAR.louder[*string])
            .collect();
        for (place, loudness) in places.iter().zip(&every).skip(1) {
            let louder = loudness - every[0];
            if !LOUDER_AT_A_FRET.contains(&louder) {
                failures.push(format!("(string, fret) {place:?}: {louder} dB"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// Every choice of pickups, of every type, at each tone, with a pick and with fingers, soft and as hard as they start.
fn every_pickup_tone_and_touch() -> Vec<Changes> {
    let hands = [PLECTRUM, FINGERS].map(|hand| vec![(PLAYED_WITH, text(hand))]);
    [
        every_value(PICKED, PICKUP_TYPE),
        numbers(TONE, &TONES),
        hands.to_vec(),
        numbers(HARDNESS, &HARDNESSES),
    ]
    .iter()
    .fold(every_value(PICKED, PICKUPS), |changes, others| each_with_each(&changes, others))
}

#[test]
fn every_note_is_as_loud_through_every_pickup_at_every_tone_as_in_the_first_sound() {
    let places: Vec<(usize, i64)> = (0..GUITAR_STRINGS.len())
        .flat_map(|string| (0..=HIGHEST_FRET).map(move |fret| (string, fret)))
        .collect();
    let loudness = |own: &[(&str, Data)]| -> Vec<f64> {
        let guitar = electric(own);
        let one =
            |(string, fret): &(usize, i64)| guitar.loudness_over(NOTE_COUNTED, *string, *fret);
        places.iter().map(one).collect()
    };
    let first = loudness(&[]);
    let failures = map_on_threads(&every_pickup_tone_and_touch(), |own| {
        let notes = places.iter().zip(loudness(own).into_iter().zip(&first));
        let far = notes.map(|(place, (own, first))| (place, own - first));
        let far = far.filter(|(_, louder)| louder.abs() > AS_LOUD_WITHIN);
        let named = |(place, louder)| format!("{own:?}, (string, fret) {place:?}: {louder} dB");
        far.map(named).collect::<Vec<String>>()
    });
    let failures = failures.concat();
    assert!(failures.is_empty(), "{} notes: {failures:#?}", failures.len());
}

/// A Mwah, in percent, how far any note of a fretless may be from the fretted bass's there, and how far they may be in
/// the mean, in decibels.
struct FretlessLevel {
    mwah: i128,
    most: f64,
    mean: f64,
}

const FRETLESS_LEVELS: [FretlessLevel; 5] = [
    FretlessLevel { mwah: 0, most: 0.2, mean: 0.2 },
    FretlessLevel { mwah: 25, most: 1.75, mean: 0.7 },
    FretlessLevel { mwah: 35, most: 0.5, mean: 0.5 },
    FretlessLevel { mwah: 90, most: 1.75, mean: 0.7 },
    FretlessLevel { mwah: 100, most: 1.75, mean: 0.5 },
];
/// Where the fretless presets pluck, in millimeters from the bridge.
pub(crate) const FRETLESS_PLUCKED: i128 = 140;
/// The frets a fretless's notes are compared at, and how much of each counts, in seconds.
const FRETLESS_FRETS: [i64; 8] = [1, 3, 5, 7, 9, 12, 17, 22];
const NOTE_COUNTED: f64 = 0.5;

#[test]
fn a_note_of_a_fretless_is_as_loud_as_on_a_fretted_bass_at_every_mwah() {
    let plucked = || (PICK_POSITION, whole(FRETLESS_PLUCKED));
    let first = Strings::new(BASS_FINGERSTYLE, &[plucked()], FOUR_STRING_BASS);
    let places: Vec<(usize, i64)> = (0..BASS_STRINGS.len())
        .flat_map(|string| FRETLESS_FRETS.map(move |fret| (string, fret)))
        .collect();
    let loudness = |bass: &Strings| -> Vec<f64> {
        let one = |(string, fret): &(usize, i64)| bass.loudness_over(NOTE_COUNTED, *string, *fret);
        places.iter().map(one).collect()
    };
    let fretted = loudness(&first);
    let mut failures = Vec::new();
    for FretlessLevel { mwah, most, mean } in FRETLESS_LEVELS {
        let own = [plucked(), (FRETLESS, Data::Bool(true)), (MWAH, whole(mwah))];
        let fretless = loudness(&Strings::new(BASS_FINGERSTYLE, &own, FOUR_STRING_BASS));
        let apart: Vec<f64> =
            fretless.iter().zip(&fretted).map(|(own, first)| own - first).collect();
        let far = places.iter().zip(&apart).filter(|(_, apart)| apart.abs() > most);
        failures.extend(far.map(|(place, apart)| {
            format!("Mwah {mwah}, (string, fret) {place:?}: {apart:+.2} dB")
        }));
        let read = apart.iter().map(|apart| apart.abs()).sum::<f64>() / apart.len() as f64;
        if read > mean {
            failures.push(format!("Mwah {mwah}: {read:.2} dB apart in the mean"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn the_open_strings_of_the_first_electric_sound_have_one_loudness_in_the_mean() {
    let (_, mean) = electric(&[]).open_loudness();
    assert!((mean - MEAN_LOUDNESS).abs() <= MEAN_WITHIN, "{mean} LUFS");
}
