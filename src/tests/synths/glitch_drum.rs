// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch1, played as playback writes its sound: its Wave sweeps with no jump in level or spectrum and a Mod Matrix
//! route moves it, its Body goes from a steep fall at once to a long hold and a straight fall, its Roll strikes its tones
//! one after another, and a hit that steals a voice fades the stolen one out.

use llamatron_core::data::Data;
use llamatron_music_theory::constants::units::PERFECT_FIFTH;
use llamatron_synthesis::constants::spec::{self, GLITCH_DRUM, OSCILLATORS};
use llamatron_synthesis::dsp::DECIBELS_A_DECADE;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_tests::sounds::DRUMS_FROM;

use crate::synths::testing::{
    edit_turns, energy_of, energy_of_bin, engine_of, held_for, instrument, largest_difference,
    rendered, route, sound, struck, text, typed, whole, EditPlayings, PITCH, RATE, SAME_WITHIN,
    UNDER_THE_LIMITER, VELOCITY,
};

/// An Attack past the pop and barely slow, so that only the tones sound.
const PLAIN_ATTACK: i128 = 70;
const FULL: i128 = 100;
const MILLISECOND: usize = (RATE / 1000.0) as usize;
/// The key that sounds the test pitch, A2: an instrument's lowest drum key plays Glitch1's own pitch, a low G.
const LOW_G: f64 = 31.0;
const A2_KEY: f64 = PITCH + DRUMS_FROM as f64 - LOW_G;
/// How far above a first hit the second is struck, in half steps.
const FIFTH: f64 = PERFECT_FIFTH as f64;
/// The shortest Decay, in milliseconds.
const SHORTEST_DECAY: usize = 10;
/// How near a tone's start or end is read, in milliseconds.
const READ_WITHIN: usize = 1;

/// A sound of Glitch1 with settings of its own, the last of each word given, every other at its default, quiet enough
/// that the output's limiter never acts.
fn glitch1(own: &[(&str, Data)]) -> Data {
    let mut oscillators = typed(GLITCH_DRUM);
    for (name, value) in own {
        oscillators.set(name, value.clone());
    }
    sound(&[(OSCILLATORS, oscillators), (spec::VOLUME, whole(UNDER_THE_LIMITER))])
}

/// What the engine plays of a hit of a sound at a pitch, its left side, for some milliseconds.
fn hit(played: &Data, pitch: f64, milliseconds: usize) -> Vec<f32> {
    let seconds = (milliseconds * MILLISECOND) as f64 / RATE;
    let mut left = held_for(&instrument(played.clone()), pitch, seconds).0;
    left.truncate(milliseconds * MILLISECOND);
    left
}

/// One plain tone that stays full while it is measured, with settings of its own.
fn one_steady_tone(own: &[(&str, Data)]) -> Data {
    let mut steady = vec![
        (spec::MODE, text(spec::NORMAL)),
        (spec::HARMONICS, whole(0)),
        (spec::ATTACK, whole(PLAIN_ATTACK)),
        (spec::BODY, whole(FULL)),
    ];
    steady.extend(own.iter().cloned());
    glitch1(&steady)
}

/// The amplitude of each of a steady hit's first harmonics, its Wave and its Harmonics at a percent.
fn harmonics_at(wave: i128, harmonics: i128) -> Vec<f64> {
    let settled = 50;
    let measured = 150;
    let last_harmonic = 30;
    let settings = [(spec::WAVE, whole(wave)), (spec::HARMONICS, whole(harmonics))];
    let played = hit(&one_steady_tone(&settings), A2_KEY, measured);
    let samples: Vec<f64> =
        played[settled * MILLISECOND..].iter().map(|sample| f64::from(*sample)).collect();
    let fundamental = frequency_of(PITCH);
    (1..=last_harmonic)
        .map(|place| energy_of_bin(&samples, fundamental * f64::from(place)).sqrt())
        .collect()
}

/// The length of a list of amplitudes, and the length of the difference between two.
fn length(amplitudes: &[f64]) -> f64 {
    amplitudes.iter().map(|amplitude| amplitude * amplitude).sum::<f64>().sqrt()
}

fn apart(one: &[f64], other: &[f64]) -> f64 {
    let differences: Vec<f64> = one.iter().zip(other).map(|(a, b)| a - b).collect();
    length(&differences) / length(one)
}

/// The largest step of a list of sounds from each to the next, and the place of the first of the two.
fn largest_step(sweep: &[Vec<f64>], step: fn(&[f64], &[f64]) -> f64) -> (usize, f64) {
    let steps = sweep.iter().zip(&sweep[1..]).map(|(last, next)| step(last, next));
    steps.enumerate().max_by(|(_, one), (_, other)| one.total_cmp(other)).expect("a step")
}

/// How far the level of a sound stands from another's, either way, in decibels.
fn decibels_apart(one: &[f64], other: &[f64]) -> f64 {
    (DECIBELS_A_DECADE * (length(one) / length(other)).log10()).abs()
}

/// Wave moved from one end to the other a percent at a time never jumps, with one tone or with the tones a hit starts
/// with: no step moves the level by 1.75 dB, nor the harmonics by 45% of the sound, though the waves, the pulses, the bits
/// and the folds each stand far from the others.
#[test]
fn the_wave_sweeps_from_waves_to_folds_without_a_jump() {
    let (most_level_step, most_spectrum_step, least_apart) = (1.75, 0.45, 0.4);
    let (one_tone, starting_tones) = (0, 10);
    for harmonics in [one_tone, starting_tones] {
        let sweep: Vec<Vec<f64>> = (0..=FULL).map(|wave| harmonics_at(wave, harmonics)).collect();
        let (at, step) = largest_step(&sweep, decibels_apart);
        assert!(step < most_level_step, "Harmonics {harmonics}: {step:.2} dB after {at}%");
        let (at, step) = largest_step(&sweep, apart);
        assert!(step < most_spectrum_step, "Harmonics {harmonics}: {step:.2} after {at}%");
        let (waves, pulses, bits, folds) = (0, 29, 64, 100);
        let families = [waves, pulses, bits, folds];
        for (place, family) in families.iter().enumerate() {
            for other in &families[place + 1..] {
                let distance = apart(&sweep[*family], &sweep[*other]);
                assert!(distance > least_apart, "{family}% and {other}%: {distance:.2}");
            }
        }
    }
}

/// A Mod Matrix route from the velocity, all the way, plays the Wave that the gauge plays at the velocity's percent.
#[test]
fn a_mod_matrix_route_moves_the_wave() {
    let measured = 200;
    let mut routed = one_steady_tone(&[]);
    let from_velocity = route(spec::VELOCITY, spec::WAVE, FULL);
    routed.set(spec::MATRIX, Data::List(vec![from_velocity]));
    let moved_to = (VELOCITY * FULL as f64).round() as i128;
    let set = one_steady_tone(&[(spec::WAVE, whole(moved_to))]);
    let near = 1e-4;
    let (moved, chosen) = (hit(&routed, PITCH, measured), hit(&set, PITCH, measured));
    let difference = largest_difference(&moved, &chosen);
    assert!(difference < near, "{difference}");
    let still = hit(&one_steady_tone(&[]), PITCH, measured);
    assert!(largest_difference(&moved, &still) > near, "the route moves it");
}

/// The level of a playing at some milliseconds into it, over forty milliseconds about it, in decibels.
fn level_at(played: &[f32], milliseconds: usize) -> f64 {
    let around = 20;
    let window =
        &played[(milliseconds - around) * MILLISECOND..(milliseconds + around) * MILLISECOND];
    DECIBELS_A_DECADE * (energy_of(window) / window.len() as f64).sqrt().log10()
}

/// At no Body a hit falls steeply at once; at full Body it stays full for half a second and then falls straight, half as
/// loud half way through its Decay; and between them a hit has more energy the higher its Body.
#[test]
fn the_body_goes_from_a_steep_fall_at_once_to_a_long_hold_and_a_straight_fall() {
    let decay = 400;
    let past_the_fall = 1000;
    let with_body = |body: i128| {
        let settings =
            [(spec::BODY, whole(body)), (spec::DECAY, whole(decay)), (spec::FOLD, whole(0))];
        hit(&one_steady_tone(&settings), A2_KEY, past_the_fall)
    };
    let (early, half_way, held_to, half_fallen) = (30, 200, 450, 700);
    let tight = with_body(0);
    let steep = 20.0;
    let fallen = level_at(&tight, early) - level_at(&tight, half_way);
    assert!(fallen > steep, "tight, {fallen:.1} dB down half way through its Decay");
    let full = with_body(FULL);
    let near = 1.0;
    let half_as_loud = 6.0;
    let held = level_at(&full, early) - level_at(&full, held_to);
    let halved = level_at(&full, early) - level_at(&full, half_fallen);
    assert!(held.abs() < near, "full, {held:.1} dB down while it holds");
    assert!((halved - half_as_loud).abs() < near, "full, {halved:.1} dB down half way");
    let body_step = 10;
    let bodies = (0..=FULL).step_by(body_step);
    let energies: Vec<f64> = bodies.map(|body| energy_of(&with_body(body))).collect();
    assert!(energies.is_sorted_by(|less, more| less < more), "{energies:?}");
}

/// The milliseconds at which a hit's sound starts again out of silence, its first start among them, and the last at which
/// it sounds.
fn starts_and_end(played: &[f32]) -> (Vec<usize>, usize) {
    let heard = 1e-3;
    let sounds: Vec<bool> = played
        .chunks(MILLISECOND)
        .map(|chunk| chunk.iter().any(|sample| sample.abs() > heard))
        .collect();
    let starts = (0..sounds.len())
        .filter(|place| sounds[*place] && (*place == 0 || !sounds[*place - 1]))
        .collect();
    (starts, sounds.iter().rposition(|sounds| *sounds).unwrap_or(0))
}

/// Short tones with each its own place, high enough to be read by the millisecond.
fn short_tones(mode: &str, harmonics: i128, spread: i128) -> (Vec<usize>, usize) {
    let high_note = 93.0;
    let past_the_last_tone = 250;
    let played = glitch1(&[
        (spec::MODE, text(mode)),
        (spec::HARMONICS, whole(harmonics)),
        (spec::SPREAD, whole(spread)),
        (spec::ATTACK, whole(PLAIN_ATTACK)),
        (spec::DECAY, whole(SHORTEST_DECAY as i128)),
        (spec::BODY, whole(0)),
        (spec::FOLD, whole(0)),
    ]);
    starts_and_end(&hit(&played, high_note, past_the_last_tone))
}

/// Roll strikes the six tones one after another, 30 ms apart at full Spread and closer as Spread falls.
#[test]
fn roll_strikes_the_tones_one_after_another_further_apart_as_spread_rises() {
    let tones = 6;
    let (less_spread, full_gap, less_gap) = (80, 30, 20);
    for (spread, gap) in [(FULL, full_gap), (less_spread, less_gap)] {
        let (starts, _) = short_tones(spec::ROLL, FULL, spread);
        assert_eq!(starts.len(), tones, "Spread {spread}: {starts:?}");
        for (place, start) in starts.iter().enumerate() {
            assert!(start.abs_diff(place * gap) <= READ_WITHIN, "Spread {spread}: {starts:?}");
        }
    }
}

/// With no Spread, Roll strikes its last tone 20 ms after its first, 4 ms from each to the next, where Normal strikes
/// them all at once.
#[test]
fn roll_strikes_the_tones_closest_with_no_spread() {
    let last_struck = 20;
    let (_, end) = short_tones(spec::ROLL, FULL, 0);
    let ends_by = last_struck + SHORTEST_DECAY + READ_WITHIN;
    assert!((last_struck..=ends_by).contains(&end), "ends at {end} ms");
    let (starts, end) = short_tones(spec::NORMAL, FULL, FULL);
    assert_eq!(starts.len(), 1, "{starts:?}");
    assert!(end <= SHORTEST_DECAY + READ_WITHIN, "ends at {end} ms");
}

/// Only the tones that Harmonics lets sound are heard in Roll: one with none, and two, a flam, where a hit starts.
#[test]
fn harmonics_chooses_how_many_tones_roll_strikes() {
    let (starting, flam) = (10, 2);
    for (harmonics, tones) in [(0, 1), (starting, flam)] {
        let (starts, _) = short_tones(spec::ROLL, harmonics, FULL);
        assert_eq!(starts.len(), tones, "Harmonics {harmonics}: {starts:?}");
    }
}

/// What the engine plays of notes struck on one voice of a sound, each at a sample, its left side.
fn struck_at(played: &Data, notes: &[(usize, f64)], samples: usize) -> Vec<f32> {
    let mut engine = engine_of(&instrument(played.clone()));
    for (order, (sample, pitch)) in notes.iter().enumerate() {
        let mut event = struck(*pitch);
        event.sample = *sample as i64;
        event.order = order as u64;
        engine.schedule(event);
    }
    rendered(&mut engine, samples as i64).0
}

/// The sound of a hit of many plain tones in a Mode, its Wave at a percent.
fn many_tones(mode: &str, wave: i128) -> Data {
    glitch1(&[
        (spec::MODE, text(mode)),
        (spec::WAVE, whole(wave)),
        (spec::HARMONICS, whole(FULL)),
        (spec::ATTACK, whole(PLAIN_ATTACK)),
    ])
}

/// A hit on one voice, and a second a fifth above it that steals its voice partway: both played, and each alone.
struct Theft {
    stolen: Vec<f32>,
    unstolen: Vec<f32>,
    second_alone: Vec<f32>,
}

impl Theft {
    fn of(played: &Data, first: f64, at: usize) -> Theft {
        let samples = 9600;
        let second = first + FIFTH;
        Theft {
            stolen: struck_at(played, &[(0, first), (at, second)], samples),
            unstolen: struck_at(played, &[(0, first)], samples),
            second_alone: struck_at(played, &[(at, second)], samples),
        }
    }
}

const MODES: [&str; 4] = [spec::BENT, spec::METAL, spec::NORMAL, spec::ROLL];
/// A Wave among the waves, the pulses, the bits and the folds.
const WAVES: [i128; 4] = [0, 29, 64, 100];
/// The samples a voice is stolen at, an eighth of the test note's cycle apart (110 Hz at 48 kHz), so that one falls where
/// its waves stand far from 0.
const STOLEN_AT: [usize; 4] = [4800, 4855, 4910, 4965];

/// In every Mode and at each part of the Wave, a hit struck while the last still sounds turns the sound no sharper than
/// either hit alone does, where cutting the last off would click.
#[test]
fn a_hit_that_steals_a_voice_does_not_click() {
    let mut can_click = 0;
    for mode in MODES {
        for wave in WAVES {
            for edit in STOLEN_AT {
                let theft = Theft::of(&many_tones(mode, wave), PITCH, edit);
                let turns = edit_turns(&EditPlayings {
                    edited: &theft.stolen,
                    unedited: &theft.unstolen,
                    edited_alone: &theft.second_alone,
                    edit,
                });
                can_click += usize::from(turns.can_click());
                let (across, alone) = (turns.across, turns.alone);
                assert!(!turns.clicks(), "{mode}, Wave {wave}, {edit}: {across} against {alone}");
            }
        }
    }
    assert!(can_click > 0, "cutting the last hit off would click");
}

/// The hit whose voice is stolen is heard fading under the new one for 3 ms, and then no more than the output's high pass
/// rings on.
#[test]
fn a_stolen_hit_fades_out_under_the_new_one() {
    let high_note = 81.0;
    let past_its_fade = 4;
    let (fading, faded) = (MILLISECOND, past_its_fade * MILLISECOND);
    let (most_faded, least_fading) = (0.03, 0.3);
    for mode in MODES {
        for wave in WAVES {
            let at = STOLEN_AT[0];
            let theft = Theft::of(&many_tones(mode, wave), high_note, at);
            let pairs = theft.stolen.iter().zip(&theft.second_alone);
            let left: Vec<f32> = pairs.map(|(both, second)| both - second).collect();
            let share = |from: usize, to: usize| {
                energy_of(&left[from..to]) / energy_of(&theft.unstolen[from..to])
            };
            let first = share(at, at + fading);
            assert!(first > least_fading, "{mode}, Wave {wave}: {first} of it at first");
            let rest = share(at + faded, left.len());
            assert!(rest < most_faded, "{mode}, Wave {wave}: {rest} of it after its fade");
        }
    }
}

/// Of two hits struck at one moment on one voice, the lower is heard alone, as if the higher were never struck.
#[test]
fn of_two_hits_at_once_only_the_lower_is_heard() {
    let (low, high) = (PITCH, PITCH + FIFTH);
    let samples = 4800;
    let played = glitch1(&[]);
    let alone = struck_at(&played, &[(0, low)], samples);
    for notes in [[(0, low), (0, high)], [(0, high), (0, low)]] {
        let difference = largest_difference(&struck_at(&played, &notes, samples), &alone);
        assert!(difference <= SAME_WITHIN, "{notes:?}: {difference}");
    }
}
