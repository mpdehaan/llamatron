// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How long a string of the Guitar rings after its note ends, as Strings ring and Ring time say, played by the keys of a
//! MIDI keyboard and by a set's steps.

use std::time::Duration;

use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::Instrument;
use llamatron_playback::realtime::keys::{KeyEngine, SoundingKey};
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_synthesis::constants::spec::{OSCILLATORS, TYPE, VOLUME};
use llamatron_synthesis::dsp::testing::loudness::WeightedSound;
use llamatron_synthesis::dsp::MILLISECONDS_A_SECOND;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS_RING_TIME, NAME, NEXT_NOTE, PLAYED_AGAIN, RING_TIME, STRINGS_RING, WRITTEN,
};
use llamatron_tests_sets::instruments::built_in;
use llamatron_tests_sound::synth_playing::{sound, text, whole, RATE, UNDER_THE_LIMITER};

use crate::synths::guitar_lines::{decibels, PlayedSamples};
use crate::synths::guitar_presets::{preset_without_pick_noise_with, BASS_FINGERSTYLE, PICKED};
use crate::synths::guitar_steps::{exported, set_of_notes, WrittenNote};
use crate::synths::held_keys::{guitar_set, lead_synth, playback_on, rendered_keys, CHANNELS};

/// The notes the keys play, A2 and B2 on the G and B strings.
const A: u8 = 57;
const B: u8 = 59;
/// How hard a key is struck, and so softly that its string is silent beside the others, its note and its place the same.
const TOUCH: u8 = 100;
const SILENT_TOUCH: u8 = 1;
/// How long after a key its note starts and ends, in seconds: the time a pick rests on its string.
const PICK_RESTS: f64 = 0.008;
/// How long a stretch a string's first partial is read over, in seconds.
const READ_SECONDS: f64 = 0.02;
/// How near its own fall a string that rings is, and how far under it one is as it is read to be stopped, in decibels.
const RINGS: f64 = 2.0;
const NEARLY_STOPPED: f64 = 20.0;
/// When the first of two keys comes up, when the second goes down and when that comes up, in seconds.
const FIRST_UP: f64 = 0.42;
const NEXT_DOWN: f64 = 0.5;
const NEXT_UP: f64 = 1.2;
/// How long after the next note goes down a string that rings on is read, in seconds.
const RINGS_AFTER: f64 = 0.5;

/// A key: its note, and when it goes down and comes up, in seconds.
#[derive(Clone, Copy, Debug)]
struct TimedKey {
    note: u8,
    down: f64,
    up: f64,
    touch: u8,
}

impl TimedKey {
    /// The key struck so softly that its string is silent beside the others.
    fn silent(self) -> TimedKey {
        TimedKey { touch: SILENT_TOUCH, ..self }
    }

    /// The note of a step that starts as the key goes down and ends as it comes up.
    fn written(self) -> WrittenNote {
        let TimedKey { note, down, up, touch } = self;
        WrittenNote { note, start: down, end: up, velocity: touch }
    }
}

/// A key struck at the plain touch.
const fn key(note: u8, down: f64, up: f64) -> TimedKey {
    TimedKey { note, down, up, touch: TOUCH }
}

/// What plays some notes: the keys of a MIDI keyboard, or the steps of a set, exported, each note written to start and
/// end when its key's does.
#[derive(Clone, Copy, Debug)]
enum PlayedFrom {
    Keys,
    Steps,
}

impl PlayedFrom {
    const ALL: [PlayedFrom; 2] = [PlayedFrom::Keys, PlayedFrom::Steps];

    /// What some keys, or the steps written as they play, play on a Guitar, for some seconds.
    fn playing(self, guitar: &Instrument, keys: &[TimedKey], seconds: f64) -> PlayedSamples {
        match self {
            PlayedFrom::Keys => {
                PlayedSamples { samples: pressed_on(guitar, keys, seconds), rate: RATE }
            }
            PlayedFrom::Steps => {
                let notes: Vec<WrittenNote> = keys.iter().map(|key| key.written()).collect();
                let export = exported(&set_of_notes(guitar, &notes, seconds));
                // A key's note starts the pick's rest after it, and a step's on its time.
                let rest = (PICK_RESTS * export.rate).round() as usize;
                let samples = [vec![0.0; rest], export.samples].concat();
                PlayedSamples { samples, ..export }
            }
        }
    }
}

/// What some keys pressed and let go on a Guitar play, for some seconds.
fn pressed_on(guitar: &Instrument, keys: &[TimedKey], seconds: f64) -> Vec<f32> {
    let document = guitar_set(guitar.clone());
    let clock = TestClock::default();
    let mut playback = playback_on(&clock);
    let mut moves: Vec<(f64, u8, Option<u8>)> = keys
        .iter()
        .flat_map(|key| [(key.down, key.note, Some(key.touch)), (key.up, key.note, None)])
        .collect();
    moves.sort_by(|one, other| one.0.total_cmp(&other.0).then(one.2.cmp(&other.2)));
    for (at, note, struck) in moves {
        clock.advance(Duration::from_secs_f64((at - clock.seconds()).max(0.0)));
        match struck {
            Some(velocity) => {
                let struck = SoundingKey { note, velocity };
                playback.press_key(&document, &lead_synth(&document), struck).expect("it sounds");
            }
            None => playback.release_key(note),
        }
    }
    let samples = rendered_keys(playback.key_transport(KeyEngine::Song), seconds);
    samples.iter().step_by(CHANNELS).copied().collect()
}

/// The first Electric sound, its strings ringing as one of the words of Strings ring says.
fn electric(ring: &str) -> Instrument {
    let guitar = sound(&[(TYPE, text(NAME)), (STRINGS_RING, text(ring))]);
    built_in(sound(&[(OSCILLATORS, guitar), (VOLUME, whole(UNDER_THE_LIMITER))]))
}

/// The string of the first of some keys: how it moves, and how it would move by its own decay.
struct OneString {
    note: u8,
    played: PlayedSamples,
    ringing: PlayedSamples,
}

impl OneString {
    /// The first key's string on the first Electric sound, its strings ringing as a word of Strings ring says: what the
    /// keys play, less what they play with that key struck silently.
    fn new(ring: &str, keys: &[TimedKey], seconds: f64) -> OneString {
        let mut without = keys.to_vec();
        without[0] = keys[0].silent();
        let [played, ringing] = [ring, PLAYED_AGAIN].map(|ring| {
            let guitar = electric(ring);
            let playing = |keys: &[TimedKey]| PlayedFrom::Keys.playing(&guitar, keys, seconds);
            playing(keys).less(&playing(&without))
        });
        OneString { note: keys[0].note, played, ringing }
    }

    /// How far under its own fall its first partial is at a moment, in seconds from the start, in decibels.
    fn under_its_fall(&self, seconds: f64) -> f64 {
        let hertz = frequency_of(f64::from(self.note));
        let half = READ_SECONDS / 2.0;
        let [ringing, played]: [f64; PAIR] = [&self.ringing, &self.played]
            .map(|playing| playing.power((seconds - half, seconds + half), hertz));
        decibels(ringing, played)
    }

    /// How long after a moment its first partial is first so many decibels under its own fall, in seconds.
    fn seconds_until_under(&self, fallen: f64, from: f64) -> f64 {
        let (step, most) = (0.001, 800);
        let after = |step_number: usize| step_number as f64 * step;
        let first = (0..most).find(|number| self.under_its_fall(from + after(*number)) >= fallen);
        after(first.unwrap_or(most))
    }
}

/// A mode of the Guitar: its first preset, its Ring time, times over the whole range of it in milliseconds, the least
/// first, and its open lowest string's note.
struct RingingMode {
    first_preset: &'static str,
    ring_time: &'static str,
    times: &'static [i128],
    lowest: u8,
}

const MODES: [RingingMode; PAIR] = [
    RingingMode {
        first_preset: PICKED,
        ring_time: RING_TIME,
        times: &[150, 200, 300, 450, 530, 550, 700, 1000, 1440, 2200, 3500, LONGEST],
        lowest: 40,
    },
    RingingMode {
        first_preset: BASS_FINGERSTYLE,
        ring_time: BASS_RING_TIME,
        times: &[500, 550, 750, 1000, 1500, 1740, 1760, 2200, 3500, LONGEST],
        lowest: 28,
    },
];

/// The greatest Ring time, in milliseconds.
const LONGEST: i128 = 5000;

/// A playing as the ear hears it from both sides.
fn heard_sound(playing: &PlayedSamples) -> WeightedSound {
    let both: Vec<f64> =
        playing.samples.iter().flat_map(|sample| [f64::from(*sample); CHANNELS]).collect();
    WeightedSound::new(&both, playing.rate)
}

impl RingingMode {
    /// How long the open lowest string of the first preset is heard once its note has ended at a Ring time, in seconds:
    /// until the ear hears it 40 dB softer than just before.
    fn lowest_string_heard(&self, from: PlayedFrom, milliseconds: i128) -> f64 {
        let (up, softer, read, step, most) = (0.5, 40.0, 0.05, 0.001, 1.2);
        let ended = up + PICK_RESTS;
        let own = [(STRINGS_RING, text(NEXT_NOTE)), (self.ring_time, whole(milliseconds))];
        let guitar = preset_without_pick_noise_with(self.first_preset, &own);
        let longest = most * milliseconds as f64 / MILLISECONDS_A_SECOND;
        let seconds = ended + longest + 2.0 * read;
        let sound = heard_sound(&from.playing(&guitar, &[key(self.lowest, 0.0, up)], seconds));
        let level = |start: f64| decibels(sound.power(&(start..start + read)), 1.0);
        let before = level(ended - 2.0 * read);
        let steps = (0..(longest / step) as usize).map(|number| number as f64 * step);
        let mut later = steps.skip_while(|since| level(ended + since) > before - softer);
        later.next().unwrap_or(longest)
    }

    /// Checks that at each Ring time the open lowest string is heard for that long, within a twentieth of it.
    fn assert_rings_for_its_time(&self, from: PlayedFrom) {
        let near = 0.05;
        for milliseconds in self.times {
            let said = *milliseconds as f64 / MILLISECONDS_A_SECOND;
            let heard = self.lowest_string_heard(from, *milliseconds);
            let mode = self.first_preset;
            assert!((heard - said).abs() <= near * said, "{from:?}, {mode}: {heard} s at {said} s");
        }
    }
}

/// A string rings until it is played again, for as long as its note is written, or once no note is down for as long as
/// Ring time says, as Strings ring says.
#[test]
fn strings_ring_for_as_long_as_the_settings_say_and_then_stop() {
    let keys = [key(A, 0.0, FIRST_UP), key(B, NEXT_DOWN, NEXT_UP)];
    let string = OneString::new(PLAYED_AGAIN, &keys, NEXT_UP);
    let under = string.under_its_fall(NEXT_DOWN + RINGS_AFTER);
    assert!(under.abs() <= RINGS, "Until played again: {under} dB under");
    let (seconds, soonest, latest) = (0.8, 0.04, 0.07);
    let string = OneString::new(WRITTEN, &[key(A, 0.0, FIRST_UP)], seconds);
    let after = string.seconds_until_under(NEARLY_STOPPED, FIRST_UP + PICK_RESTS);
    assert!((soonest..=latest).contains(&after), "As long as written: {after} s");
    for from in PlayedFrom::ALL {
        for mode in MODES {
            mode.assert_rings_for_its_time(from);
        }
    }
}
