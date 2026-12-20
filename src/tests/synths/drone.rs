// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone, played as playback writes its sound: DroneGate joins notes that touch into one held note, across a pattern's
//! passes and into the next pattern, in the engine and in the WAV export alike; its Glide moves the pitch with no glide
//! steps; it is stereo; its swarm's Pull slows the beating, its Tuning places the further pairs, and more voices spread
//! its pitches, beat faster and widen it at its level and loudness.

use llamatron_backend::constants::wire::event::{ALL_OFF, NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_model::file::constants::yaml_words;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::Setlist;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::{
    CENTS_A_SEMITONE, DECIBELS_A_DECADE, MAX_VELOCITY, SEMITONES_AN_OCTAVE,
};
use llamatron_synthesis::synth::oscillators::drone::constants as drone;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_tests::loudness::integrated_loudness;
use llamatron_tests::set_text;
use llamatron_tests::sounds::{sent_spec, settings};

use crate::playing::fluidsynth_wav::exported_set;
use crate::synths::testing::{
    differs, instrument, sound, squared, text, whole, CHUNK, HELD_SECONDS, PITCH, RATE, VELOCITY,
};

/// The scenario: one note held through each pass of a pattern, the first scene playing it twice.
const SCENARIO: &str = "playing/drone_held.yml";
const TWO_PASSES: &str = "patterns: [root, root]";
const ONE_LONG_NOTE: &str = "patterns: [long_root]";
const DRONE_TYPE: &str = "type: drone";
/// Where the first scene ends and the second's note starts, in seconds.
const NEXT_PATTERN_SECONDS: f64 = 8.0;
const STEREO: usize = 2;
/// A rest short enough to join the notes either side, and one long enough to end the first, in seconds.
const TOUCHING_REST: f64 = 0.01;
const LONG_REST: f64 = 0.1;
const FIFTH: f64 = 7.0;
/// The voice the first note strikes.
const FIRST_VOICE: u64 = 1;
/// How long the level is measured over, a hundredth of a second, and how many such stretches before a change and
/// around it.
const WINDOWS_A_SECOND: f64 = 100.0;
const WINDOWS_BEFORE: usize = 20;
const WINDOWS_AROUND: usize = 10;
/// The least share of the level before a change that each stretch around it keeps.
const LEAST_SHARE: f64 = 0.75;

/// The scenario with Drone's settings written into its oscillators and the first scene's patterns as given.
fn scenario(drone_settings: &str, first_scene: &str) -> Setlist {
    let text = set_text(SCENARIO)
        .replacen(DRONE_TYPE, &format!("{DRONE_TYPE}{drone_settings}"), 1)
        .replacen(TWO_PASSES, first_scene, 1);
    Setlist::read_text(&text).expect("the scenario reads")
}

/// A scenario's WAV export: its rate, and its samples two to a frame.
fn exported(drone_settings: &str, first_scene: &str) -> (u32, Vec<f64>) {
    exported_set(&scenario(drone_settings, first_scene))
}

/// Drone's settings as the scenario's oscillators line writes them, each a word and a value.
fn written(pairs: &[(&str, &str)]) -> String {
    pairs.iter().map(|(word, value)| format!(", {word}: {value}")).collect()
}

/// A note held through a pattern's two passes exports exactly as one note held across both: the second pass strikes
/// nothing again, its oscillators, motion and envelopes going on.
#[test]
fn a_note_held_through_a_patterns_passes_plays_as_one_long_note() {
    let (_, passes) = exported("", TWO_PASSES);
    let (_, long) = exported("", ONE_LONG_NOTE);
    assert_eq!(passes.len(), long.len());
    let most_apart = passes.iter().zip(&long).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    assert!(most_apart < f64::EPSILON, "{most_apart}");
}

/// With DroneGate off, each pass strikes its note again, its motion starting over.
#[test]
fn without_drone_gate_each_pass_strikes_its_note_again() {
    let off = written(&[(drone::GATE, yaml_words::FALSE)]);
    let single =
        |samples: Vec<f64>| samples.iter().map(|sample| *sample as f32).collect::<Vec<_>>();
    let passes = single(exported(&off, TWO_PASSES).1);
    let long = single(exported(&off, ONE_LONG_NOTE).1);
    assert!(differs(&passes, &long));
}

/// Into the next pattern's note, the drone does not dip: with its motion still, every hundredth of a second around the
/// change is as loud as the drone before it, within a quarter, while its pitch glides to the new note.
#[test]
fn a_held_drone_moves_into_the_next_patterns_note_without_a_dip() {
    let still = written(&[
        (drone::SWEEP, "0"),
        (drone::PULSE_AMOUNT, "0"),
        (drone::WANDER, "0"),
        (drone::ENV_AMOUNT, "0"),
    ]);
    let (rate, samples) = exported(&still, TWO_PASSES);
    let left: Vec<f64> = samples.iter().step_by(STEREO).copied().collect();
    let rate = f64::from(rate);
    let window = (rate / WINDOWS_A_SECOND) as usize;
    let boundary = (NEXT_PATTERN_SECONDS * rate) as usize;
    let level = |from: usize| {
        let stretch = &left[from..from + window];
        (stretch.iter().map(|sample| sample * sample).sum::<f64>() / window as f64).sqrt()
    };
    let before: f64 =
        (1..=WINDOWS_BEFORE).map(|place| level(boundary - place * window)).sum::<f64>()
            / WINDOWS_BEFORE as f64;
    let first = boundary - WINDOWS_AROUND * window;
    for place in 0..2 * WINDOWS_AROUND {
        let heard = level(first + place * window);
        assert!(heard > LEAST_SHARE * before, "{place}: {heard} against {before}");
    }
}

/// A Drone instrument with its own settings as given.
fn a_drone(own: &[(&str, Data)]) -> Instrument {
    let mut oscillators = vec![(spec::TYPE, Data::text(drone::NAME))];
    oscillators.extend(own.iter().cloned());
    instrument(sound(&[(OSCILLATORS, settings(&oscillators))]))
}

/// What the engine played of an instrument given a note, then a second struck a rest after the first's end, with a stop
/// between them where asked: its left and right, and the voices sounding at the end.
struct EnginePlaying {
    left: Vec<f32>,
    right: Vec<f32>,
    sounding: Vec<(u64, f64)>,
}

/// Whether a stop falls between the two notes.
#[derive(Clone, Copy, PartialEq)]
enum Between {
    Rest,
    Stop,
}

fn engine_played(instrument: &Instrument, rest: f64, between: Between) -> EnginePlaying {
    let mut engine = engine_of(instrument);
    let held = (HELD_SECONDS * RATE) as i64;
    let second = held + (rest * RATE) as i64;
    let note = |sample: i64, kind: i64, pitch: f64| EngineEvent { sample, kind, ..struck(pitch) };
    engine.schedule(struck(PITCH));
    engine.schedule(note(held, NOTE_OFF, PITCH));
    if between == Between::Stop {
        engine.schedule(note(held, ALL_OFF, PITCH));
    }
    engine.schedule(note(second, NOTE_ON, PITCH + FIFTH));
    let (left, right) = rendered(&mut engine, second + held);
    EnginePlaying { left, right, sounding: engine.sounding() }
}

/// An engine playing an instrument as playback sends it.
fn engine_of(instrument: &Instrument) -> AudioEngine {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(instrument), RATE)));
    engine
}

/// What the engine plays of an instrument holding a note for some seconds: its left and right.
fn held_for(instrument: &Instrument, pitch: f64, seconds: f64) -> (Vec<f32>, Vec<f32>) {
    let mut engine = engine_of(instrument);
    engine.schedule(struck(pitch));
    rendered(&mut engine, (seconds * RATE) as i64)
}

/// A note struck at the start, for the engine to play.
fn struck(pitch: f64) -> EngineEvent {
    EngineEvent {
        sample: 0,
        order: 0,
        kind: NOTE_ON,
        instrument: 0,
        pitch,
        velocity: VELOCITY * MAX_VELOCITY,
        hit: None,
    }
}

/// What an engine plays up to a sample: its left and right.
fn rendered(engine: &mut AudioEngine, end: i64) -> (Vec<f32>, Vec<f32>) {
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let (mut lefts, mut rights) = (Vec::new(), Vec::new());
    let mut start = 0;
    while start < end {
        engine.render(start, &mut left, &mut right);
        lefts.extend_from_slice(&left);
        rights.extend_from_slice(&right);
        start += CHUNK as i64;
    }
    (lefts, rights)
}

/// A note starting within DroneGate's time of the last's end takes the held voice on at its own pitch.
#[test]
fn notes_that_touch_are_one_held_note() {
    let playing = engine_played(&a_drone(&[]), TOUCHING_REST, Between::Rest);
    assert_eq!(playing.sounding, vec![(FIRST_VOICE, PITCH + FIFTH)]);
}

/// A longer rest ends the held note: the next note strikes a voice of its own.
#[test]
fn a_longer_rest_ends_the_held_note() {
    let playing = engine_played(&a_drone(&[]), LONG_REST, Between::Rest);
    assert!(
        playing.sounding.iter().all(|(voice, _)| *voice != FIRST_VOICE),
        "{:?}",
        playing.sounding
    );
}

/// A stop ends the held note at once: a note right after it strikes afresh.
#[test]
fn a_stop_ends_the_held_note_at_once() {
    let playing = engine_played(&a_drone(&[]), TOUCHING_REST, Between::Stop);
    assert!(
        playing.sounding.iter().all(|(voice, _)| *voice != FIRST_VOICE),
        "{:?}",
        playing.sounding
    );
}

/// With DroneGate off, notes that touch are each struck.
#[test]
fn without_drone_gate_notes_that_touch_are_each_struck() {
    let off = a_drone(&[(drone::GATE, Data::Bool(false))]);
    let playing = engine_played(&off, TOUCHING_REST, Between::Rest);
    assert!(
        playing.sounding.iter().all(|(voice, _)| *voice != FIRST_VOICE),
        "{:?}",
        playing.sounding
    );
}

/// Glide moves the pitch to a joined note over its time, with no glide steps: a long Glide and none play the second
/// note differently.
#[test]
fn glide_moves_the_pitch_to_the_next_note_over_its_time() {
    let (none, long) = (0, 2_000);
    let joined = |glide: i128| {
        let drone = a_drone(&[(drone::GLIDE, whole(glide))]);
        engine_played(&drone, TOUCHING_REST, Between::Rest).left
    };
    assert!(differs(&joined(none), &joined(long)));
}

/// Drone is stereo: its left and right differ.
#[test]
fn a_drone_spreads_left_and_right() {
    let playing = engine_played(&a_drone(&[]), TOUCHING_REST, Between::Rest);
    assert!(differs(&playing.left, &playing.right));
}

/// The swarm's oscillators heard plainly: the motion, the wander, the howl and the dirt still, the sub off, the band
/// wide open above the notes and the low-pass open.
fn plainly(own: &[(&str, Data)]) -> Instrument {
    let mut plain = vec![
        (drone::SWEEP, whole(0)),
        (drone::PULSE_AMOUNT, whole(0)),
        (drone::WANDER, whole(0)),
        (drone::ENV_AMOUNT, whole(0)),
        (drone::HOWL, whole(0)),
        (drone::DIRT, whole(0)),
        (drone::RESO, whole(0)),
        (drone::FREQ, whole(OPEN_BAND_HERTZ)),
        (drone::SUB, text(drone::OFF)),
    ];
    plain.extend(own.iter().cloned());
    a_drone(&plain)
}

/// The swarm's settings: how many voices, and how they are tuned.
fn swarm(voices: i128, tuning: &str) -> Vec<(&'static str, Data)> {
    vec![(drone::VOICES, whole(voices)), (drone::TUNING, text(tuning))]
}

/// The swarm's fewest and most voices, a middling count, the band's frequency heard plainly, and the note the beating
/// is heard on, A above middle C.
const FEWEST_VOICES: i128 = 2;
const MIDDLE_VOICES: i128 = 4;
const MOST_VOICES: i128 = 6;
const OPEN_BAND_HERTZ: i128 = 4_000;
const BEATING_PITCH: f64 = 69.0;
/// How long a swarm is held to be measured, and the second the measuring starts, past the note's start.
const SWARM_SECONDS: f64 = 6.0;
const SETTLED_SECONDS: f64 = 1.0;
/// How much more of its octave a swarm in octaves sounds than one in unison, as a share of the note's energy, and the
/// most the level or the loudness may change, in decibels and in LU.
const LOUDER_OCTAVE: f64 = 100.0;
const MOST_LEVEL_CHANGE: f64 = 1.0;
/// How often a beating level is read, how far past its mean it must swing to count, as a share of it, and a swing's
/// two halves.
const BEAT_WINDOWS_A_SECOND: f64 = 50.0;
const BEAT_SWING: f64 = 0.1;
const TWICE: f64 = 2.0;
/// The most share of its free beating a pulled swarm keeps.
const SLOWER: f64 = 0.5;

/// The left and right summed, as a mono speaker plays them.
fn mono(left: &[f32], right: &[f32]) -> Vec<f64> {
    left.iter().zip(right).map(|(left, right)| f64::from(*left) + f64::from(*right)).collect()
}

/// The samples past the settling second.
fn settled(samples: &[f64]) -> &[f64] {
    &samples[(SETTLED_SECONDS * RATE) as usize..]
}

/// How many times a second a sound's level, read each fiftieth of a second, swings past its mean by more than a tenth
/// of it, one way and then the other: how fast it beats.
fn beats_a_second(samples: &[f64]) -> f64 {
    let window = (RATE / BEAT_WINDOWS_A_SECOND) as usize;
    let levels: Vec<f64> = samples
        .chunks_exact(window)
        .map(|stretch| {
            (stretch.iter().map(|sample| sample * sample).sum::<f64>() / window as f64).sqrt()
        })
        .collect();
    swings_a_second(&levels)
}

/// How many times a second one line of a sound beats: its level at a frequency, read each fiftieth of a second, swings
/// past its mean as `beats_a_second` counts.
fn line_beats_a_second(samples: &[f64], hertz: f64) -> f64 {
    let window = (RATE / BEAT_WINDOWS_A_SECOND) as usize;
    let levels: Vec<f64> =
        samples.chunks_exact(window).map(|stretch| energy_of_bin(stretch, hertz).sqrt()).collect();
    swings_a_second(&levels)
}

/// How many times a second levels read each fiftieth of a second swing past their mean by more than a tenth of it, one
/// way and then the other.
fn swings_a_second(levels: &[f64]) -> f64 {
    let mean = levels.iter().sum::<f64>() / levels.len() as f64;
    let (mut is_above, mut swings) = (levels[0] > mean, 0);
    for level in levels {
        let swung = if is_above {
            *level < mean * (1.0 - BEAT_SWING)
        } else {
            *level > mean * (1.0 + BEAT_SWING)
        };
        if swung {
            is_above = !is_above;
            swings += 1;
        }
    }
    swings as f64 * BEAT_WINDOWS_A_SECOND / (TWICE * levels.len() as f64)
}

/// With six voices in unison a cent apart, full Pull draws the oscillators toward each other, so that they beat at
/// most half as fast as with none.
#[test]
fn pull_slows_the_beating_of_a_swarm_in_unison() {
    let (none, full, detune) = (0, 100, 1);
    let beating = |pull: i128| {
        let mut own = swarm(MOST_VOICES, drone::UNISON);
        own.extend([
            (drone::PULL, whole(pull)),
            (drone::INTERVAL, whole(0)),
            (drone::DETUNE, whole(detune)),
            (drone::SPREAD, whole(0)),
        ]);
        let (left, right) = held_for(&plainly(&own), BEATING_PITCH, SWARM_SECONDS);
        beats_a_second(settled(&mono(&left, &right)))
    };
    let (free, pulled) = (beating(none), beating(full));
    assert!(pulled < SLOWER * free, "{pulled} against {free}");
}

/// The energy of a sound's last second at a frequency, read by one bin of a Fourier transform.
fn energy_at(samples: &[f64], hertz: f64) -> f64 {
    energy_of_bin(&samples[samples.len() - RATE as usize..], hertz)
}

/// With four voices tuned in octaves, the second pair sounds an octave above the first: Osc 1's square alone, which
/// has no octave of its own, sounds its octave strongly, as in unison it does not.
#[test]
fn a_swarm_in_octaves_sounds_its_second_pair_an_octave_up() {
    let all_osc1 = 0;
    let octave_over = |tuning: &str| {
        let mut own = swarm(MIDDLE_VOICES, tuning);
        own.push((drone::BALANCE, whole(all_osc1)));
        let (left, right) = held_for(&plainly(&own), PITCH, SWARM_SECONDS);
        let heard = mono(&left, &right);
        let octave = frequency_of(PITCH + SEMITONES_AN_OCTAVE);
        energy_at(&heard, octave) / energy_at(&heard, frequency_of(PITCH))
    };
    let (octaves, unison) = (octave_over(drone::OCTAVES), octave_over(drone::UNISON));
    assert!(octaves > LOUDER_OCTAVE * unison, "{octaves} against {unison}");
}

/// The energy of a stereo sound's sides, left minus right, against its middle, left plus right.
fn side_share(left: &[f32], right: &[f32]) -> f64 {
    let side: f64 =
        left.iter().zip(right).map(|(left, right)| squared(f64::from(*left - *right))).sum();
    side / energy_of_mono(&mono(left, right))
}

fn energy_of_mono(samples: &[f64]) -> f64 {
    samples.iter().map(|sample| squared(*sample)).sum()
}

/// Heard plainly, every count of voices past two spreads the sound wider between the speakers than two, six at least
/// twice as wide, while its mono sum keeps the level of two voices', within a decibel.
#[test]
fn more_voices_widen_the_swarm_and_its_mono_sum_keeps_its_level() {
    let heard: Vec<(f64, f64)> = (FEWEST_VOICES..=MOST_VOICES)
        .map(|voices| {
            let (left, right) =
                held_for(&plainly(&swarm(voices, drone::UNISON)), PITCH, SWARM_SECONDS);
            (side_share(&left, &right), energy_of_mono(settled(&mono(&left, &right))))
        })
        .collect();
    let (narrowest, fewest) = heard[0];
    for (wider, _) in &heard[1..] {
        assert!(*wider > narrowest, "{heard:?}");
    }
    let (widest, _) = heard[heard.len() - 1];
    assert!(widest > WIDER * narrowest, "{heard:?}");
    for (_, energy) in &heard {
        let decibels = DECIBELS_A_DECADE * (energy / fewest).sqrt().log10();
        assert!(decibels.abs() < MOST_LEVEL_CHANGE, "{decibels} dB");
    }
}

/// How far either side of a line its spread is read, and how finely, in cents; how many seconds at the end it is read
/// over; and which harmonic of Osc 1's square it is read at, the third, which no other part of the voice sounds.
const SPREAD_READ_CENTS: i32 = 60;
const SPREAD_READ_STEP: usize = 2;
const SPREAD_READ_SECONDS: f64 = 4.0;
const READ_HARMONIC: f64 = 3.0;
/// How many times wider six voices spread the line, beat and spread between the speakers than two, at the least, heard
/// plainly; at the defaults, where each side's Dirt evens what reaches it, how many times wider between the speakers;
/// and how many times more of Osc 1's octave six voices in octaves sound than in unison at the defaults.
const WIDER: f64 = 2.0;
const WIDER_THROUGH_DIRT: f64 = 1.5;
const MORE_OF_THE_OCTAVE: f64 = 10.0;

/// A line of a sound about a frequency: how wide it spreads, the standard deviation of its energy across the cents
/// either side, and that energy in all.
struct Line {
    spread_cents: f64,
    energy: f64,
}

/// The line of a sound about a frequency, read over the sound's last seconds through a raised-cosine window.
fn line_at(samples: &[f64], hertz: f64) -> Line {
    let length = (SPREAD_READ_SECONDS * RATE) as usize;
    let stretch = &samples[samples.len() - length..];
    let windowed: Vec<f64> = stretch
        .iter()
        .enumerate()
        .map(|(place, sample)| {
            let turn = std::f64::consts::TAU * place as f64 / length as f64;
            sample * (1.0 - turn.cos()) / TWICE
        })
        .collect();
    let energies: Vec<(f64, f64)> = (-SPREAD_READ_CENTS..=SPREAD_READ_CENTS)
        .step_by(SPREAD_READ_STEP)
        .map(|cents| {
            let cents = f64::from(cents);
            let read = hertz * (cents / CENTS_A_SEMITONE / SEMITONES_AN_OCTAVE).exp2();
            (cents, energy_of_bin(&windowed, read))
        })
        .collect();
    let whole: f64 = energies.iter().map(|(_, energy)| energy).sum();
    let mean = energies.iter().map(|(cents, energy)| cents * energy).sum::<f64>() / whole;
    let variance =
        energies.iter().map(|(cents, energy)| squared(cents - mean) * energy).sum::<f64>() / whole;
    Line { spread_cents: variance.sqrt(), energy: whole }
}

/// The energy of samples at one frequency, read by one bin of a Fourier transform.
fn energy_of_bin(samples: &[f64], hertz: f64) -> f64 {
    let turn = std::f64::consts::TAU * hertz / RATE;
    let (real, imaginary) =
        samples.iter().enumerate().fold((0.0, 0.0), |(real, imaginary), (place, sample)| {
            let angle = turn * place as f64;
            (real + sample * angle.cos(), imaginary + sample * angle.sin())
        });
    squared(real) + squared(imaginary)
}

/// What a swarm at its defaults but for its voices and Tuning plays of the test note held: its left and right.
fn swarm_at_its_defaults(voices: i128, tuning: &str) -> (Vec<f32>, Vec<f32>) {
    held_for(&a_drone(&swarm(voices, tuning)), PITCH, SWARM_SECONDS)
}

/// At its defaults, six voices in unison spread Osc 1's line at least twice as wide as two: Spread sets the further
/// oscillators about its pitch and drifts them further.
#[test]
fn more_voices_spread_the_swarms_pitches_wider() {
    let line = READ_HARMONIC * frequency_of(PITCH);
    let spread = |voices: i128| {
        let (left, right) = swarm_at_its_defaults(voices, drone::UNISON);
        line_at(&mono(&left, &right), line).spread_cents
    };
    let (two, six) = (spread(FEWEST_VOICES), spread(MOST_VOICES));
    assert!(six > WIDER * two, "{six} cents against {two}");
}

/// At its defaults, Osc 1's line in six voices in unison beats at least twice as fast as in two.
#[test]
fn more_voices_beat_faster() {
    let line = READ_HARMONIC * frequency_of(PITCH);
    let beating = |voices: i128| {
        let (left, right) = swarm_at_its_defaults(voices, drone::UNISON);
        line_beats_a_second(settled(&mono(&left, &right)), line)
    };
    let (two, six) = (beating(FEWEST_VOICES), beating(MOST_VOICES));
    assert!(six > WIDER * two, "{six} beats a second against {two}");
}

/// At its defaults, six voices in unison spread between the speakers at least one and a half times as wide as two.
#[test]
fn more_voices_spread_wider_between_the_speakers() {
    let width = |voices: i128| {
        let (left, right) = swarm_at_its_defaults(voices, drone::UNISON);
        side_share(&left, &right)
    };
    let (two, six) = (width(FEWEST_VOICES), width(MOST_VOICES));
    assert!(six > WIDER_THROUGH_DIRT * two, "{six} against {two}");
}

/// At its defaults, six voices in octaves sound the line of Osc 1's octave, where its second pair stands, at least ten
/// times as strongly against the note's line as six in unison do.
#[test]
fn six_voices_in_octaves_sound_unlike_six_in_unison() {
    let octave_over = |tuning: &str| {
        let (left, right) = swarm_at_its_defaults(MOST_VOICES, tuning);
        let heard = mono(&left, &right);
        let line = |pitch: f64| line_at(&heard, frequency_of(pitch)).energy;
        line(PITCH + SEMITONES_AN_OCTAVE) / line(PITCH)
    };
    let (octaves, unison) = (octave_over(drone::OCTAVES), octave_over(drone::UNISON));
    assert!(octaves > MORE_OF_THE_OCTAVE * unison, "{octaves} against {unison}");
}

/// Raising Voices from two to six changes the swarm's loudness by under 1 LU.
#[test]
fn more_voices_keep_the_swarms_loudness() {
    let loudness = |voices: i128| {
        let (left, right) = held_for(&a_drone(&swarm(voices, drone::UNISON)), PITCH, SWARM_SECONDS);
        let both: Vec<f64> = left
            .iter()
            .zip(&right)
            .flat_map(|(left, right)| [f64::from(*left), f64::from(*right)])
            .collect();
        integrated_loudness(&both, RATE)
    };
    let change = loudness(MOST_VOICES) - loudness(FEWEST_VOICES);
    assert!(change.abs() < MOST_LEVEL_CHANGE, "{change} LU");
}
