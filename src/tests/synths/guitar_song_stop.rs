// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's ringing strings as the song that played them stops or plays out: Stop silences them and leaves a key
//! that is down, and a song that ends lets its last note ring.

use std::time::Duration;

use llamatron_document::Document;
use llamatron_math::constants::units::PAIR;
use llamatron_playback::realtime::keys::{KeyEngine, SoundingKey};
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_synthesis::synth::oscillators::guitar::constants::{PLAYED_AGAIN, STRINGS_RING};

use super::guitar_lines::{decibels, PlayedSamples};
use super::guitar_plucks::{preset_without_pick_noise_with, PICKED};
use super::guitar_steps::{set_of_notes, WrittenNote};
use super::held_keys::{lead_synth, playback_on, rendered_keys, CHANNELS};
use super::testing::{text, RATE};

/// The note the song plays, on the low E string, and the key pressed while it rings.
const LOW_G: u8 = 43;
const KEY: u8 = 57;
/// How hard both are played, and so softly that the string is silent beside the other.
const TOUCH: u8 = 100;
const SILENT_TOUCH: u8 = 1;
/// When the key goes down, before the song's note starts, so that it does not stop that note, in seconds.
const KEY_DOWN: f64 = 0.1;
const NOTE_STARTS: f64 = 0.2;
/// The time between two ticks of playback, in seconds.
const TICK: f64 = 0.010;
/// How long a level is read, in seconds.
const READ_SECONDS: f64 = 0.040;

/// A song's one note on a Guitar whose strings ring until they are played again, what is played beside it, and when the
/// song is stopped, in seconds.
#[derive(Clone, Copy)]
struct OneNoteSong {
    lasts: f64,
    note_ends: f64,
    note_touch: u8,
    key: Option<(f64, u8)>,
    stopped: Option<f64>,
}

impl OneNoteSong {
    /// What the song and the key play, for some seconds.
    fn playing(&self, seconds: f64) -> PlayedSamples {
        let OneNoteSong { lasts, note_ends, note_touch, key, stopped } = *self;
        let note =
            WrittenNote { note: LOW_G, start: NOTE_STARTS, end: note_ends, velocity: note_touch };
        let guitar = preset_without_pick_noise_with(PICKED, &[(STRINGS_RING, text(PLAYED_AGAIN))]);
        let document = Document::new(set_of_notes(&guitar, &[note], lasts), None);
        let clock = TestClock::default();
        let mut playback = playback_on(&clock);
        playback.play_from_scene(&document, 0).expect("the song plays");
        let ticks = (seconds / TICK).round() as usize;
        for tick in 0..ticks {
            let now = |at: f64| (at / TICK).round() as usize == tick;
            if let Some((_, velocity)) = key.filter(|(down, _)| now(*down)) {
                let struck = SoundingKey { note: KEY, velocity };
                playback.press_key(&document, &lead_synth(&document), struck).expect("it sounds");
            }
            if stopped.is_some_and(now) {
                playback.stop();
            }
            playback.tick(&document);
            clock.advance(Duration::from_secs_f64(TICK));
        }
        let samples = rendered_keys(playback.key_transport(KeyEngine::Song), seconds);
        PlayedSamples { samples: samples.iter().step_by(CHANNELS).copied().collect(), rate: RATE }
    }

    /// The level of the song's note at a time, the sound of all else taken away, as a power.
    fn note_level(&self, seconds: f64) -> f64 {
        let silent = OneNoteSong { note_touch: SILENT_TOUCH, ..*self };
        OneNoteSong::level_of(LOW_G, [self, &silent], seconds)
    }

    /// The level of the key's note at a time, the sound of all else taken away, as a power.
    fn key_level(&self, seconds: f64) -> f64 {
        let silent = OneNoteSong { key: self.key.map(|(down, _)| (down, SILENT_TOUCH)), ..*self };
        OneNoteSong::level_of(KEY, [self, &silent], seconds)
    }

    /// The power of a note's first partial at a time in what one song plays and another does not.
    fn level_of(note: u8, [one, without]: [&OneNoteSong; PAIR], seconds: f64) -> f64 {
        let all = seconds + READ_SECONDS;
        let alone = one.playing(all).less(&without.playing(all));
        alone.power((seconds, all), frequency_of(f64::from(note)))
    }
}

#[test]
fn stop_silences_the_songs_ringing_strings_and_leaves_a_key_that_is_down() {
    let (lasts, note_lasts, read_after) = (2.0, 0.3, 0.35);
    let (most_fallen, least_under) = (30.0, 60.0);
    let stops = NOTE_STARTS + 1.0;
    let after = stops + read_after;
    for key in [None, Some((KEY_DOWN, TOUCH))] {
        let playing_on = OneNoteSong {
            lasts,
            note_ends: NOTE_STARTS + note_lasts,
            note_touch: TOUCH,
            key,
            stopped: None,
        };
        let stopped = OneNoteSong { stopped: Some(stops), ..playing_on };
        let struck = playing_on.note_level(NOTE_STARTS + READ_SECONDS);
        let fallen = decibels(struck, playing_on.note_level(stops - READ_SECONDS));
        assert!(fallen < most_fallen, "it still rings as the song stops: {fallen} dB down");
        let under = decibels(playing_on.note_level(after), stopped.note_level(after));
        assert!(under >= least_under, "with the key {key:?} the song's note is {under} dB under");
        if key.is_some() {
            let under = decibels(playing_on.key_level(after), stopped.key_level(after));
            assert!(under.abs() <= 1.0, "the key is {under} dB under its fall");
        }
    }
}

#[test]
fn a_song_that_plays_out_lets_its_last_note_ring() {
    let (ends, lasts, its_fall) = (0.5, 2.0, 2.0);
    let last_note =
        OneNoteSong { lasts: ends, note_ends: ends, note_touch: TOUCH, key: None, stopped: None };
    let rest_after = OneNoteSong { lasts, ..last_note };
    let read = ends + 1.0;
    let under = decibels(rest_after.note_level(read), last_note.note_level(read));
    assert!(under.abs() <= its_fall, "{under} dB under its fall");
}
