// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A note hammered on, pulled off or let go on a string of the Guitar that sounds, beside the same note plucked, at every
//! velocity, on every string, fretted, fretless and slapped: a slur is softer than it to the ear, a note that a tapping
//! finger lets go is as strong as a tap, and none starts sharply.

use std::ops::Range;

use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::synth::note_details::{NoteMarks, NoteStyle, Techniques};

use super::guitar_balance::{BASS_STRINGS, GUITAR_STRINGS};
use super::guitar_lines::{between, decibels};
use super::guitar_plucks::{
    played, preset_named, BASS_FINGERSTYLE, BASS_FRETLESS, BASS_SLAPPED, PICKED,
};
use super::guitar_tapping::{assert_within, heard_decibels, marks_on, mean_of, peak, sample};
use super::testing::{slot_named, NoteAtSample};

/// The fretless preset that sings, as the Preset list names it.
const FRETLESS_SINGING: &str = "Bass: Fretless, singing";
/// The techniques' names, as the Keyswitch Map shows them.
const LEGATO: &str = "Legato";
const TAP: &str = "Tap";
/// The velocities the notes are played at, of 127.
const VELOCITIES: [f64; 3] = [40.0, 100.0, 127.0];
/// The frets a finger hammers from and to, and the ones it pulls off from and to.
const HAMMERED: [(i64, i64); 3] = [(5, 7), (3, 5), (7, 12)];
const PULLED_OFF: [(i64, i64); 3] = [(7, 5), (5, 3), (12, 7)];
/// How long the plucked note sounds, when the note before the slurred one starts, and how long the slurred one sounds,
/// in seconds.
const PLUCKED_LASTS: f64 = 0.3;
const BEFORE_STARTS: f64 = 0.6;
const SLURRED_LASTS: f64 = 0.2;
/// How long the note before sounds as a finger pulls off; and at the first of the times that one lands, how many times it
/// does, and how far apart they are, which find the string at other places of its swing.
const PULLED_OFF_AFTER: f64 = 0.3;
const FIRST_LANDS_AFTER: f64 = 0.25;
const LANDINGS: u32 = 8;
const LANDINGS_APART: f64 = 0.0137;
/// How long each note's loudness and its start are read, in seconds.
const LOUDNESS_READ: f64 = 0.150;
const START_READ: f64 = 0.050;

/// One slur: a preset, the string it is on and the note of that string's open pitch, the frets from and to, and the
/// velocity of its notes, of 127.
struct Slur {
    preset: &'static str,
    string: usize,
    open: i64,
    frets: (i64, i64),
    velocity: f64,
}

/// How much louder a slurred note is than the same note plucked, to the ear, and how much larger its largest sample is,
/// in decibels.
struct OverPlucked {
    louder: f64,
    larger: f64,
}

impl Slur {
    /// Every slur of some presets between pairs of frets, on every string at every velocity.
    fn every(presets: &[&'static str], frets: &[(i64, i64)]) -> Vec<Slur> {
        presets.iter().flat_map(|preset| Slur::every_of_preset(preset, frets)).collect()
    }

    /// The same of one preset.
    fn every_of_preset(preset: &'static str, frets: &[(i64, i64)]) -> Vec<Slur> {
        let strings = if preset == PICKED { GUITAR_STRINGS } else { BASS_STRINGS };
        let on_string = |(string, open): (usize, &i64)| {
            let open = *open;
            let between = |frets: &(i64, i64)| {
                let frets = *frets;
                VELOCITIES.map(|velocity| Slur { preset, string, open, frets, velocity })
            };
            frets.iter().flat_map(between).collect::<Vec<Slur>>()
        };
        strings.iter().enumerate().flat_map(on_string).collect()
    }

    /// The slur's name in a failure.
    fn name(&self) -> String {
        let Slur { preset, string, frets: (from, to), velocity, .. } = self;
        format!("{preset}, string {string}, fret {from} to {to}, velocity {velocity}")
    }

    /// The note at a fret between two times, in seconds, marked with techniques.
    fn note(&self, fret: i64, (start, end): (f64, f64), techniques: Techniques) -> NoteAtSample {
        let plain = marks_on(self.string, fret);
        NoteAtSample {
            pitch: (self.open + fret) as f64,
            marks: NoteMarks { style: NoteStyle { techniques, ..plain.style }, ..plain },
            start: sample(start),
            end: sample(end),
            velocity: self.velocity / MAX_VELOCITY,
        }
    }

    /// The slurred note, marked with a technique's name and coming so long after the note before starts, over the same
    /// note plucked on the string at rest.
    fn over_plucked(&self, guitar: &Instrument, technique: &str, after: f64) -> OverPlucked {
        let (from, to) = self.frets;
        let plain = Techniques::default();
        let slurred_at = BEFORE_STARTS + after;
        let end = slurred_at + SLURRED_LASTS;
        let marked = plain.with(slot_named(guitar, technique));
        let notes = [
            self.note(to, (0.0, PLUCKED_LASTS), plain),
            self.note(from, (BEFORE_STARTS, slurred_at), plain),
            self.note(to, (slurred_at, end), marked),
        ];
        let playing = played(guitar, &notes, sample(end));
        let loudness = |start: f64| heard_decibels(&playing, &(start..start + LOUDNESS_READ));
        let start = |start: f64| peak(between(&playing, start, start + START_READ));
        OverPlucked {
            louder: loudness(slurred_at) - loudness(0.0),
            larger: decibels(start(slurred_at), start(0.0)),
        }
    }
}

/// How much louder than its plucked note a hammered one is at each velocity, in the mean of the times it lands at and at
/// the loudest of them, and how much larger its largest sample is at the most of them, in decibels.
const HAMMERED_MEAN: Range<f64> = -16.0..0.5;
const HAMMERED_LOUDEST: Range<f64> = f64::NEG_INFINITY..4.0;
const HAMMERED_LARGEST: [f64; VELOCITIES.len()] = [6.7, 5.4, 4.4];

#[test]
fn a_hammered_note_is_softer_than_its_plucked_note_wherever_the_string_is_as_the_finger_lands() {
    let slurs = Slur::every(
        &[PICKED, BASS_FINGERSTYLE, BASS_SLAPPED, BASS_FRETLESS, FRETLESS_SINGING],
        &HAMMERED,
    );
    let read = map_on_threads(&slurs, |slur| {
        let guitar = preset_named(slur.preset);
        let after = |landing: u32| FIRST_LANDS_AFTER + f64::from(landing) * LANDINGS_APART;
        let over: Vec<OverPlucked> = (0..LANDINGS)
            .map(|landing| slur.over_plucked(&guitar, LEGATO, after(landing)))
            .collect();
        let most = |of: fn(&OverPlucked) -> f64| over.iter().map(of).fold(f64::MIN, f64::max);
        let louder: Vec<f64> = over.iter().map(|over| over.louder).collect();
        let largest_at = VELOCITIES.iter().position(|velocity| *velocity == slur.velocity);
        let largest = largest_at.map_or(0.0, |place| HAMMERED_LARGEST[place]);
        let name = slur.name();
        [
            (format!("{name}, mean, dB"), mean_of(&louder), HAMMERED_MEAN),
            (format!("{name}, loudest, dB"), most(|over| over.louder), HAMMERED_LOUDEST),
            (
                format!("{name}, largest sample, dB"),
                most(|over| over.larger),
                f64::NEG_INFINITY..largest,
            ),
        ]
    });
    assert_within(&read.concat());
}

/// How much louder than its plucked note a pulled-off one is, in decibels: on frets, on a fretless and slapped; and how
/// much larger its largest sample.
const PULLED_OFF_ON_FRETS: Range<f64> = -8.0..-0.5;
const PULLED_OFF_ON_FRETLESS: Range<f64> = -10.0..-0.5;
const PULLED_OFF_SLAPPED: Range<f64> = -15.0..-0.5;
const NO_LARGER: Range<f64> = f64::NEG_INFINITY..0.0;

/// The readings of the lower notes of a string against their plucked notes, the notes marked with a technique: how much
/// louder each is and how much larger its largest sample, each within bounds.
fn lower_notes(
    presets: &[&'static str],
    technique: &str,
    [louder, larger]: [&Range<f64>; PAIR],
) -> Vec<(String, f64, Range<f64>)> {
    let slurs = Slur::every(presets, &PULLED_OFF);
    let read = map_on_threads(&slurs, |slur| {
        let guitar = preset_named(slur.preset);
        let over = slur.over_plucked(&guitar, technique, PULLED_OFF_AFTER);
        [
            (format!("{}, dB", slur.name()), over.louder, louder.clone()),
            (format!("{}, largest sample, dB", slur.name()), over.larger, larger.clone()),
        ]
    });
    read.concat()
}

#[test]
fn a_pulled_off_note_is_softer_than_its_plucked_note_on_frets_on_a_fretless_and_slapped() {
    let pulled_off =
        |presets: &[&'static str], louder| lower_notes(presets, LEGATO, [louder, &NO_LARGER]);
    let readings = [
        pulled_off(&[PICKED, BASS_FINGERSTYLE], &PULLED_OFF_ON_FRETS),
        pulled_off(&[BASS_FRETLESS, FRETLESS_SINGING], &PULLED_OFF_ON_FRETLESS),
        pulled_off(&[BASS_SLAPPED], &PULLED_OFF_SLAPPED),
    ];
    assert_within(&readings.concat());
}

/// How much louder than its plucked note one is that a tapping finger lets go, as strong as a tap, and how much larger
/// its largest sample is, in decibels.
const LET_GO: Range<f64> = -4.5..7.6;
const LET_GO_LARGER: Range<f64> = f64::NEG_INFINITY..7.8;

#[test]
fn a_note_marked_tap_that_a_finger_lets_go_is_as_strong_as_a_tap_with_no_sharp_start() {
    let presets = [PICKED, BASS_FINGERSTYLE, BASS_FRETLESS, FRETLESS_SINGING];
    assert_within(&lower_notes(&presets, TAP, [&LET_GO, &LET_GO_LARGER]));
}
