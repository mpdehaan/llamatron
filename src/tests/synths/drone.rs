// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's note and its oscillators, played as playback writes its sound: notes that touch are one held note, across a
//! pattern's passes and into the next pattern, in the engine and in the WAV export alike; its Glide moves the pitch with
//! no glide steps; it is stereo; its swarm's Pull slows the beating, its Tuning places the further pairs, and more voices
//! spread its pitches, beat faster and widen it at its level and loudness; and each of the oscillators' Shape, Tangle and
//! Lean, Dirt, Band, Spacing, Rasp and Sub changes its harmonics as it says.

use llamatron_backend::constants::wire::event::{ALL_OFF, NOTE_OFF, NOTE_ON};
use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::Setlist;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::testing::loudness::integrated_loudness;
use llamatron_synthesis::dsp::{CENTS_A_SEMITONE, DECIBELS_A_DECADE, SEMITONES_AN_OCTAVE};
use llamatron_synthesis::synth::oscillators::drone::constants as drone;
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_tests::sounds::settings;
use llamatron_tests::{set_text, with_replaced};

use crate::playing::fluidsynth_wav::exported_set;
use crate::synths::testing::{
    differs, energy_of_bin, engine_of, held_for, instrument, mono, rendered, sound, squared,
    struck, text, whole, HELD_SECONDS, PITCH, RATE,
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
    let drone = format!("{DRONE_TYPE}{drone_settings}");
    let replacements = [(DRONE_TYPE, drone.as_str()), (TWO_PASSES, first_scene)];
    let text = with_replaced(set_text(SCENARIO), &replacements);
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

/// Into the next pattern's note, the drone does not dip: with its motion still, every hundredth of a second around the
/// change is as loud as the quietest hundredth of the drone before it, within a quarter, while its pitch glides to the
/// new note.
#[test]
fn a_held_drone_moves_into_the_next_patterns_note_without_a_dip() {
    let still = written(&[
        (drone::SWEEP, "0"),
        (drone::PULSE_AMOUNT, "0"),
        (drone::DRIFT, "0"),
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
    // The swarm's voices beat, so that a hundredth of a second of the held drone is as quiet as its quietest stretch
    // before the change, never its average.
    let before =
        (1..=WINDOWS_BEFORE).map(|place| level(boundary - place * window)).fold(f64::MAX, f64::min);
    let first = boundary - WINDOWS_AROUND * window;
    for place in 0..2 * WINDOWS_AROUND {
        let heard = level(first + place * window);
        assert!(heard > LEAST_SHARE * before, "{place}: {heard} against {before}");
    }
}

/// A Drone instrument with its own settings as given.
pub(super) fn a_drone(own: &[(&str, Data)]) -> Instrument {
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

/// A note starting within a short time of the last's end takes the held voice on at its own pitch.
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

/// Drone's settings that keep it still: the motion, the drift, the howl, Rasp and the sub at none, the low-pass open.
fn still() -> Vec<(&'static str, Data)> {
    vec![
        (drone::SWEEP, whole(0)),
        (drone::PULSE_AMOUNT, whole(0)),
        (drone::DRIFT, whole(0)),
        (drone::ENV_AMOUNT, whole(0)),
        (drone::HOWL, whole(0)),
        (drone::RASP, whole(0)),
        (drone::SUB, whole(0)),
    ]
}

/// The swarm's oscillators heard plainly: still, the dirt smooth and at none, the band clean and wide open above the
/// notes.
fn plainly(own: &[(&str, Data)]) -> Instrument {
    let mut plain = still();
    plain.extend([
        (drone::DIRT_TYPE, text(drone::SMOOTH)),
        (drone::DIRT, whole(0)),
        (drone::BAND, text(drone::CLEAN)),
        (drone::RESO, whole(0)),
        (drone::FREQ, whole(OPEN_BAND_HERTZ)),
    ]);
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

/// What a swarm at its defaults but for its voices and Tuning plays of the test note held, with what widens and beats
/// every line alike however many voices play left out: Rasp and the pulses at none, and the band clean, since Growl's own
/// mixing of the oscillators' harmonics beats on every line. Its left and right.
fn swarm_at_its_defaults(voices: i128, tuning: &str) -> (Vec<f32>, Vec<f32>) {
    let mut own = swarm(voices, tuning);
    own.extend([
        (drone::RASP, whole(0)),
        (drone::PULSE_AMOUNT, whole(0)),
        (drone::BAND, text(drone::CLEAN)),
    ]);
    held_for(&a_drone(&own), PITCH, SWARM_SECONDS)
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

/// How long a gritty sound is held to be measured, in seconds, and the note it is held on, A below middle C.
const GRIT_SECONDS: f64 = 4.0;
const GRIT_PITCH: f64 = 57.0;
/// The harmonics read for Dirt's curves, the second to the sixteenth, and where the clean band stands for them, Reso
/// at none, in hertz.
const HIGHEST_HARMONIC: usize = 16;
/// Every other harmonic, the even ones from the second; and two samples side by side, or two crossings.
const EVERY_OTHER: usize = 2;
const HARMONICS_BAND_HERTZ: i128 = 1_000;

/// Where the continuous Shape stands at each of its four waves, in percent.
const TRIANGLE: i128 = 0;
pub(super) const SAW: i128 = 33;
const SQUARE: i128 = 67;
const NARROW_PULSE: i128 = 100;

/// A Drone still but for its own settings.
pub(super) fn a_still_drone(own: &[(&str, Data)]) -> Instrument {
    let mut settings = still();
    settings.retain(|(word, _)| own.iter().all(|(own_word, _)| own_word != word));
    settings.extend(own.iter().cloned());
    a_drone(&settings)
}

/// What Drone plays of a note held as given, still but for its own settings: left and right summed.
pub(super) fn held_still(own: &[(&str, Data)], pitch: f64, seconds: f64) -> Vec<f64> {
    let (left, right) = held_for(&a_still_drone(own), pitch, seconds);
    mono(&left, &right)
}

/// The energy of a sound's harmonics past the first against the first's, and the share of it the even ones carry.
struct Harmonics {
    over_first: f64,
    even_share: f64,
}

fn harmonics_of(samples: &[f64], pitch: f64) -> Harmonics {
    let first = frequency_of(pitch);
    let energies: Vec<f64> = (1..=HIGHEST_HARMONIC)
        .map(|number| line_at(samples, first * number as f64).energy)
        .collect();
    let above: f64 = energies[1..].iter().sum();
    let even: f64 = energies.iter().skip(1).step_by(EVERY_OTHER).sum();
    Harmonics { over_first: above / energies[0], even_share: even / above }
}

/// Osc 1's triangle alone through each Dirt type at the starting Dirt and the clean band: Hard and Rasp each add more
/// harmonics than Smooth, and Rasp's carry the largest share of even harmonics.
#[test]
fn hard_and_rasp_dirt_add_more_harmonics_than_smooth_and_rasp_the_most_even() {
    let all_osc1 = 0;
    let through = |curve: &str| {
        let own = [
            (drone::SHAPE1, whole(TRIANGLE)),
            (drone::BALANCE, whole(all_osc1)),
            (drone::DIRT_TYPE, text(curve)),
            (drone::BAND, text(drone::CLEAN)),
            (drone::FREQ, whole(HARMONICS_BAND_HERTZ)),
            (drone::RESO, whole(0)),
        ];
        harmonics_of(&held_still(&own, GRIT_PITCH, GRIT_SECONDS), GRIT_PITCH)
    };
    let (smooth, hard, rasp) =
        (through(drone::SMOOTH), through(drone::HARD), through(drone::RASPY));
    eprintln!(
        "harmonics: smooth {:.3} {:.3}, hard {:.3} {:.3}, rasp {:.3} {:.3}",
        smooth.over_first,
        smooth.even_share,
        hard.over_first,
        hard.even_share,
        rasp.over_first,
        rasp.even_share
    );
    assert!(hard.over_first > MORE_HARMONICS * smooth.over_first);
    assert!(rasp.over_first > MORE_HARMONICS * smooth.over_first);
    assert!(rasp.even_share > hard.even_share.max(smooth.even_share));
}

/// How many times more harmonic energy Hard and Rasp give than Smooth, at the least.
const MORE_HARMONICS: f64 = 1.25;
/// Where the band is set for its ringing, in hertz; the note under it, A two octaves under A below middle C; the Reso
/// it rings at; and how many of the note's harmonics are read.
const RINGING_BAND_HERTZ: i128 = 1_000;
const RINGING_PITCH: f64 = 33.0;
const RINGING_RESO: i128 = 50;
const RINGING_HARMONICS: usize = 30;
/// The most share of its ringing pitch at Dirt 0 the Growl band keeps at full Dirt, and how many decibels further, on
/// average over the harmonics, full Dirt takes Growl from the clean band than Dirt 0 does, at the least.
const LOWER_RINGING: f64 = 0.5;
const TORN_DECIBELS: f64 = 3.0;

/// Each harmonic's energy, from the note's first, of Osc 1's saw held under a band at a Dirt.
fn ringing_lines(band: &str, dirt: i128) -> Vec<f64> {
    let all_osc1 = 0;
    let own = [
        (drone::SHAPE1, whole(SAW)),
        (drone::BALANCE, whole(all_osc1)),
        (drone::BAND, text(band)),
        (drone::FREQ, whole(RINGING_BAND_HERTZ)),
        (drone::RESO, whole(RINGING_RESO)),
        (drone::DIRT, whole(dirt)),
    ];
    let heard = held_still(&own, RINGING_PITCH, GRIT_SECONDS);
    let first = frequency_of(RINGING_PITCH);
    (1..=RINGING_HARMONICS).map(|number| line_at(&heard, first * number as f64).energy).collect()
}

/// Where harmonics' energy centers, in hertz: the pitch a band rings at, as heard.
fn centroid(lines: &[f64]) -> f64 {
    let first = frequency_of(RINGING_PITCH);
    let weighted: f64 =
        lines.iter().enumerate().map(|(place, energy)| (place + 1) as f64 * energy).sum();
    first * weighted / lines.iter().sum::<f64>()
}

/// How far apart two sounds' harmonics lie, in decibels on average.
fn decibels_apart(first: &[f64], second: &[f64]) -> f64 {
    let apart: f64 = first
        .iter()
        .zip(second)
        .map(|(first, second)| (DECIBELS_A_DECADE / TWICE * (first / second).log10()).abs())
        .sum();
    apart / first.len() as f64
}

/// With Band on Growl, full Dirt rings the band at under half the pitch Dirt 0 does, and tears it: its harmonics lie
/// further from the clean band's at the same Dirt by 3 dB on average than at Dirt 0.
#[test]
fn more_dirt_lowers_the_growl_bands_ringing_pitch_and_tears_it() {
    let full = i128::from(llamatron_synthesis::FULL_PERCENT);
    let (growl_none, growl_full) =
        (ringing_lines(drone::GROWL, 0), ringing_lines(drone::GROWL, full));
    let (clean_none, clean_full) =
        (ringing_lines(drone::CLEAN, 0), ringing_lines(drone::CLEAN, full));
    let (none_pitch, full_pitch) = (centroid(&growl_none), centroid(&growl_full));
    let (none_apart, full_apart) =
        (decibels_apart(&growl_none, &clean_none), decibels_apart(&growl_full, &clean_full));
    eprintln!(
        "growl: {none_pitch:.0} Hz to {full_pitch:.0} Hz, {none_apart:.1} dB to {full_apart:.1} dB"
    );
    assert!(full_pitch < LOWER_RINGING * none_pitch, "{full_pitch} Hz against {none_pitch} Hz");
    assert!(full_apart > none_apart + TORN_DECIBELS, "{full_apart} dB against {none_apart} dB");
}

/// The note Rasp is read on, C below middle C, where the clean band stands about it, the settled second, and how much
/// more a cycle's length varies at the starting Rasp than at none, at the least.
const RASP_PITCH: f64 = 48.0;
const RASP_BAND_HERTZ: i128 = 130;
const STARTING_RASP: i128 = 20;
const ROUGHER: f64 = 10.0;
/// The least spread of the cycles' lengths at the starting Rasp, as a share of their mean.
const LEAST_ROUGHNESS: f64 = 0.002;

/// The spread of a sound's cycles' lengths against their mean, read between its rising zero crossings from the settled
/// second.
fn cycle_length_spread(samples: &[f64]) -> f64 {
    let settled = &samples[(SETTLED_SECONDS * RATE) as usize..];
    let crossings: Vec<f64> = settled
        .windows(EVERY_OTHER)
        .enumerate()
        .filter(|(_, pair)| pair[0] < 0.0 && pair[1] >= 0.0)
        .map(|(place, pair)| place as f64 + pair[0] / (pair[0] - pair[1]))
        .collect();
    let lengths: Vec<f64> = crossings.windows(EVERY_OTHER).map(|pair| pair[1] - pair[0]).collect();
    let mean = lengths.iter().sum::<f64>() / lengths.len() as f64;
    let variance =
        lengths.iter().map(|length| squared(length - mean)).sum::<f64>() / lengths.len() as f64;
    variance.sqrt() / mean
}

/// Osc 1's triangle alone, unpulled, through a clean band about it: at the starting Rasp each cycle's length varies at
/// least ten times as much as at none.
#[test]
fn rasp_varies_each_cycles_length() {
    let (all_osc1, unpulled) = (0, 0);
    let at = |rasp: i128| {
        let own = [
            (drone::SHAPE1, whole(TRIANGLE)),
            (drone::BALANCE, whole(all_osc1)),
            (drone::PULL, whole(unpulled)),
            (drone::DIRT_TYPE, text(drone::SMOOTH)),
            (drone::DIRT, whole(0)),
            (drone::BAND, text(drone::CLEAN)),
            (drone::FREQ, whole(RASP_BAND_HERTZ)),
            (drone::RESO, whole(0)),
            (drone::RASP, whole(rasp)),
        ];
        cycle_length_spread(&held_still(&own, RASP_PITCH, GRIT_SECONDS))
    };
    let (smooth, rough) = (at(0), at(STARTING_RASP));
    eprintln!("rasp: {smooth:.6} against {rough:.6}");
    assert!(rough > ROUGHER * smooth, "{rough} against {smooth}");
    assert!(rough > LEAST_ROUGHNESS, "{rough}");
}

/// Osc 1 alone, plainly through the clean band about the note.
fn osc1_plainly(own: &[(&'static str, Data)]) -> Vec<(&'static str, Data)> {
    let mut plain = vec![
        (drone::BALANCE, whole(0)),
        (drone::PULL, whole(0)),
        (drone::DIRT_TYPE, text(drone::SMOOTH)),
        (drone::DIRT, whole(0)),
        (drone::BAND, text(drone::CLEAN)),
        (drone::FREQ, whole(SIDEBANDS_BAND_HERTZ)),
        (drone::RESO, whole(0)),
    ];
    plain.retain(|(word, _)| own.iter().all(|(own_word, _)| own_word != word));
    plain.extend(own.iter().cloned());
    plain
}

/// Where the clean band stands for the waves' harmonics and Tangle's sidebands, in hertz.
const SIDEBANDS_BAND_HERTZ: i128 = 250;
/// The second and third harmonics.
const SECOND_HARMONIC: f64 = 2.0;
const THIRD_HARMONIC: f64 = 3.0;
/// How many times more one Shape sounds a harmonic than another that lacks it, at the least; and the least of the
/// loudest Shape's first harmonic any Shape sounds.
const FAR_MORE: f64 = 20.0;
const LEAST_FIRST: f64 = 0.1;
/// The Shapes the note's own line is read at, every tenth of the way, in percent.
const SHAPE_STEP: usize = 10;
/// The two oscillators.
const OSCILLATORS_HEARD: usize = 2;

/// Osc 1's Shape alone heard: the triangle has next to no second harmonic and the least of the third, the saw the
/// second as well, the square the third alone, and the narrow pulse the second again; and the note's own line never
/// goes, all the way along.
#[test]
fn shape_morphs_from_a_triangle_through_a_saw_and_a_square_to_a_narrow_pulse() {
    let first = frequency_of(RASP_PITCH);
    let at = |shape: i128| {
        let own = osc1_plainly(&[(drone::SHAPE1, whole(shape))]);
        let heard = held_still(&own, RASP_PITCH, GRIT_SECONDS);
        [1.0, SECOND_HARMONIC, THIRD_HARMONIC]
            .map(|harmonic| line_at(&heard, first * harmonic).energy)
    };
    let share = |lines: &[f64], harmonic: f64| lines[harmonic as usize - 1] / lines[0];
    let (triangle, saw, square, narrow) = (at(TRIANGLE), at(SAW), at(SQUARE), at(NARROW_PULSE));
    let second = |lines: &[f64]| share(lines, SECOND_HARMONIC);
    let third = |lines: &[f64]| share(lines, THIRD_HARMONIC);
    assert!(second(&saw) > FAR_MORE * second(&triangle), "{saw:?} against {triangle:?}");
    assert!(second(&saw) > FAR_MORE * second(&square), "{saw:?} against {square:?}");
    assert!(second(&narrow) > FAR_MORE * second(&square), "{narrow:?} against {square:?}");
    assert!(third(&square) > TWICE * third(&triangle), "{square:?} against {triangle:?}");
    let shapes = (TRIANGLE..=NARROW_PULSE).step_by(SHAPE_STEP);
    let firsts: Vec<f64> = shapes.map(|shape| at(shape)[0]).collect();
    let loudest = firsts.iter().copied().fold(0.0, f64::max);
    assert!(firsts.iter().all(|first| *first > LEAST_FIRST * loudest), "{firsts:?}");
}

/// The energy of an oscillator's sidebands from the other a fifth away, at their difference and their sum, which are
/// no harmonics of either, against the oscillator's own line.
fn sidebands(samples: &[f64], own: f64, other: f64) -> f64 {
    let sides = [(own - other).abs(), own + other].map(|side| line_at(samples, side).energy);
    sides.iter().sum::<f64>() / line_at(samples, own).energy
}

/// Tangle's settings heard: none, half and full.
const HALF_TANGLE: i128 = 50;
const FULL_TANGLE: i128 = 100;
/// Lean at full either way: Osc 1 alone bent, and Osc 2 alone.
const OSC1_BENT: i128 = -100;
const OSC2_BENT: i128 = 100;

/// How strong the sidebands on Osc 1 and on Osc 2 are, each heard alone, triangles a fifth apart at a Tangle and a Lean.
fn tangled(tangle: i128, lean: i128) -> [f64; OSCILLATORS_HEARD] {
    let (first, second) = (frequency_of(RASP_PITCH), frequency_of(RASP_PITCH + FIFTH));
    let heard = |balance: i128| {
        let own = osc1_plainly(&[
            (drone::BALANCE, whole(balance)),
            (drone::SHAPE1, whole(TRIANGLE)),
            (drone::SHAPE2, whole(TRIANGLE)),
            (drone::INTERVAL, whole(FIFTH as i128)),
            (drone::DETUNE, whole(0)),
            (drone::TANGLE, whole(tangle)),
            (drone::LEAN, whole(lean)),
        ]);
        held_still(&own, RASP_PITCH, GRIT_SECONDS)
    };
    let (all_osc1, all_osc2) = (0, 100);
    [sidebands(&heard(all_osc1), first, second), sidebands(&heard(all_osc2), second, first)]
}

/// Tangle gives each oscillator sidebands at their difference and their sum, growing from none to half to full.
#[test]
fn tangle_bends_each_oscillator_by_the_other_growing_with_it() {
    let (none, half, full) = (tangled(0, 0), tangled(HALF_TANGLE, 0), tangled(FULL_TANGLE, 0));
    for oscillator in 0..none.len() {
        let [none, half, full] = [none, half, full].map(|sides| sides[oscillator]);
        assert!(half > FAR_MORE * none, "{half} against {none}");
        assert!(full > half, "{full} against {half}");
    }
}

/// Lean sets which oscillator is bent harder: at full one way Osc 1 alone, at full the other Osc 2 alone.
#[test]
fn lean_sets_which_oscillator_is_bent_harder() {
    let none = tangled(0, 0);
    let (first, second) = (tangled(HALF_TANGLE, OSC1_BENT), tangled(HALF_TANGLE, OSC2_BENT));
    assert!(first[0] > FAR_MORE * none[0] && first[1] < TWICE * none[1], "{first:?} {none:?}");
    assert!(second[1] > FAR_MORE * none[1] && second[0] < TWICE * none[0], "{second:?} {none:?}");
}

/// Where the lower peak stands for Spacing, in hertz, the Reso it is heard at, and the Spacing that puts the second an
/// octave and a half above it.
const LOWER_PEAK_HERTZ: i128 = 400;
const PEAKS_RESO: i128 = 70;
const HALF_SPACING: i128 = 50;
const HALF_SPACING_OCTAVES: f64 = 1.5;
/// How many decibels louder the second peak's place sounds with Spacing up than at 0, at the least.
const PEAK_DECIBELS: f64 = 10.0;

/// The energy about a frequency, over the harmonics of a note within a third of an octave of it.
fn energy_about(samples: &[f64], pitch: f64, hertz: f64) -> f64 {
    let (first, third_octave) = (frequency_of(pitch), 1.0 / THIRD_HARMONIC);
    (1..=RINGING_HARMONICS)
        .map(|number| first * number as f64)
        .filter(|line| (line / hertz).log2().abs() < third_octave)
        .map(|line| line_at(samples, line).energy)
        .sum()
}

/// Osc 1's saw through each band: with Spacing up a second peak sounds above Freq, at least 10 dB over what sounds
/// there at 0.
#[test]
fn spacing_sounds_a_second_peak_above_the_first() {
    for band in [drone::CLEAN, drone::GROWL] {
        let above = |spacing: i128| {
            let own = osc1_plainly(&[
                (drone::SHAPE1, whole(SAW)),
                (drone::BAND, text(band)),
                (drone::FREQ, whole(LOWER_PEAK_HERTZ)),
                (drone::RESO, whole(PEAKS_RESO)),
                (drone::SPACING, whole(spacing)),
            ]);
            let heard = held_still(&own, RINGING_PITCH, GRIT_SECONDS);
            let lower = LOWER_PEAK_HERTZ as f64;
            let second = lower * HALF_SPACING_OCTAVES.exp2();
            energy_about(&heard, RINGING_PITCH, second) / energy_about(&heard, RINGING_PITCH, lower)
        };
        let louder = DECIBELS_A_DECADE / TWICE * (above(HALF_SPACING) / above(0)).log10();
        assert!(louder > PEAK_DECIBELS, "{band}: {louder:.1} dB");
    }
}

/// The Sub it is heard at.
const SUB_HEARD: i128 = 60;

/// The sub sounds an octave or two under Osc 1, as its octave says, and at 0 not at all.
#[test]
fn the_sub_sounds_one_or_two_octaves_down_and_is_off_at_none() {
    let first = frequency_of(RASP_PITCH);
    let (half, quarter) = (first / TWICE, first / TWICE / TWICE);
    let at = |level: i128, octave: &str| {
        let own = osc1_plainly(&[(drone::SUB, whole(level)), (drone::SUB_OCTAVE, text(octave))]);
        let heard = held_still(&own, RASP_PITCH, GRIT_SECONDS);
        [half, quarter].map(|line| line_at(&heard, line).energy)
    };
    let off = at(0, drone::OCTAVE_DOWN);
    let (one, two) = (at(SUB_HEARD, drone::OCTAVE_DOWN), at(SUB_HEARD, drone::TWO_OCTAVES_DOWN));
    assert!(one[0] > FAR_MORE * off[0] && one[0] > FAR_MORE * one[1], "{one:?} against {off:?}");
    assert!(two[1] > FAR_MORE * off[1] && two[1] > FAR_MORE * two[0], "{two:?} against {off:?}");
}
