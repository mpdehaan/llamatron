// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A string of the Guitar played again while it sounds, as a clip plays it: the hand lands on the string before the
//! note and damps the note before, the string is let go on the note's own time, the new note is as loud as on a silent
//! string, and neither the landing nor the letting go clicks.

use llamatron_core::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{OSCILLATORS, VOLUME};
use llamatron_synthesis::dsp::testing::sharpest_corner;
use llamatron_synthesis::dsp::{Biquad, BUTTERWORTH_Q};
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks, NoteStyle, Techniques};
use llamatron_synthesis::synth::oscillators::guitar::constants::{FINGER_NOISE, NAME, PICK_NOISE};
use llamatron_synthesis::synth::oscillators::{frequency_of, presets};

use crate::synths::guitar_lines::{decibels, line_note, placed_line, LineNote};
use crate::synths::testing::{
    energy_of, engine_of, instrument, largest_difference, rendered, schedule_notes, slot_named,
    whole, NoteAtSample, RATE, UNDER_THE_LIMITER,
};

/// The presets that play with a pick, a fingertip, a tapping finger, a muted thumb and a slapping hand, and a fretless,
/// as the Preset list names them.
pub(crate) const PICKED: &str = "Electric: Neck single coil";
pub(crate) const FINGERSTYLE: &str = "Electric: Neck single coil, fingerstyle";
pub(crate) const TAPPED: &str = "Electric: Bridge two coils, tapped";
const BASS_PICKED: &str = "Bass: Plectrum";
pub(crate) const BASS_FINGERSTYLE: &str = "Bass: Round wound fingerstyle";
pub(crate) const BASS_MUTED_THUMB: &str = "Bass: Muted thumb";
pub(crate) const BASS_SLAPPED: &str = "Bass: Slap";
pub(crate) const BASS_FRETLESS: &str = "Bass: Fretless";
/// The names of the techniques, as the Keyswitch Map shows them.
const POP: &str = "Pop";
const LEGATO: &str = "Legato";
/// How long a pick and a fingertip rest on a string before they let it go, in samples: 8 ms and 10 ms.
const PICK_RESTS: usize = 384;
const FINGERTIP_RESTS: usize = 480;
/// How hard the notes are struck, from 0 to 1, a harder touch, and one too soft to hear.
const UNHEARD_TOUCH: f64 = 1e-9;
const TOUCH: f64 = 0.6;
const HARDER_TOUCH: f64 = 0.8;
/// How long the first note sounds before the second, in samples: a half second, and 100 ms, after which a muted note is
/// still loud; and how long the second is played: 300 ms.
const FIRST_LASTS: usize = 24_000;
const FIRST_IS_LOUD: usize = 4_800;
const SECOND_LASTS: usize = 14_400;
/// The places in the first note's cycle the second is tried at.
const CYCLE_PLACES: usize = 8;
/// How long a new note's level is read, and how long its highs are, in samples: 200 ms and 30 ms; and from where up
/// those are, in hertz.
const LEVEL_READ: usize = 9_600;
const HIGHS_READ: usize = 1_440;
const HIGHS_FROM: f64 = 500.0;
/// How much quieter, darker and louder a note on a sounding string may be than on a silent one, in decibels, wherever in
/// its cycle the string is: louder on a bass, whose long strings a hand damps less in the time it rests.
const MOST_QUIETER: f64 = 2.0;
const MOST_DARKER: f64 = 2.5;
const MOST_LOUDER: f64 = 4.0;
const BASS_MOST_LOUDER: f64 = 5.0;
/// How long the sound before a corner is read, in samples: 20 ms; how much sharper a corner may be, in decibels; and
/// how many samples about a moment its corner is read in.
const CORNERS_READ: usize = 960;
const SHARPER_DECIBELS: f64 = 2.0;
const ABOUT_A_MOMENT: usize = 2;
/// How long a string let go is compared, in samples: 2 ms; and how near a string at rest's it is, as a share of its
/// loudest sample.
const LET_GO_READ: usize = 96;
const SAME_LET_GO: f32 = 0.04;

/// One way of playing a string; how long its hand rests on it and how long the note before has sounded, in samples; and
/// how much louder the note may be than on a silent string, in decibels.
#[derive(Clone, Copy, Debug)]
struct PluckedString {
    preset: &'static str,
    technique: Option<&'static str>,
    pitch: f64,
    rests: usize,
    first_lasts: usize,
    most_louder: f64,
}

/// A row of the table: a preset's plain note.
const fn plain(preset: &'static str, pitch: f64, rests: usize) -> PluckedString {
    PluckedString {
        preset,
        technique: None,
        pitch,
        rests,
        first_lasts: FIRST_LASTS,
        most_louder: MOST_LOUDER,
    }
}

/// A row of the table: a bass preset's plain note.
const fn bass(preset: &'static str, pitch: f64, rests: usize) -> PluckedString {
    PluckedString { most_louder: BASS_MOST_LOUDER, ..plain(preset, pitch, rests) }
}

/// A row of the table: a bass's popped note.
const fn popped(pitch: f64) -> PluckedString {
    PluckedString { technique: Some(POP), ..bass(BASS_FINGERSTYLE, pitch, FINGERTIP_RESTS) }
}

/// A row of the table: a muted thumb's note soon after the one before, which is still loud.
const fn muted_soon(pitch: f64) -> PluckedString {
    PluckedString { first_lasts: FIRST_IS_LOUD, ..bass(BASS_MUTED_THUMB, pitch, FINGERTIP_RESTS) }
}

/// Every hand that rests on a string before it plucks it, low and high.
const PLUCKED: [PluckedString; 16] = [
    plain(PICKED, 45.0, PICK_RESTS),
    plain(PICKED, 57.0, PICK_RESTS),
    plain(PICKED, 72.0, PICK_RESTS),
    plain(FINGERSTYLE, 45.0, FINGERTIP_RESTS),
    plain(FINGERSTYLE, 57.0, FINGERTIP_RESTS),
    plain(FINGERSTYLE, 72.0, FINGERTIP_RESTS),
    bass(BASS_PICKED, 28.0, PICK_RESTS),
    bass(BASS_PICKED, 40.0, PICK_RESTS),
    bass(BASS_FINGERSTYLE, 28.0, FINGERTIP_RESTS),
    bass(BASS_FINGERSTYLE, 40.0, FINGERTIP_RESTS),
    bass(BASS_MUTED_THUMB, 28.0, FINGERTIP_RESTS),
    bass(BASS_MUTED_THUMB, 40.0, FINGERTIP_RESTS),
    muted_soon(28.0),
    muted_soon(40.0),
    popped(28.0),
    popped(40.0),
];

/// The sound of the Guitar's preset of a name at its own Volume, some of its oscillators' settings set.
pub(crate) fn preset_sound(name: &str, own: &[(&str, Data)]) -> Data {
    let preset = presets(NAME).iter().find(|preset| preset.name() == name);
    let mut sound: Data = preset.expect("the preset").to_data();
    let mut oscillators = sound.get(OSCILLATORS).expect("its oscillators").clone();
    for (key, value) in own {
        oscillators.set(key, value.clone());
    }
    sound.set(OSCILLATORS, oscillators);
    sound
}

/// The Guitar's preset of a name, some of its oscillators' settings set, quiet enough that the output's limiter never
/// acts.
pub(crate) fn preset_with(name: &str, own: &[(&str, Data)]) -> Instrument {
    let mut sound = preset_sound(name, own);
    sound.set(VOLUME, whole(UNDER_THE_LIMITER));
    instrument(sound)
}

/// The Guitar's preset of a name as it is.
pub(crate) fn preset_named(name: &str) -> Instrument {
    preset_with(name, &[])
}

/// The Guitar's preset of a name with no noise of the hands, so that a string at rest sounds from its note on.
pub(crate) fn preset_without_noises(name: &str) -> Instrument {
    preset_without_noises_with(name, &[])
}

/// The Guitar's preset of a name with no noise of the hands and settings of its own.
pub(crate) fn preset_without_noises_with(name: &str, own: &[(&str, Data)]) -> Instrument {
    let silent = [(PICK_NOISE, whole(0)), (FINGER_NOISE, whole(0))];
    preset_with(name, &[&silent[..], own].concat())
}

/// What an instrument plays of some notes, up to a sample.
pub(crate) fn played(guitar: &Instrument, notes: &[NoteAtSample], end: usize) -> Vec<f32> {
    let mut engine = engine_of(guitar);
    schedule_notes(&mut engine, notes);
    rendered(&mut engine, end as i64).0
}

/// A string's note and the same string played again as it ends: each note, the second's sample, and the instrument.
struct StringPlayedAgain {
    guitar: Instrument,
    first: NoteAtSample,
    second: NoteAtSample,
}

impl StringPlayedAgain {
    /// The two notes of a way of playing, the second marked with its techniques and starting an eighth of the pitch's
    /// cycle later for each place.
    fn new(string: PluckedString, place: usize) -> StringPlayedAgain {
        let guitar = preset_without_noises(string.preset);
        let slot = string.technique.map(|name| slot_named(&guitar, name));
        let techniques =
            slot.map_or(Techniques::default(), |slot| Techniques::default().with(slot));
        let PluckedString { pitch, first_lasts, .. } = string;
        let (first_ends, second_ends) = (4, 8);
        let line = [
            line_note(pitch, 0, first_ends),
            LineNote { techniques, ..line_note(pitch, first_ends, second_ends) },
        ];
        let marks = placed_line(&guitar, &line);
        let lane = |index: usize| marks[index].style.place.map(|place| place.lane());
        assert_eq!(lane(0), lane(1), "both notes are on one string");
        let cycle = RATE / frequency_of(pitch);
        let start = first_lasts + (cycle * place as f64 / CYCLE_PLACES as f64) as usize;
        let note = |index: usize, start: usize, end: usize| NoteAtSample {
            pitch,
            marks: marks[index],
            start,
            end,
            velocity: TOUCH,
        };
        StringPlayedAgain {
            first: note(0, 0, start),
            second: note(1, start, start + SECOND_LASTS),
            guitar,
        }
    }

    /// The sample the second note starts at.
    fn start(&self) -> usize {
        self.second.start
    }

    /// The sample the playing ends at.
    fn end(&self) -> usize {
        self.second.end
    }

    /// What the two notes play.
    fn both(&self) -> Vec<f32> {
        played(&self.guitar, &[self.first, self.second], self.end())
    }

    /// What the first note plays with no second.
    fn first_alone(&self) -> Vec<f32> {
        played(&self.guitar, &[self.first], self.end())
    }

    /// What the second note plays on a string at rest, the first played too softly to hear on another string, so that
    /// the second is the instrument's second stroke here too and differs from others as that stroke does.
    fn second_alone(&self) -> Vec<f32> {
        let NoteAtSample { marks, .. } = self.first;
        let lane = marks.style.place.map_or(0, |place| place.lane());
        let place = Some(LanePlace::new(if lane == 0 { 1 } else { 0 }, 0));
        let marks = NoteMarks { style: NoteStyle { place, ..marks.style }, ..marks };
        let unheard = NoteAtSample { marks, velocity: UNHEARD_TOUCH, ..self.first };
        played(&self.guitar, &[unheard, self.second], self.end())
    }
}

/// Every way of playing at every place in the first note's cycle.
fn every_pluck() -> impl Iterator<Item = (PluckedString, StringPlayedAgain)> {
    PLUCKED.into_iter().flat_map(|string| {
        (0..CYCLE_PLACES).map(move |place| (string, StringPlayedAgain::new(string, place)))
    })
}

/// The energy of samples above HIGHS_FROM, by a high-pass that has settled over the samples before them.
fn highs_of(playing: &[f32], from: usize, count: usize) -> f64 {
    let mut filter = Biquad::high_pass(HIGHS_FROM, BUTTERWORTH_Q, RATE);
    let highs: Vec<f32> = playing[..from + count]
        .iter()
        .map(|sample| filter.process(f64::from(*sample)) as f32)
        .collect();
    energy_of(&highs[from..])
}

#[test]
fn a_string_played_again_is_as_loud_as_a_silent_one() {
    let mut failures = Vec::new();
    for (string, pluck) in every_pluck() {
        let (both, alone, start) = (pluck.both(), pluck.second_alone(), pluck.start());
        let level = |playing: &[f32]| energy_of(&playing[start..start + LEVEL_READ]);
        let louder = decibels(level(&both), level(&alone));
        let highs = |playing: &[f32]| highs_of(playing, start, HIGHS_READ);
        let brighter = decibels(highs(&both), highs(&alone));
        if !(-MOST_QUIETER..=string.most_louder).contains(&louder) || brighter < -MOST_DARKER {
            failures.push((string, start, louder, brighter));
        }
    }
    assert!(failures.is_empty(), "each louder by, its highs louder by: {failures:#?}");
}

/// How much darker a note on a sounding string may be than on a silent one, in the mean of the places in the cycle of the
/// note before, in decibels.
const MOST_DARKER_IN_THE_MEAN: f64 = 0.5;

#[test]
fn a_string_played_again_is_as_bright_as_a_silent_one_in_the_mean() {
    let mut failures = Vec::new();
    for string in PLUCKED {
        let brighter = |place: usize| {
            let pluck = StringPlayedAgain::new(string, place);
            let highs = |playing: &[f32]| highs_of(playing, pluck.start(), HIGHS_READ);
            decibels(highs(&pluck.both()), highs(&pluck.second_alone()))
        };
        let mean = (0..CYCLE_PLACES).map(brighter).sum::<f64>() / CYCLE_PLACES as f64;
        if mean < -MOST_DARKER_IN_THE_MEAN {
            failures.push((string, mean));
        }
    }
    assert!(failures.is_empty(), "each its highs louder by: {failures:#?}");
}

#[test]
fn the_hand_is_heard_on_the_note_before_from_its_landing_and_no_sooner() {
    for (string, pluck) in every_pluck() {
        let (both, first, start) = (pluck.both(), pluck.first_alone(), pluck.start());
        let landing = start - string.rests;
        assert_eq!(both[..landing], first[..landing], "{string:?} at {start}: before the landing");
        assert_ne!(both[landing..start], first[landing..start], "{string:?} at {start}: after it");
    }
}

#[test]
fn a_string_played_again_is_let_go_at_the_notes_own_sample() {
    for (string, pluck) in every_pluck() {
        let start = pluck.start();
        let harder = StringPlayedAgain {
            second: NoteAtSample { velocity: HARDER_TOUCH, ..pluck.second },
            guitar: preset_without_noises(string.preset),
            ..pluck
        };
        // The old note and the hand are the same under either touch, so what is left of the two playings is the new
        // note's alone.
        let left_of = |hard: Vec<f32>, soft: Vec<f32>| -> Vec<f32> {
            hard.iter().zip(&soft).map(|(hard, soft)| hard - soft).collect()
        };
        let again = left_of(harder.both(), pluck.both());
        let alone = left_of(harder.second_alone(), pluck.second_alone());
        for playing in [&again, &alone] {
            let first_heard = playing.iter().position(|sample| *sample != 0.0);
            assert_eq!(first_heard, Some(start), "{string:?}");
        }
        let let_go = start..start + LET_GO_READ;
        let apart = largest_difference(&again[let_go.clone()], &alone[let_go.clone()]);
        let loudest = largest_difference(&alone[let_go], &[0.0; LET_GO_READ]);
        assert!(apart <= loudest * SAME_LET_GO, "{string:?} at {start}: {apart} of {loudest}");
    }
}

#[test]
fn neither_the_landing_nor_the_letting_go_clicks() {
    let mut failures = Vec::new();
    for (string, pluck) in every_pluck() {
        let (both, alone, start) = (pluck.both(), pluck.second_alone(), pluck.start());
        let landing = start - string.rests;
        let before = sharpest_corner(&both[landing - CORNERS_READ..landing]);
        let own = before.max(sharpest_corner(&alone[start - ABOUT_A_MOMENT..]));
        for moment in [landing, start] {
            let about = sharpest_corner(&both[moment - ABOUT_A_MOMENT..moment + ABOUT_A_MOMENT]);
            let sharper = decibels(about * about, own * own);
            if sharper > SHARPER_DECIBELS {
                failures.push((string, moment, sharper));
            }
        }
    }
    assert!(failures.is_empty(), "each sharper by: {failures:#?}");
}

#[test]
fn a_note_on_a_string_at_rest_starts_on_its_time() {
    for string in PLUCKED {
        let pluck = StringPlayedAgain::new(string, 0);
        let at_once = NoteAtSample { start: 0, end: SECOND_LASTS, ..pluck.second };
        let first = played(&pluck.guitar, &[at_once], SECOND_LASTS);
        assert!(first.first().is_some_and(|sample| *sample != 0.0), "{string:?} at the start");
        let later = played(&pluck.guitar, &[pluck.second], pluck.end());
        assert_eq!(later[pluck.start()..pluck.end()], first[..SECOND_LASTS], "{string:?} later");
        assert!(later[..pluck.start()].iter().all(|sample| *sample == 0.0), "{string:?} later");
    }
}

#[test]
fn a_slurred_and_a_slid_note_have_no_hand_on_the_string_before_them() {
    let pitch = 57.0;
    for (technique, slid) in [(Some(LEGATO), false), (None, true)] {
        let string = PluckedString { technique, ..plain(PICKED, pitch, 0) };
        let mut pluck = StringPlayedAgain::new(string, 0);
        let marks = pluck.second.marks;
        pluck.second.marks = NoteMarks { style: NoteStyle { slid, ..marks.style }, ..marks };
        let (both, first, start) = (pluck.both(), pluck.first_alone(), pluck.start());
        assert_eq!(both[..start], first[..start], "{string:?}, slid {slid}");
    }
}
