// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the hand comes to rest on the strings of the Guitar once none of its notes is down, and they die away under it,
//! the lowest heard for as long as Ring time says, as the keys of a MIDI keyboard and a set's steps play them.

use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::dsp::MILLISECONDS_A_SECOND;
use llamatron_synthesis::synth::oscillators::guitar::constants::{
    BASS_RING_TIME, NEXT_NOTE, PLAYED_AGAIN, RING_TIME, STRINGS_RING, WRITTEN,
};

use super::guitar_lines::decibels;
use super::guitar_plucks::{preset_without_noises_with, BASS_FINGERSTYLE, PICKED};
use super::guitar_presets::guitar;
use super::guitar_ringing::{
    assert_rings, chord, key, OneString, PlayedFrom, TimedKey, PICK_RESTS, READ_SECONDS,
};
use super::guitar_tapping::heard_sound;
use super::testing::{text, whole};

/// How many notes the chord of a mode has.
const CHORD_NOTES: usize = 3;

/// A mode of the Guitar: its first preset, its Ring time and a time for it in milliseconds, times over the whole range of
/// it, the least first, its open lowest string's note, two notes on strings that do not stop each other, the first on a
/// fret, and a chord, its lowest note first.
struct RingingMode {
    first_preset: &'static str,
    ring_time: &'static str,
    milliseconds: i128,
    times: &'static [i128],
    lowest: u8,
    note: u8,
    other: u8,
    chord: [u8; CHORD_NOTES],
}

const ELECTRIC: RingingMode = RingingMode {
    first_preset: PICKED,
    ring_time: RING_TIME,
    milliseconds: 510,
    times: &[150, 200, 300, 450, 530, 550, 700, 1000, 1440, 2200, 3500, LONGEST],
    lowest: 40,
    note: 52,
    other: 60,
    chord: [45, 52, 60],
};
const BASS: RingingMode = RingingMode {
    first_preset: BASS_FINGERSTYLE,
    ring_time: BASS_RING_TIME,
    milliseconds: 750,
    times: &[500, 550, 750, 1000, 1500, 1740, 1760, 2200, 3500, LONGEST],
    lowest: 28,
    note: 45,
    other: 28,
    chord: [28, 35, 43],
};
const MODES: [RingingMode; PAIR] = [ELECTRIC, BASS];

/// The greatest Ring time, in milliseconds.
const LONGEST: i128 = 5000;
/// When a key that is let go early comes up, and until when a note that nothing follows is played, in seconds.
const UP: f64 = 0.3;
const PLAYED_UNTIL: f64 = 1.4;

impl RingingMode {
    /// A preset of the mode with no noise of the hands, its strings ringing as one of the words of Strings ring says, at
    /// a Ring time.
    fn preset_ringing(&self, name: &str, ring: &str, milliseconds: i128) -> Instrument {
        let own: [(&str, Data); PAIR] =
            [(STRINGS_RING, text(ring)), (self.ring_time, whole(milliseconds))];
        preset_without_noises_with(name, &own)
    }

    /// The first preset, its strings ringing as one of the words of Strings ring says, at a Ring time.
    fn ringing(&self, ring: &str, milliseconds: i128) -> Instrument {
        self.preset_ringing(self.first_preset, ring, milliseconds)
    }

    /// A preset whose hand comes to rest, and the same one whose strings ring until they are played again.
    fn beside_its_fall(&self, name: &str) -> [Instrument; PAIR] {
        [NEXT_NOTE, PLAYED_AGAIN].map(|ring| self.preset_ringing(name, ring, self.milliseconds))
    }

    /// How long the open lowest string of the first preset is heard once its note has ended at a Ring time, in seconds:
    /// until the ear hears it 40 dB softer than just before.
    fn lowest_string_heard(&self, from: PlayedFrom, milliseconds: i128) -> f64 {
        let (up, softer, read, step, most) = (0.5, 40.0, 0.05, 0.001, 1.2);
        let ended = up + PICK_RESTS;
        let guitar = self.ringing(NEXT_NOTE, milliseconds);
        let longest = most * milliseconds as f64 / MILLISECONDS_A_SECOND;
        let seconds = ended + longest + 2.0 * read;
        let playing = from.playing(&guitar, &[key(self.lowest, 0.0, up)], seconds);
        let sound = heard_sound(&playing.samples, playing.rate);
        let level = |start: f64| decibels(sound.power(&(start..start + read)), 1.0);
        let before = level(ended - 2.0 * read);
        let steps = (0..(longest / step) as usize).map(|number| number as f64 * step);
        let mut later = steps.skip_while(|since| level(ended + since) > before - softer);
        later.next().unwrap_or(longest)
    }

    /// The string of the first of some keys on the first preset, for some seconds.
    fn first_string(&self, from: PlayedFrom, keys: &[TimedKey], seconds: f64) -> OneString {
        let guitars = self.beside_its_fall(self.first_preset);
        from.first_string_on(guitars.each_ref(), keys, seconds)
    }
}

/// Each mode, played by the keys and then by the steps of a set.
fn played_both_ways() -> Vec<(PlayedFrom, &'static RingingMode)> {
    PlayedFrom::ALL.iter().flat_map(|from| MODES.iter().map(|mode| (*from, mode))).collect()
}

/// Every preset of the Guitar, with its mode.
fn every_preset() -> Vec<(&'static str, &'static RingingMode)> {
    let names = guitar().presets.iter().map(|preset| preset.name());
    names.map(|name| (name, if name.starts_with("Bass") { &MODES[1] } else { &MODES[0] })).collect()
}

#[test]
fn the_open_lowest_string_is_heard_for_as_long_as_ring_time_says() {
    let near = 0.05;
    for (from, mode) in played_both_ways() {
        for milliseconds in mode.times {
            let said = *milliseconds as f64 / MILLISECONDS_A_SECOND;
            let heard = mode.lowest_string_heard(from, *milliseconds);
            assert!(
                (heard - said).abs() <= near * said,
                "{from:?}, {}: {heard} s heard at {said} s",
                mode.first_preset
            );
        }
    }
}

#[test]
fn a_note_that_nothing_follows_dies_away_within_a_second_on_every_preset() {
    let (soon, soon_lost, later, gone) = (0.1, 1.5, 1.0, 40.0);
    for (name, mode) in every_preset() {
        let guitars = mode.beside_its_fall(name);
        for from in PlayedFrom::ALL {
            let keys = [key(mode.note, 0.0, UP)];
            let string = from.first_string_on(guitars.each_ref(), &keys, PLAYED_UNTIL);
            assert_rings(&string, UP + soon, soon_lost, &format!("{from:?}, {name}"));
            let under = string.under_its_fall(UP + later);
            assert!(under >= gone, "{from:?}, {name}: {under} dB under after {later} s");
        }
    }
}

#[test]
fn the_highs_of_a_string_die_before_its_lows_as_the_hand_comes_to_rest() {
    let (high_partial, times_faster) = (12, 1.3);
    for (from, mode) in played_both_ways() {
        let string = mode.first_string(from, &[key(mode.note, 0.0, UP)], PLAYED_UNTIL);
        let halfway = UP + mode.milliseconds as f64 / MILLISECONDS_A_SECOND / 2.0;
        let lows = string.under_its_fall(halfway);
        let highs = string.partial_under_its_fall(high_partial, halfway);
        let what = format!("{from:?}, {}", mode.first_preset);
        assert!(highs >= times_faster * lows, "{what}: the highs {highs} dB, the lows {lows}");
    }
}

#[test]
fn a_small_gap_between_two_notes_takes_nearly_nothing_from_a_string() {
    let (gap, ends, nearly_nothing) = (0.06, 1.0, 1.0);
    let next = UP + gap;
    for (from, mode) in played_both_ways() {
        let keys = [key(mode.note, 0.0, UP), key(mode.other, next, ends)];
        let string = mode.first_string(from, &keys, ends);
        let what = format!("{from:?}, {}, before the next note", mode.first_preset);
        assert_rings(&string, next - READ_SECONDS / 2.0, nearly_nothing, &what);
    }
}

#[test]
fn a_short_chords_strings_die_away_together_the_highest_first() {
    let (up, fallen, latest) = (0.15, 40.0, 0.7);
    for mode in &MODES {
        let guitars = mode.beside_its_fall(mode.first_preset);
        let keys = chord(&mode.chord, 0.0, up);
        let dies = |place: usize| {
            let string = OneString::from_guitars(guitars.each_ref(), &keys, place, up + 1.0);
            string.seconds_until_under(fallen, up)
        };
        let after: Vec<f64> = (0..keys.len()).map(dies).collect();
        assert!(after.iter().all(|after| *after < latest), "{}: {after:?} s", mode.first_preset);
        assert!(after.is_sorted_by(|low, high| low > high), "{}: {after:?} s", mode.first_preset);
    }
}

#[test]
fn every_string_rings_on_while_a_note_is_down() {
    let (lasts, its_fall, read) = (3.0, 1.0, [0.9, 1.6, 2.8]);
    let (other_down, other_up) = (0.3, 0.6);
    for (from, mode) in played_both_ways() {
        let keys = [key(mode.note, 0.0, lasts), key(mode.other, other_down, other_up)];
        for (place, note) in [mode.note, mode.other].into_iter().enumerate() {
            // The string read is the first of the keys.
            let mut from_it = keys;
            from_it.swap(0, place);
            let string = mode.first_string(from, &from_it, lasts);
            for seconds in read {
                let what = format!("{from:?}, {}, note {note}", mode.first_preset);
                assert_rings(&string, seconds, its_fall, &what);
            }
        }
    }
}

#[test]
fn a_new_note_takes_the_hand_off_the_strings_it_does_not_stop() {
    let (up, next, ends) = (0.1, 0.25, 1.6);
    let (from_then, a_second_later, most_a_second) = (0.4, 1.4, 1.0);
    for (from, mode) in played_both_ways() {
        let keys = [key(mode.note, 0.0, up), key(mode.other, next, ends)];
        let string = mode.first_string(from, &keys, ends);
        let lost = string.under_its_fall(a_second_later) - string.under_its_fall(from_then);
        let what = format!("{from:?}, {}", mode.first_preset);
        assert!(lost.abs() <= most_a_second, "{what}: {lost} dB a second");
    }
}

#[test]
fn a_long_ring_time_leaves_a_note_that_nothing_follows_to_ring() {
    // The hand has come to rest by a hundredth of the way after half a second.
    let (later, nearly_its_fall) = (0.5, 2.0);
    for (from, mode) in played_both_ways() {
        let guitars = [NEXT_NOTE, PLAYED_AGAIN].map(|ring| mode.ringing(ring, LONGEST));
        let keys = [key(mode.note, 0.0, UP)];
        let string = from.first_string_on(guitars.each_ref(), &keys, PLAYED_UNTIL);
        let what = format!("{from:?}, {}", mode.first_preset);
        assert_rings(&string, UP + later, nearly_its_fall, &what);
    }
}

#[test]
fn ring_time_acts_only_on_strings_that_ring_until_the_next_note() {
    let seconds = 1.5;
    for (from, mode) in played_both_ways() {
        let keys = [key(mode.note, 0.0, UP)];
        let playing = |ring: &str, milliseconds: i128| {
            from.playing(&mode.ringing(ring, milliseconds), &keys, seconds).samples
        };
        for (ring, acts) in [(NEXT_NOTE, true), (PLAYED_AGAIN, false), (WRITTEN, false)] {
            let differs = playing(ring, mode.times[0]) != playing(ring, LONGEST);
            assert_eq!(differs, acts, "{from:?}, {}, {ring}", mode.first_preset);
        }
    }
}

#[test]
fn a_rest_of_a_step_leaves_a_string_and_a_rest_of_seven_steps_silences_it() {
    // A step at 120 quarter notes a minute, in seconds.
    let step = 0.125;
    let (short_rest, long_rest) = (1.0, 7.0);
    let (nearly_all, gone) = (2.0, 50.0);
    for mode in &MODES {
        let before_next = |empty_steps: f64| {
            let next = (1.0 + empty_steps) * step;
            let ends = next + step;
            let keys = [key(mode.note, 0.0, step), key(mode.other, next, ends)];
            let string = mode.first_string(PlayedFrom::Steps, &keys, ends);
            string.under_its_fall(next - READ_SECONDS / 2.0)
        };
        let (one, seven) = (before_next(short_rest), before_next(long_rest));
        assert!(one.abs() <= nearly_all, "{}: {one} dB after one step", mode.first_preset);
        assert!(seven >= gone, "{}: {seven} dB after seven steps", mode.first_preset);
    }
}
