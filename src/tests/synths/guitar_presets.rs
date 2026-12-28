// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How loud the presets of a type are, as a set exports them, each in its own register: none over the full Volume, each
//! as loud as the first or, where its notes fall faster, quieter; and how much quieter the Guitar's soft ways of playing
//! and its fretless are than its first sounds.

use std::ops::RangeInclusive;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_synthesis::constants::spec::{MODE, OSCILLATORS, TYPE};
use llamatron_synthesis::dsp::testing::loudness::{integrated_loudness, lufs, WeightedSound};
use llamatron_synthesis::dsp::testing::{decibels, loudest_of};
use llamatron_synthesis::dsp::threads::map_on_threads;
use llamatron_synthesis::synth::note_details::{LanePlace, NoteMarks, NoteStyle};
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    ALWAYS_PALM_MUTE, BASS, BASS_PLAYED_WITH, BASS_TUNING, FIVE_STRING, FRETLESS, MUTED_THUMB,
    NAME, PLAYED_WITH, SLAP, TAPPING,
};
use llamatron_synthesis::synth::oscillators::{self, OscillatorEntry};
use llamatron_synthesis::synth::presets::SoundPreset;
use llamatron_synthesis::synth::sound::settings::{FULL_VOLUME, VOLUME};
use llamatron_synthesis::synth::sound::SynthSound;
use llamatron_tests::exported_sound::exported_sound;

use super::guitar_balance::{BASS_STRINGS, FIVE_BASS_STRINGS, GUITAR_STRINGS};
use super::guitar_plucks::{played, BASS_FINGERSTYLE, BASS_MUTED_THUMB, BASS_SLAPPED, PICKED};
use super::held_keys::CHANNELS;
use super::testing::{instrument, sound, text, NoteAtSample, RATE};

/// How far a preset may play from the one it is matched to, in decibels of integrated loudness.
const MOST_APART_DECIBELS: f64 = 1.0;
/// The Guitar's tapped preset and its palm-muted one.
pub(crate) const ELECTRIC_TAPPED: &str = "Electric: Bridge two coils, tapped";
const BASS_PALM_MUTED: &str = "Bass: Plectrum palm muted";
/// The choices of Played with that play softer notes than a pick or a fingertip does.
const SOFT_HANDS: [&str; 3] = [TAPPING, SLAP, MUTED_THUMB];
/// The frets of the notes played alone, how hard, as a share of the greatest velocity, and for how long, in seconds.
const FRETS: RangeInclusive<i64> = 2..=17;
const TOUCH: f64 = 100.0 / 127.0;
const ALONE: f64 = 0.5;
/// How much softer than the first preset's the notes alone of a preset that may be quieter are at the most, how much
/// weaker than those the notes of a soft way of playing may start, and how much louder than the first Bass's a fretless
/// preset is, in decibels.
const SOFTER_ALONE: f64 = 0.5;
const WEAKER_START: f64 = 1.5;
const FRETLESS_LOUDER: RangeInclusive<f64> = -2.0..=1.0;
/// Each preset with a soft way of playing, the first of its mode, and how much quieter than that it is, in decibels.
const SOFT_SOUNDS: [(&str, &str, f64); 4] = [
    (ELECTRIC_TAPPED, PICKED, 0.6),
    (BASS_PALM_MUTED, BASS_FINGERSTYLE, 8.3),
    (BASS_SLAPPED, BASS_FINGERSTYLE, 2.1),
    (BASS_MUTED_THUMB, BASS_FINGERSTYLE, 9.6),
];

/// The Guitar's registry entry.
pub(crate) fn guitar() -> &'static OscillatorEntry {
    oscillators::REGISTRY.iter().find(|entry| entry.name == NAME).expect("the Guitar")
}

/// A setting's word in a sound's oscillators, where it has one.
fn word_of(sound: &SynthSound, setting: &str) -> Option<String> {
    sound.part(OSCILLATORS).get(setting).and_then(Data::as_str).map(str::to_string)
}

/// Whether a Guitar's sound is played in a soft way: by its Played with, or every note palm-muted.
fn is_soft(sound: &SynthSound) -> bool {
    let hand = [PLAYED_WITH, BASS_PLAYED_WITH].iter().find_map(|setting| word_of(sound, setting));
    let is_soft_hand = hand.is_some_and(|word| SOFT_HANDS.contains(&word.as_str()));
    is_soft_hand || sound.part(OSCILLATORS).get(ALWAYS_PALM_MUTE) == Some(&Data::Bool(true))
}

/// How loud a type's sound plays the tests' tune and chord, in LUFS.
fn loudness_of(entry: &OscillatorEntry, sound: &SynthSound) -> f64 {
    let (rate, samples) = exported_sound(entry, sound);
    integrated_loudness(&samples, rate)
}

/// How loud a preset of the Guitar plays them, in LUFS.
fn loudness_named(name: &str) -> f64 {
    let preset = guitar().presets.iter().find(|preset| preset.name() == name);
    loudness_of(guitar(), &preset.expect("the preset").sound())
}

/// The notes of a Guitar's sound, each played alone on every string, as their mean: how strongly they start, by their
/// largest samples, in decibels of full scale, and how loud their first half second is, in LUFS.
struct NotesAlone {
    start: f64,
    loudness: f64,
}

/// The notes of a Guitar's sound, each played alone.
fn notes_alone(sound: &SynthSound) -> NotesAlone {
    let is_bass = word_of(sound, MODE).as_deref() == Some(BASS);
    let has_five = word_of(sound, BASS_TUNING).as_deref() == Some(FIVE_STRING);
    let strings = match (is_bass, has_five) {
        (false, _) => GUITAR_STRINGS,
        (true, false) => BASS_STRINGS,
        (true, true) => FIVE_BASS_STRINGS,
    };
    let guitar = instrument(sound.to_data());
    let end = (ALONE * RATE) as usize;
    let read = |(lane, fret): (usize, i64)| {
        let style = NoteStyle { place: Some(LanePlace::new(lane, fret)), ..NoteStyle::NONE };
        let marks = NoteMarks { style, ..NoteMarks::default() };
        let pitch = (strings[lane] + fret) as f64;
        let note = NoteAtSample { pitch, marks, start: 0, end, velocity: TOUCH };
        let playing: Vec<f64> = played(&guitar, &[note], end).into_iter().map(f64::from).collect();
        let both: Vec<f64> = playing.iter().flat_map(|sample| [*sample; CHANNELS]).collect();
        let loudness = lufs(WeightedSound::new(&both, RATE).power(&(0.0..ALONE)));
        (decibels(loudest_of(&playing)), loudness)
    };
    let places = (0..strings.len()).flat_map(|lane| FRETS.map(move |fret| (lane, fret)));
    let (starts, loudness): (Vec<f64>, Vec<f64>) = places.map(read).unzip();
    let mean = |read: Vec<f64>| read.iter().sum::<f64>() / read.len() as f64;
    NotesAlone { start: mean(starts), loudness: mean(loudness) }
}

/// Whether a Guitar's sound may be quieter on a tune than the first of its mode: its notes alone are as loud over their
/// first half second and fall faster, or it is a soft way of playing whose notes start about as strongly.
fn may_be_quieter(sound: &SynthSound, first: &SynthSound) -> bool {
    let (own, first) = (notes_alone(sound), notes_alone(first));
    let is_as_loud = own.loudness >= first.loudness - SOFTER_ALONE;
    is_as_loud || (is_soft(sound) && own.start >= first.start - WEAKER_START)
}

/// What is wrong with how loud a type's presets are, from whether a sound of the type may be quieter than another: one
/// over the full Volume, one louder than the first of its heading or its mode, one quieter that may not be, and a first
/// that is not as loud as a sound that names only the type.
fn level_problems(
    entry: &'static OscillatorEntry,
    may_be_quieter: impl Fn(&SynthSound, &SynthSound) -> bool,
) -> Vec<String> {
    let sounds: Vec<SynthSound> = entry.presets.iter().map(SoundPreset::sound).collect();
    let loudness = map_on_threads(&sounds, |sound| loudness_of(entry, sound));
    let mut problems = Vec::new();
    for (place, sound) in sounds.iter().enumerate() {
        let name = entry.presets[place].name();
        let volume = sound.get(&VOLUME);
        if volume > FULL_VOLUME {
            problems.push(format!("{name}: Volume {volume}"));
        }
        let mode = word_of(sound, MODE);
        let first = sounds.iter().position(|each| word_of(each, MODE) == mode).unwrap_or_default();
        let apart = loudness[place] - loudness[first];
        let is_too_quiet =
            || apart < -MOST_APART_DECIBELS && !may_be_quieter(sound, &sounds[first]);
        if apart > MOST_APART_DECIBELS || is_too_quiet() {
            problems.push(format!("{name}: {apart:+.2} dB from {}", entry.presets[first].name()));
        }
    }
    let plain = SynthSound::from_data(&sound(&[(OSCILLATORS, sound(&[(TYPE, text(entry.name))]))]));
    let apart = loudness_of(entry, &plain) - loudness[0];
    if apart.abs() > MOST_APART_DECIBELS {
        problems.push(format!("a sound that names only the type: {apart:+.2} dB from the first"));
    }
    problems
}

#[test]
fn each_guitar_preset_is_as_loud_as_the_first_of_its_mode_unless_its_notes_fall_faster() {
    let problems = level_problems(guitar(), may_be_quieter);
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn each_fretless_preset_is_a_little_quieter_than_the_first_bass_as_its_notes_fall_faster() {
    let is_fretless =
        |sound: &SynthSound| sound.part(OSCILLATORS).get(FRETLESS) == Some(&Data::Bool(true));
    let first = loudness_named(BASS_FINGERSTYLE);
    let fretless: Vec<&SoundPreset> =
        guitar().presets.iter().filter(|preset| is_fretless(&preset.sound())).collect();
    assert!(!fretless.is_empty());
    for preset in fretless {
        let louder = loudness_named(preset.name()) - first;
        assert!(FRETLESS_LOUDER.contains(&louder), "{}: {louder:+.2} dB", preset.name());
    }
}

#[test]
fn each_soft_way_of_playing_is_quieter_than_the_first_of_its_mode_by_what_the_hand_takes() {
    let soft: Vec<&SoundPreset> =
        guitar().presets.iter().filter(|preset| is_soft(&preset.sound())).collect();
    let named: Vec<&str> = soft.iter().map(|preset| preset.name()).collect();
    assert_eq!(named, SOFT_SOUNDS.map(|(name, _, _)| name));
    let mut failures = Vec::new();
    for (name, first, quieter) in SOFT_SOUNDS {
        let read = loudness_named(first) - loudness_named(name);
        if (read - quieter).abs() > MOST_APART_DECIBELS {
            failures.push(format!("{name}: {read:.2} dB quieter, not {quieter}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
