// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The envelopes' tests, each envelope written as a set holds it: times in milliseconds, a flash in tenths of one,
//! levels and shares in whole percent.

use llamatron_core::data::Data;

use super::*;
use crate::constants::spec;
use crate::dsp::{MAX_VELOCITY, MILLISECONDS_A_SECOND, PERCENT};
use crate::synth::constants::part_values;
use crate::synth::photocell;

const CHIP_TOP_LEVEL: i64 = 15;
/// A sustain of half, in percent.
const HALF_PERCENT: i64 = 50;

/// An envelope set to Off holds at nothing while its note sounds and after it ends, so that Env2 sweeps no filter and
/// Env3 bends no pitch.
#[test]
fn an_envelope_set_off_holds_at_nothing() {
    let off = compiled(&spec(&[(spec::TYPE, Data::text(OFF))]), 0.0);
    let mut state = EnvelopeState::default();
    let (held, released) = (0.3, 0.5);
    assert_eq!(off.level(&mut state, NoteTime { age: held, released: None }, None), 0.0);
    assert_eq!(
        off.level(&mut state, NoteTime { age: released + held, released: Some(released) }, None),
        0.0
    );
}

/// Every envelope type at its snappiest settings is tight, at its top within a millisecond and silent within a few
/// more of its release, yet never steps by more than a twelfth of its swing from one sample to the next, so that
/// neither edge clicks.
#[test]
fn every_envelope_is_snappy_without_clicking() {
    let rate = 48_000.0;
    let twelfths = 12.0;
    let most_step = 1.0 / twelfths;
    let (released, heard) = (0.005, 0.02);
    let snappiest = snappiest_settings();
    // Every envelope type with a shape of its own is held here: a new type fails until its snappiest settings join.
    let held: Vec<&str> =
        snappiest.iter().filter_map(|each| each.get(spec::TYPE).and_then(Data::as_str)).collect();
    for entry in REGISTRY.iter().filter(|entry| entry.name != OFF) {
        assert!(
            held.contains(&entry.name),
            "the envelope type {} has no snappiest settings here",
            entry.name
        );
    }
    for each in &snappiest {
        assert_steps_no_more_than(
            each,
            most_step,
            NoteTime { age: heard, released: Some(released) },
            rate,
        );
    }
    let asr = compiled(
        &spec(&[
            (spec::TYPE, Data::text(spec::ASR)),
            (spec::ATTACK, Data::whole(0)),
            (spec::RELEASE, Data::whole(0)),
        ]),
        0.0,
    );
    let mut state = EnvelopeState::default();
    let at = |age: f64, state: &mut EnvelopeState| {
        asr.level(state, NoteTime { age, released: Some(released) }, None)
    };
    let (a_millisecond, three_milliseconds, near_top, near_silent) = (0.001, 0.003, 0.99, 0.01);
    assert!(at(a_millisecond, &mut state) > near_top, "at its top within a millisecond");
    assert!(
        at(released + three_milliseconds, &mut state) < near_silent,
        "silent within three milliseconds of its release"
    );
}

/// An envelope, struck at full velocity, steps by no more than a share of its swing from one sample to the next, from
/// its start to the note's heard age, released when the note says.
fn assert_steps_no_more_than(envelope: &Data, most_step: f64, heard: NoteTime, rate: f64) {
    let part = compiled(envelope, 0.0);
    let (full_velocity, struck_at) = (1.0, 0.0);
    let (mut state, ..) = part.start(&mut EnvelopeMemory::default(), full_velocity, struck_at);
    let mut last = 0.0;
    for sample in 0..(heard.age * rate) as usize {
        let age = sample as f64 / rate;
        let level = part.level(&mut state, NoteTime { age, released: heard.released }, None);
        assert!(
            (level - last).abs() <= most_step,
            "{envelope:?} steps {} at {age}",
            (level - last).abs()
        );
        last = level;
    }
}

/// Each envelope type at its snappiest settings: every time at its shortest, the Vactrol's cell at its fastest, and
/// the Acid gate's on its Modded circuit, where its soft attack and amp decay are its own.
fn snappiest_settings() -> Vec<Data> {
    let (fastest_cell, shortest_soft_attack, shortest_amp_decay) = (0, 3, 200);
    vec![
        spec(&[
            (spec::TYPE, Data::text(spec::ADSR)),
            (spec::ATTACK, Data::whole(0)),
            (spec::DECAY, Data::whole(0)),
            (spec::SUSTAIN, Data::whole(HALF_PERCENT)),
            (spec::RELEASE, Data::whole(0)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::AR)),
            (spec::ATTACK, Data::whole(0)),
            (spec::RELEASE, Data::whole(0)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::ASR)),
            (spec::ATTACK, Data::whole(0)),
            (spec::RELEASE, Data::whole(0)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::SID_ADSR)),
            (spec::ATTACK, Data::whole(0)),
            (spec::DECAY, Data::whole(0)),
            (spec::RELEASE, Data::whole(0)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::VACTROL)),
            (spec::RESPONSE, Data::whole(fastest_cell)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::ACID_GATE)),
            (part_values::CIRCUIT, Data::text(part_values::MODDED)),
            (spec::SOFT_ATTACK, Data::whole(shortest_soft_attack)),
            (spec::AMP_DECAY, Data::whole(shortest_amp_decay)),
        ]),
        spec(&[
            (spec::TYPE, Data::text(spec::CHIP_STEPS)),
            (spec::START_LEVEL, Data::whole(CHIP_TOP_LEVEL)),
        ]),
        spec(&[(spec::TYPE, Data::text(spec::CHIP_FALL))]),
    ]
}

#[test]
fn a_chip_fall_ends_once_and_loops_for_ever() {
    let (pace, heard_seconds) = (1, 2.0);
    let played = |repeats: bool| {
        let part = compiled(
            &spec(&[
                (spec::TYPE, Data::text(spec::CHIP_FALL)),
                (spec::LEVEL_PACE, Data::whole(pace)),
                (spec::LOOP, Data::Bool(repeats)),
            ]),
            0.0,
        );
        play(&part, None, heard_seconds)
    };
    let (once, looped) = (false, true);
    let (levels, done) = played(once);
    assert!(levels[1] == 1.0 && *levels.last().expect("a last level") == 0.0 && done);
    let (levels, done) = played(looped);
    let last_second = &levels[levels.len() / 2..];
    assert!(!done && last_second.contains(&1.0) && last_second.contains(&0.0));
}

fn spec(pairs: &[(&str, Data)]) -> Data {
    Data::Map(pairs.iter().map(|(key, value)| (Data::from(*key), value.clone())).collect())
}

fn play(part: &EnvelopePart, released: Option<f64>, seconds: f64) -> (Vec<f64>, bool) {
    let mut state = EnvelopeState::default();
    let levels: Vec<f64> = (0..(seconds * MILLISECONDS_A_SECOND) as usize)
        .map(|ms| {
            part.level(
                &mut state,
                NoteTime { age: ms as f64 / MILLISECONDS_A_SECOND, released },
                None,
            )
        })
        .collect();
    (levels, state.done)
}

#[test]
fn an_adsr_peaks_at_its_attack_holds_its_sustain_and_releases_to_silence() {
    let (attack, decay, release) = (10, 200, 100);
    let part = compiled(
        &spec(&[
            (spec::TYPE, Data::text(spec::ADSR)),
            (spec::ATTACK, Data::whole(attack)),
            (spec::DECAY, Data::whole(decay)),
            (spec::SUSTAIN, Data::whole(HALF_PERCENT)),
            (spec::RELEASE, Data::whole(release)),
        ]),
        0.0,
    );
    let released = 0.5;
    let half = HALF_PERCENT as f64 / PERCENT;
    let (levels, done) = play(&part, Some(released), 1.0);
    let (after_attack, before_release, near_top, near_sustain) = (10, 499, 0.05, 0.01);
    assert!((levels[after_attack] - 1.0).abs() < near_top);
    assert!((levels[before_release] - half).abs() < near_sustain);
    assert!(done);
}

#[test]
fn the_sid_adsr_holds_its_sixteen_level_sustain() {
    let (rate_step, sustain_step) = (9, 8);
    let part = compiled(
        &spec(&[
            (spec::TYPE, Data::text(spec::SID_ADSR)),
            (spec::ATTACK, Data::whole(0)),
            (spec::DECAY, Data::whole(rate_step)),
            (spec::SUSTAIN, Data::whole(sustain_step)),
            (spec::RELEASE, Data::whole(rate_step)),
        ]),
        0.0,
    );
    let (heard_seconds, released, before_release) = (3.0, 0.5, 499);
    let (levels, done) = play(&part, Some(released), heard_seconds);
    assert!(
        (levels[before_release] * SID_TOP - sustain_step as f64 * SID_SUSTAIN_STEP).abs() <= 1.0
    );
    assert!(done);
}

/// A struck cell peaks near full, then falls to a tenth of its peak by its Fall time, whatever its Trigger time: a
/// short strike that lights the cell only a little still falls at the speed its heard level gives, as a pluck does.
#[test]
fn a_struck_vactrol_peaks_and_falls_to_a_tenth_by_its_fall_time() {
    let slow_cell = (photocell::SLOW_RESPONSE * PERCENT).round() as i64;
    let (_, fall) = photocell::rested_times(photocell::SLOW_RESPONSE);
    let tenths_a_second = crate::Read::SecondsFromTenths.divisor().expect("tenths read as seconds");
    let at_fall = |strike_tenths: i64| {
        let part = compiled(
            &spec(&[
                (spec::TYPE, Data::text(spec::VACTROL)),
                (spec::RESPONSE, Data::whole(slow_cell)),
                (spec::TRIGGER_TIME, Data::whole(strike_tenths)),
                (spec::MEMORY, Data::whole(0)),
            ]),
            0.0,
        );
        let strike = strike_tenths as f64 / tenths_a_second;
        let mut memory = EnvelopeMemory::default();
        let (mut state, _, _) = part.start(&mut memory, 1.0, 0.0);
        let level_at = |state: &mut EnvelopeState, age: f64| {
            part.level(state, NoteTime { age, released: None }, None)
        };
        let peak = level_at(&mut state, strike);
        (peak, level_at(&mut state, strike + fall) / peak)
    };
    // A tenth by the hyperbola, a little under it by the slow leak beneath its tail.
    let (short_strike, long_strike) = (20, 200);
    for strike in [short_strike, long_strike] {
        let (_, share) = at_fall(strike);
        let (least, most) = (0.07, 0.11);
        assert!(share > least && share < most, "{strike}: {share}");
    }
    let (peak, _) = at_fall(short_strike);
    let near_full = 0.05;
    assert!((peak - 1.0).abs() < near_full, "a full strike peaks near full: {peak}");
}

/// A cell played hard tires: after a run of held notes it rises more slowly than when rested, and a minute and more of
/// rest brings it back.
#[test]
fn a_vactrol_played_hard_rises_more_slowly_and_recovers_at_rest() {
    let part = compiled(
        &spec(&[
            (spec::TYPE, Data::text(spec::VACTROL)),
            (spec::TRIGGER, Data::text(spec::GATE)),
            (spec::MEMORY, Data::whole(0)),
        ]),
        0.0,
    );
    let mut memory = EnvelopeMemory::default();
    let (rested, _, _) = part.start(&mut memory, 1.0, 0.0);
    let (held, apart) = (1.0, 1.5);
    let notes = 8;
    memory.note_released(0.0, held);
    let mut tired = rested;
    for note in 1..=notes {
        let began = note as f64 * apart;
        tired = part.start(&mut memory, 1.0, began).0;
        memory.note_released(began, began + held);
    }
    let (slower, as_fast) = (1.5, 1.05);
    assert!(tired.rise > rested.rise * slower, "a tired cell rises more slowly");
    let long_rest = 600.0;
    let (recovered, _, _) = part.start(&mut memory, 1.0, notes as f64 * apart + held + long_rest);
    assert!(recovered.rise < rested.rise * as_fast, "a rested cell rises as fast as before");
}

/// An AR rises over its attack and falls over its release at once, held or not, and ends; an ASR holds full while
/// its note is held, whatever sustain its spec carries.
#[test]
fn an_ar_falls_after_its_attack_and_an_asr_holds_full() {
    let (attack, release, sustain) = (10, 100, 30);
    let shaped = |kind: &str| {
        compiled(
            &spec(&[
                (spec::TYPE, Data::text(kind)),
                (spec::ATTACK, Data::whole(attack)),
                (spec::RELEASE, Data::whole(release)),
                (spec::SUSTAIN, Data::whole(sustain)),
            ]),
            0.0,
        )
    };
    let (ar_levels, ar_done) = play(&shaped(spec::AR), None, 1.0);
    let peak = ar_levels.iter().cloned().fold(0.0_f64, f64::max);
    let (half_a_second, near_top, near_silent, full) = (500, 0.95, 0.01, 0.99);
    assert!(
        peak > near_top && ar_levels[half_a_second] < near_silent && ar_done,
        "an AR falls while held and ends"
    );
    let (asr_levels, _) = play(&shaped(spec::ASR), None, 1.0);
    assert!(
        asr_levels[half_a_second] > full,
        "an ASR holds full while held, not at the sustain set"
    );
}

/// An acid gate's accented note swells above an unaccented one, and both decay over the amp decay.
#[test]
fn an_accented_acid_note_swells_above_an_unaccented_one() {
    let (accented_from, resonance) = (110, 0.5);
    let part = compiled(
        &spec(&[
            (spec::TYPE, Data::text(spec::ACID_GATE)),
            (spec::ACCENT_THRESHOLD, Data::whole(accented_from)),
        ]),
        resonance,
    );
    let peak_of = |velocity: f64| {
        let mut memory = EnvelopeMemory::default();
        let (mut state, _, _) = part.start(&mut memory, velocity / MAX_VELOCITY, 0.0);
        let fifth_of_a_second = 200;
        (0..fifth_of_a_second)
            .map(|ms| {
                part.level(
                    &mut state,
                    NoteTime { age: ms as f64 / MILLISECONDS_A_SECOND, released: None },
                    None,
                )
            })
            .fold(0.0_f64, f64::max)
    };
    let (soft, accented) = (90.0, 120.0);
    let swells = 1.1;
    assert!(
        peak_of(accented) > peak_of(soft) * swells,
        "{} against {}",
        peak_of(accented),
        peak_of(soft)
    );
}

/// Chip steps fall a sixteenth of the way at each tick of their pace, never between, and end at nothing.
#[test]
fn chip_steps_fall_in_sixteen_steps() {
    let (pace, heard_seconds, tolerance) = (2, 2.0, 1e-9);
    let part = compiled(
        &spec(&[
            (spec::TYPE, Data::text(spec::CHIP_STEPS)),
            (spec::START_LEVEL, Data::whole(CHIP_TOP_LEVEL)),
            (spec::LEVEL_PACE, Data::whole(pace)),
        ]),
        0.0,
    );
    let (levels, done) = play(&part, None, heard_seconds);
    assert!(
        levels
            .iter()
            .all(|level| ((level * CHIP_LEVELS).round() - level * CHIP_LEVELS).abs() < tolerance),
        "steps only"
    );
    // Its first level is eased in over the shortest attack, so the millisecond after the start holds it.
    assert!(levels[1] == 1.0 && *levels.last().expect("a last level") == 0.0 && done);
}
