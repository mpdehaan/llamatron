// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's motion, heard through the sound playback writes: the sweep's Shape and Speed, the pulses' count, Swell,
//! Accent, Bite and Talk, the envelope's Lean, Evolve and Drift, each read from how bright or how loud a held note is
//! from one moment to the next; and what a setting does where the part it belongs to is at none, which is nothing.

use llamatron_backend::constants::audio::HEADROOM;
use llamatron_core::data::Data;
use llamatron_math::constants::units::PAIR;
use llamatron_synthesis::synth::oscillators::drone::constants as drone;
use llamatron_synthesis::synth::oscillators::frequency_of;

use crate::synths::drone::{a_still_drone, held_still, SAW};
use crate::synths::drone_edits::held_through_edits;
use crate::synths::testing::{differs, energy_of_bin, mono, squared, text, whole, PITCH, RATE};

/// The note the motion is read on, A two octaves under A below middle C, and how long it is held, in seconds.
const MOTION_PITCH: f64 = 33.0;
const MOTION_SECONDS: f64 = 8.0;
/// How often a sound is read, times a second.
const READS_A_SECOND: f64 = 50.0;
/// A cycle of the sweep in tenths of a second, two seconds, how many pulses fall in it, and how many cycles play.
const CYCLE_TENTHS: i128 = 20;
const CYCLE_SECONDS: f64 = 2.0;
const PULSES: i128 = 4;
const CYCLES: usize = 4;
/// Where the band stands for the motion, in hertz, and its Reso.
const MOTION_BAND_HERTZ: i128 = 200;
const MOTION_RESO: i128 = 60;
const FULL: i128 = 100;
const HALF: i128 = 50;
/// A short Swell, in percent, and a little Spacing.
const QUARTER: i128 = 25;
/// Half a second in tenths of one, Speed's and Env time's unit.
const HALF_A_SECOND_TENTHS: i128 = 5;
/// How many times more a moving sound's reads swing than a still one's, at the least, and one motion's than another's.
const FAR_MORE: f64 = 4.0;
const TWICE: f64 = 2.0;
/// The quietest mean square read, 80 dB under a full mix, which leaves the output turned down to its headroom.
const QUIETEST: f64 = 1e-8 * HEADROOM * HEADROOM;
/// How near two moments of the motion agree, in seconds.
const NEAR_SECONDS: f64 = 0.06;

/// Osc 1's saw through the clean band, still but for the motion's settings given.
fn moving(own: &[(&'static str, Data)]) -> Vec<f64> {
    held_still(&motion_settings(own), MOTION_PITCH, MOTION_SECONDS)
}

fn motion_settings(own: &[(&'static str, Data)]) -> Vec<(&'static str, Data)> {
    let mut settings = vec![
        (drone::SHAPE1, whole(SAW)),
        (drone::BALANCE, whole(0)),
        (drone::PULL, whole(0)),
        (drone::DIRT_TYPE, text(drone::SMOOTH)),
        (drone::DIRT, whole(0)),
        (drone::BAND, text(drone::CLEAN)),
        (drone::FREQ, whole(MOTION_BAND_HERTZ)),
        (drone::RESO, whole(MOTION_RESO)),
        (drone::SPEED, whole(CYCLE_TENTHS)),
        (drone::PULSES, whole(PULSES)),
    ];
    settings.retain(|(word, _)| own.iter().all(|(own_word, _)| own_word != word));
    settings.extend(own.iter().cloned());
    settings
}

/// How bright a sound is at each read, in octaves: the energy of its slope against its own, which grows with the
/// frequency its energy centers at.
fn brightness(samples: &[f64]) -> Vec<f64> {
    brightness_over(samples, 1.0 / READS_A_SECOND)
}

/// How bright a sound is over each stretch of some seconds, in octaves.
fn brightness_over(samples: &[f64], seconds: f64) -> Vec<f64> {
    let window = (seconds * RATE) as usize;
    samples
        .chunks_exact(window)
        .map(|stretch| {
            let slope: f64 = stretch.windows(PAIR).map(|pair| squared(pair[1] - pair[0])).sum();
            let own: f64 = stretch.iter().map(|sample| squared(*sample)).sum();
            (slope / own).log2() / 2.0
        })
        .collect()
}

/// How far one sound's brightness lies from another's at each read, either way.
fn changes(one: &[f64], other: &[f64]) -> Vec<f64> {
    one.iter().zip(other).map(|(one, other)| (one - other).abs()).collect()
}

/// How loud a sound is at each read, the logarithm of its mean square, silence at the hearing's floor.
fn loudness(samples: &[f64]) -> Vec<f64> {
    let window = (RATE / READS_A_SECOND) as usize;
    let square = |stretch: &[f64]| stretch.iter().map(|sample| squared(*sample)).sum::<f64>();
    let level = |stretch: &[f64]| (square(stretch) / window as f64).max(QUIETEST).ln();
    samples.chunks_exact(window).map(level).collect()
}

fn highest(reads: &[f64]) -> f64 {
    reads.iter().copied().fold(f64::MIN, f64::max)
}

fn lowest(reads: &[f64]) -> f64 {
    reads.iter().copied().fold(f64::MAX, f64::min)
}

/// How far reads swing, from the lowest to the highest.
fn swing(reads: &[f64]) -> f64 {
    highest(reads) - lowest(reads)
}

/// How far up the reads' swing a rise is counted, and a pulse taken to sound.
const RISEN: f64 = 1.0 / 3.0;
const SOUNDING: f64 = 0.25;

/// When each rise of the reads past a third of their swing begins, in seconds.
fn rises(reads: &[f64]) -> Vec<f64> {
    let past = lowest(reads) + swing(reads) * RISEN;
    let mut found = Vec::new();
    let mut is_past = false;
    for (read, value) in reads.iter().enumerate() {
        if *value > past && !is_past {
            found.push(read as f64 / READS_A_SECOND);
        }
        is_past = *value > past;
    }
    found
}

/// The pulses alone, brightening the band.
fn pulsing(own: &[(&'static str, Data)]) -> Vec<f64> {
    let mut settings = vec![(drone::PULSE_AMOUNT, whole(FULL)), (drone::SWELL, whole(QUARTER))];
    settings.retain(|(word, _)| own.iter().all(|(own_word, _)| own_word != word));
    settings.extend(own.iter().cloned());
    brightness(&moving(&settings))
}

/// As many pulses as Pulses says brighten each cycle of the sweep, evenly apart with no Drift.
#[test]
fn pulses_brighten_the_sound_evenly_as_many_times_a_cycle_as_asked() {
    let (one, three) = (1, 3);
    for pulses in [one, three, PULSES] {
        let found = rises(&pulsing(&[(drone::PULSES, whole(pulses))]));
        assert_eq!(found.len(), CYCLES * pulses as usize, "{pulses}: {found:?}");
        let apart = CYCLE_SECONDS / pulses as f64;
        for pair in found.windows(PAIR) {
            assert!((pair[1] - pair[0] - apart).abs() < NEAR_SECONDS, "{pulses}: {found:?}");
        }
    }
}

/// Drift sets each pulse a little early or late, losing none.
#[test]
fn drift_loosens_the_pulses() {
    // Drift moves the band and the pitches too, alike with the pulses at none, so that what is left is the pulses.
    let drifting = |amount: i128| {
        pulsing(&[(drone::DRIFT, whole(FULL)), (drone::PULSE_AMOUNT, whole(amount))])
    };
    let found = rises(&changes(&drifting(FULL), &drifting(0)));
    let whole_count = CYCLES * PULSES as usize;
    assert!(found.len().abs_diff(whole_count) <= 1, "{found:?}");
    let apart = CYCLE_SECONDS / PULSES as f64;
    let furthest =
        found.windows(PAIR).map(|pair| (pair[1] - pair[0] - apart).abs()).fold(0.0, f64::max);
    assert!(furthest > NEAR_SECONDS, "{found:?}");
}

/// Swell stretches a pulse from a tick to a rise and fall that fill the time to the next.
#[test]
fn swell_stretches_a_pulse_from_a_tick_to_the_time_to_the_next() {
    let share_raised = |swell: i128| {
        let reads = pulsing(&[(drone::SWELL, whole(swell))]);
        let past = lowest(&reads) + swing(&reads) * SOUNDING;
        reads.iter().filter(|read| **read > past).count() as f64 / reads.len() as f64
    };
    let (tick, middling, full) = (share_raised(0), share_raised(HALF), share_raised(FULL));
    let (short, long) = (0.2, 0.4);
    assert!(tick < short && full > long, "{tick} {middling} {full}");
    assert!(tick < middling && middling < full, "{tick} {middling} {full}");
}

/// How often the pause is read, times a second, two of the test note's cycles a read, whatever their phase.
const PAUSE_READS_A_SECOND: f64 = 55.0;
/// How long the pulses play before the pause at the least, how long it lasts and how long they play on, in reads.
const READS_BEFORE_PAUSE: usize = 55;
const READS_PAUSED: usize = 55;
const READS_RESUMED: usize = 110;

/// How far the pulses lift the band at each read of the test note, Speed set to 0 at one read and back after the pause.
fn lifts_through_a_pause(swell: i128, drift: i128, pause: Option<usize>) -> Vec<f64> {
    let window = RATE / PAUSE_READS_A_SECOND;
    let sample_of = |read: usize| (read as f64 * window) as usize;
    let reads = pause.unwrap_or(READS_BEFORE_PAUSE) + READS_PAUSED + READS_RESUMED;
    let heard = |amount: i128| {
        let at_speed = |tenths: i128| {
            a_still_drone(&motion_settings(&[
                (drone::PULSE_AMOUNT, whole(amount)),
                (drone::SWELL, whole(swell)),
                (drone::DRIFT, whole(drift)),
                (drone::SPEED, whole(tenths)),
            ]))
        };
        let (going, paused) = (at_speed(CYCLE_TENTHS), at_speed(0));
        let edits: Vec<_> = pause
            .iter()
            .flat_map(|read| [(*read, &paused), (read + READS_PAUSED, &going)])
            .map(|(read, instrument)| (sample_of(read), instrument))
            .collect();
        let [left, right] = held_through_edits(&going, &edits, sample_of(reads));
        brightness_over(&mono(&left, &right), 1.0 / PAUSE_READS_A_SECOND)
    };
    changes(&heard(FULL), &heard(0))
}

/// Speed set to 0 in the middle of a pulse pauses it where it stands: the band stays lifted as long as the pause lasts,
/// at every Swell and with Drift up, and once Speed is back the pulse falls and the next ones sound.
#[test]
fn a_speed_of_nothing_pauses_a_pulse_where_it_stands_until_speed_is_back() {
    let (still_lifted, fallen, past_the_edit) = (0.5, 0.25, 2);
    for (swell, drift) in [(0, 0), (HALF, 0), (FULL, 0), (0, FULL), (HALF, FULL), (FULL, FULL)] {
        let going = lifts_through_a_pause(swell, drift, None);
        let highest_after = |from: usize, reads: &[f64]| {
            (from..reads.len()).max_by(|one, other| reads[*one].total_cmp(&reads[*other]))
        };
        let pause = highest_after(READS_BEFORE_PAUSE, &going[..READS_BEFORE_PAUSE + READS_PAUSED])
            .expect("a pulse to pause");
        let lifts = lifts_through_a_pause(swell, drift, Some(pause));
        let back = pause + READS_PAUSED;
        let paused = &lifts[pause + past_the_edit..back];
        let name = format!("swell {swell}, drift {drift}, at {pause}: {lifts:?}");
        assert!(lowest(paused) > still_lifted * highest(paused), "{name}");
        assert!(lowest(paused) > fallen * going[pause], "{name}");
        let resumed = &lifts[back..];
        assert!(lowest(resumed) < fallen * lowest(paused), "{name}");
        assert!(highest(&resumed[READS_PAUSED / PAIR..]) > still_lifted * going[pause], "{name}");
    }
}

/// Accent lifts every second pulse higher than it is lifted without, and the ones between alike.
#[test]
fn accent_lifts_every_second_pulse_higher() {
    let peaks = |accent: &str| -> Vec<f64> {
        let reads = pulsing(&[(drone::ACCENT, text(accent)), (drone::PULSE_AMOUNT, whole(HALF))]);
        let pulse = (READS_A_SECOND * CYCLE_SECONDS / PULSES as f64) as usize;
        reads.chunks_exact(pulse).map(highest).collect()
    };
    let (plain, accented) = (peaks(drone::NO_ACCENT), peaks(drone::SECOND));
    let (higher, alike) = (0.1, 0.05);
    for (number, (plain, accented)) in plain.iter().zip(&accented).enumerate() {
        let raised = accented - plain;
        if number % PAIR == 0 {
            assert!(raised > higher, "{number}: {raised}");
        } else {
            assert!(raised.abs() < alike, "{number}: {raised}");
        }
    }
}

/// Bite drives the dirt harder during each pulse: with the pulses lifting no band, they alone add harmonics, and
/// between them the sound is as it is without.
#[test]
fn bite_dirties_the_sound_during_each_pulse_alone() {
    let ticks = |bite: i128| {
        let settings = [(drone::BITE, whole(bite)), (drone::SWELL, whole(QUARTER))];
        brightness(&moving(&settings))
    };
    let (plain, bitten) = (ticks(0), ticks(FULL));
    let changes = changes(&plain, &bitten);
    let (heard, quiet) = (0.1, 0.02);
    assert_eq!(rises(&changes).len(), CYCLES * PULSES as usize, "{changes:?}");
    assert!(highest(&changes) > heard, "{changes:?}");
    let unbitten = changes.iter().filter(|change| **change < quiet).count() as f64;
    assert!(unbitten > RISEN * changes.len() as f64, "{changes:?}");
}

/// Talk moves the second peak during each pulse, the first staying: the sound brightens with each, and at none, the
/// pulses lifting no band, stays as it is.
#[test]
fn talk_moves_the_two_peaks_apart_during_each_pulse() {
    let spoken = |talk: i128| {
        let settings = [
            (drone::TALK, whole(talk)),
            (drone::SPACING, whole(QUARTER)),
            (drone::SWELL, whole(QUARTER)),
        ];
        brightness(&moving(&settings))
    };
    let (vowel, talking) = (spoken(0), spoken(FULL));
    let changes = changes(&vowel, &talking);
    let heard = 0.1;
    assert!(highest(&changes) > heard, "{changes:?}");
    assert_eq!(rises(&changes).len(), CYCLES * PULSES as usize, "{changes:?}");
}

/// The sweep alone at a Shape: how bright each read is.
fn swept(own: &[(&'static str, Data)]) -> Vec<f64> {
    let mut settings = vec![(drone::SWEEP, whole(FULL))];
    settings.extend(own.iter().cloned());
    brightness(&moving(&settings))
}

/// The largest rise from one read to the next but one.
fn largest_rise(reads: &[f64]) -> f64 {
    reads.iter().zip(&reads[PAIR..]).map(|(read, later)| later - read).fold(0.0, f64::max)
}

/// How far one cycle's reads lie from the next's at the most, over every cycle.
fn cycles_apart(reads: &[f64]) -> f64 {
    let cycle = (READS_A_SECOND * CYCLE_SECONDS) as usize;
    let apart = reads.iter().zip(&reads[cycle..]).map(|(one, next)| (one - next).abs());
    apart.fold(0.0, f64::max)
}

/// The sweep's Shape: at none the band falls and jumps back up each cycle, at half it moves smoothly and each cycle is
/// the last one again, and at full it wanders, no jump in it and its cycles unlike each other.
#[test]
fn the_sweeps_shape_morphs_from_a_ramp_through_a_smooth_cycle_to_wandering() {
    let shape = |percent: i128| swept(&[(drone::SWEEP_SHAPE, whole(percent))]);
    let (ramp, smooth, wandering) = (shape(0), shape(HALF), shape(FULL));
    assert!(largest_rise(&ramp) > TWICE * largest_rise(&smooth), "{ramp:?} {smooth:?}");
    assert!(largest_rise(&ramp) > TWICE * largest_rise(&wandering), "{ramp:?} {wandering:?}");
    assert!(cycles_apart(&wandering) > TWICE * cycles_apart(&smooth), "{wandering:?} {smooth:?}");
}

/// Speed reaches ten minutes a cycle, at which eight seconds of a full sweep move the band only a little, where at two
/// seconds a cycle they move it all the way four times.
#[test]
fn speed_reaches_ten_minutes_a_cycle() {
    let ten_minutes = 6_000;
    let slow = swing(&swept(&[(drone::SPEED, whole(ten_minutes))]));
    let quick = swing(&swept(&[]));
    assert!(FAR_MORE * slow < quick, "{slow} against {quick}");
}

/// The envelope alone, quieting the sound as it closes.
fn breathing(own: &[(&'static str, Data)]) -> Vec<f64> {
    let half_a_loop_tenths = 10;
    let mut settings = vec![
        (drone::ENV_AMOUNT, whole(FULL)),
        (drone::ENV_TIME, whole(half_a_loop_tenths)),
        // The motion's other parts stand still.
        (drone::SPEED, whole(0)),
    ];
    settings.extend(own.iter().cloned());
    loudness(&moving(&settings))
}

/// The share of the time the sound is getting louder, read over eleven whole cycles of the note, ten reads, so that where
/// in its cycle a read falls makes it neither louder nor quieter.
fn rising_share(reads: &[f64]) -> f64 {
    let (steady, whole_cycles) = (0.05, 10);
    let changes = reads.iter().zip(&reads[whole_cycles..]).map(|(read, later)| later - read);
    let moving: Vec<f64> = changes.filter(|change| change.abs() > steady).collect();
    moving.iter().filter(|change| **change > 0.0).count() as f64 / moving.len() as f64
}

/// Env Lean sets how much of each loop rises: low opens at once and closes slowly, high the other way about.
#[test]
fn env_lean_sets_the_share_of_each_loop_that_rises() {
    let share = |lean: i128| rising_share(&breathing(&[(drone::ENV_LEAN, whole(lean))]));
    let (low, high) = (20, 80);
    let (early, even, late) = (share(low), share(HALF), share(high));
    assert!(early < even && even < late, "{early} {even} {late}");
    let (short, long) = (0.4, 0.6);
    assert!(early < short && late > long, "{early} {even} {late}");
}

/// The envelope free-runs in loops of one length with no Drift; Drift gives each a length of its own.
#[test]
fn drift_varies_the_envelopes_loops() {
    let lengths = |drift: i128| -> Vec<f64> {
        let found = rises(&breathing(&[(drone::DRIFT, whole(drift))]));
        assert!(found.len() > PAIR, "at a Drift of {drift} the envelope loops: {found:?}");
        found.windows(PAIR).map(|pair| pair[1] - pair[0]).collect()
    };
    let (even, varied) = (lengths(0), lengths(FULL));
    assert!(swing(&even) < NEAR_SECONDS, "{even:?}");
    assert!(swing(&varied) > TWICE * NEAR_SECONDS, "{varied:?}");
}

/// Evolve moves the band slowly by itself, with the sweep and the pulses at none; at 0 it stands still.
#[test]
fn evolve_moves_the_band_slowly_by_itself() {
    let half_a_second = 0.5;
    let evolved = |evolve: i128| {
        let settings =
            [(drone::EVOLVE, whole(evolve)), (drone::SPEED, whole(HALF_A_SECOND_TENTHS))];
        swing(&brightness_over(&moving(&settings), half_a_second))
    };
    let (still, evolving) = (evolved(0), evolved(FULL));
    assert!(evolving > FAR_MORE * still, "{evolving} against {still}");
}

/// One Drift moves the pitches and the band together, and at 0 neither.
#[test]
fn drift_moves_the_pitches_and_the_band() {
    let fifth_harmonic = 5.0;
    let line = fifth_harmonic * frequency_of(MOTION_PITCH);
    let drifted = |drift: i128| {
        let heard = moving(&[(drone::DRIFT, whole(drift))]);
        let second = RATE as usize;
        let lines: Vec<f64> =
            heard.chunks_exact(second).map(|stretch| energy_of_bin(stretch, line).ln()).collect();
        (swing(&lines), swing(&brightness(&heard)))
    };
    let (still, drifting) = (drifted(0), drifted(FULL));
    assert!(drifting.0 > FAR_MORE * still.0, "{drifting:?} against {still:?}");
    assert!(drifting.1 > TWICE * still.1, "{drifting:?} against {still:?}");
}

/// Where the part a setting belongs to is at none, the setting changes nothing: the part is out of the sound.
#[test]
fn a_setting_of_a_part_at_none_changes_nothing() {
    let (seconds, most_pulses) = (1.0, 16);
    let played = |own: &[(&'static str, Data)]| -> Vec<f32> {
        held_still(own, PITCH, seconds).iter().map(|sample| *sample as f32).collect()
    };
    let plain = played(&[]);
    let settings = [
        (drone::LEAN, whole(FULL)),
        (drone::ENV_LEAN, whole(FULL)),
        (drone::ENV_TIME, whole(HALF_A_SECOND_TENTHS)),
        (drone::SUB_OCTAVE, text(drone::TWO_OCTAVES_DOWN)),
        (drone::SPEED, whole(HALF_A_SECOND_TENTHS)),
        (drone::SWEEP_SHAPE, whole(FULL)),
        (drone::PULSES, whole(most_pulses)),
        (drone::SWELL, whole(FULL)),
        (drone::ACCENT, text(drone::SECOND)),
    ];
    for (setting, value) in settings {
        assert!(!differs(&plain, &played(&[(setting, value)])), "{setting}");
    }
    // Each part, up, is in the sound.
    let parts = [
        (drone::TANGLE, HALF),
        (drone::ENV_AMOUNT, HALF),
        (drone::SUB, HALF),
        (drone::SWEEP, HALF),
        (drone::PULSE_AMOUNT, HALF),
        (drone::BITE, HALF),
        (drone::TALK, HALF),
        (drone::SPACING, HALF),
        (drone::EVOLVE, HALF),
        (drone::DRIFT, HALF),
    ];
    for (part, value) in parts {
        assert!(differs(&plain, &played(&[(part, whole(value))])), "{part}");
    }
}
