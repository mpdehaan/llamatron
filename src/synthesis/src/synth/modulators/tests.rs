// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The modulators' tests.

use llamatron_math::constants::units::PAIR;

use super::*;
use crate::constants::spec;
use crate::dsp::testing::{HALF_SECOND, RATE};
use crate::synth::matrix::{rate_routes, Destination, Source};
use crate::synth::speeds as speed;
use crate::synth::testing::{
    destination_word, settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits,
    source_word,
};

/// A fast LFO's rate in hertz; and how near two counts of cycles or two cycles' places agree.
const FAST_HERTZ: f64 = 10.0;
const EXACT: f64 = 1e-6;

/// An LFO's settings that run it at about a rate in hertz: a Speed and a Rate across its span, in the whole percent a
/// set holds.
fn at_hertz(hertz: f64) -> Vec<(&'static str, Data)> {
    let (speed, percent) = speed::rate_at(hertz);
    vec![(spec::SPEED, speed.into()), (spec::RATE_PERCENT, Data::whole(percent.round() as i64))]
}

/// The CCs of an instrument whose matrix reads none.
fn no_controls() -> ControlBank {
    ControlBank::compiled(&[], RATE)
}

/// An LFO's settings as a spec, pairs of a key and a value.
fn settings(pairs: &[(&str, Data)]) -> Data {
    Data::map_of(pairs.to_vec())
}

fn bank(pairs: &[(&str, Data)]) -> LfoBank {
    LfoBank::compiled(&[settings(pairs)], RATE)
}

/// The cycles an LFO's values start again in a chunk: each rise through zero.
fn rises(values: &[f64]) -> usize {
    values.windows(PAIR).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
}

/// A slot moving an LFO's rate by another LFO doubles it at half the Amount while its source stays at the top: a
/// slow square held high doubles a 10 Hz sine's cycles. A slot reading anything but an LFO moves no rate.
#[test]
fn an_lfo_moves_another_lfos_rate() {
    let lfo = |shape: &str, hertz: f64| {
        let mut pairs = vec![(spec::SHAPE, Data::from(shape))];
        pairs.extend(at_hertz(hertz));
        settings(&pairs)
    };
    let slot = |source: &str, percent: i64| {
        Data::Map(vec![
            (spec::SOURCE.into(), source.into()),
            (spec::DESTINATION.into(), destination_word(Destination::Rate(0)).into()),
            (spec::AMOUNT.into(), Data::whole(percent)),
        ])
    };
    let cycles = |slots: Vec<Data>| {
        // The square at half a hertz holds at its top for its first second, the whole of the half second read.
        let half_hertz = 0.5;
        let specs = [lfo(spec::SINE, FAST_HERTZ), lfo(spec::SQUARE, half_hertz)];
        let mut bank = LfoBank::compiled(&specs, RATE).with_rate_routes(rate_routes(&slots));
        let half_second = HALF_SECOND;
        let mut rises_seen = 0;
        let mut done = 0;
        while done < half_second {
            let frames = MOST_FRAMES.min(half_second - done);
            bank.advance(0..frames, &no_controls(), &[[0.0; WEIGHTED_COUNT]; LFO_COUNT]);
            rises_seen += rises(&bank.now[0][..frames]);
            done += frames;
        }
        rises_seen
    };
    let one_octave = 50;
    let cycles_of_10_hertz_in_half_a_second = 5;
    let still = cycles(Vec::new());
    let doubled = cycles(vec![slot(source_word(Source::Lfo(1)), one_octave)]);
    assert!((still as i64 - cycles_of_10_hertz_in_half_a_second).abs() <= 1, "{still}");
    assert!((doubled as i64 - (still + still) as i64).abs() <= 1, "{doubled} against {still}");
    assert_eq!(cycles(vec![slot(spec::VELOCITY, one_octave)]), still);
}

/// A Smooth random LFO glides between its random values: no sample jumps as Sample & Hold's steps do.
#[test]
fn smooth_random_glides_where_sample_and_hold_steps() {
    let most_jump = |shape: &str| {
        let mut pairs = vec![(spec::SHAPE, Data::from(shape))];
        pairs.extend(at_hertz(FAST_HERTZ));
        let mut lfos = bank(&pairs);
        lfos.advance(0..MOST_FRAMES, &no_controls(), &[[0.0; WEIGHTED_COUNT]; LFO_COUNT]);
        lfos.now[0]
            .windows(PAIR)
            .take(MOST_FRAMES - 1)
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0, f64::max)
    };
    let gliding_step = 0.01;
    assert!(most_jump(spec::SMOOTH_RANDOM) < gliding_step, "{}", most_jump(spec::SMOOTH_RANDOM));
    assert!(most_jump(spec::SAMPLE_AND_HOLD) > gliding_step);
}

/// Two instruments' Sample & Hold LFOs step through values of their own, each seeded by its instrument's number.
#[test]
fn each_instruments_sample_and_hold_steps_its_own_way() {
    let (first, second) = (1, 2);
    let stepped = |number: u64| {
        let mut pairs = vec![(spec::SHAPE, Data::from(spec::SAMPLE_AND_HOLD))];
        pairs.extend(at_hertz(FAST_HERTZ));
        let mut lfos = bank(&pairs);
        lfos.seed(number);
        lfos.advance(0..MOST_FRAMES, &no_controls(), &[[0.0; WEIGHTED_COUNT]; LFO_COUNT]);
        lfos.now[0].clone()
    };
    assert_eq!(stepped(first), stepped(first));
    assert_ne!(stepped(first), stepped(second));
}

/// An LFO following the tempo runs a cycle a division of the beat: a quarter note at 120 is two cycles a second,
/// and doubling the tempo doubles it.
#[test]
fn a_tempo_lfo_follows_the_song_tempo() {
    const EIGHTH_SECOND: f64 = 0.125;
    let quarter = speed::DEFAULT_DIVISION;
    let mut lfos = bank(&[
        (spec::SHAPE, spec::SAW_UP.into()),
        (spec::SYNC, true.into()),
        (spec::DIVISION, Data::fraction(quarter)),
    ]);
    let cycles_in = |lfos: &mut LfoBank| {
        let before = lfos.lfos[0].as_ref().expect("an LFO").cycles;
        lfos.advance(
            0..(RATE * EIGHTH_SECOND) as usize,
            &no_controls(),
            &[[0.0; WEIGHTED_COUNT]; LFO_COUNT],
        );
        lfos.lfos[0].as_ref().expect("an LFO").cycles - before
    };
    let (cycles_a_second_at_120, doubled_tempo) = (2.0, 240.0);
    let at_120 = cycles_in(&mut lfos);
    assert!((at_120 - cycles_a_second_at_120 * EIGHTH_SECOND).abs() < EXACT, "{at_120}");
    lfos.set_tempo(doubled_tempo);
    let at_240 = cycles_in(&mut lfos);
    assert!((at_240 - (at_120 + at_120)).abs() < EXACT, "{at_240}");
}

/// An On play LFO stands still while playback is stopped and starts from zero when it starts from silence; a Never one
/// goes on from where it stood; a second player starting while one plays restarts nothing.
#[test]
fn on_play_starts_from_zero_and_never_goes_on() {
    let one_hertz = 1.0;
    let restarting = |restart: &str| {
        let mut pairs = vec![(spec::RESTART, Data::from(restart))];
        pairs.extend(at_hertz(one_hertz));
        settings(&pairs)
    };
    let mut lfos = LfoBank::compiled(&[restarting(spec::ON_PLAY), restarting(spec::NEVER)], RATE);
    let cycles = |lfos: &LfoBank, place: usize| lfos.lfos[place].as_ref().expect("an LFO").cycles;
    lfos.play_started();
    lfos.advance(0..MOST_FRAMES, &no_controls(), &[[0.0; WEIGHTED_COUNT]; LFO_COUNT]);
    let reached = cycles(&lfos, 1);
    lfos.play_started();
    assert!(cycles(&lfos, 0) > 0.0, "a second start while playing restarts nothing");
    lfos.play_stopped();
    lfos.play_stopped();
    assert!(!lfos.is_on(), "stopped, it stands still");
    lfos.play_started();
    assert_eq!(cycles(&lfos, 0), 0.0);
    assert_eq!(cycles(&lfos, 1), reached);
}

/// Fade in rises from nothing at the note's start to full at its time, smoothly, and is full at once with no fade.
#[test]
fn fade_in_eases_from_nothing_to_full() {
    let fade = 2.0;
    assert_eq!(faded_in(0.0, fade), 0.0);
    let (halfway, half_risen) = (fade / JUMP, HALF_CYCLE);
    assert_eq!(faded_in(halfway, fade), half_risen);
    assert_eq!(faded_in(fade, fade), 1.0);
    assert_eq!(faded_in(0.0, 0.0), 1.0);
    let fade_milliseconds = 2000;
    assert!(bank(&[(spec::FADE_IN, Data::whole(fade_milliseconds))]).fades()[0] == fade);
}

/// A Mod Matrix route from an LFO to a Snail's Slow weighting moves the path Slow takes, leaning it the whole time
/// where the route is Unipolar.
#[test]
fn an_lfo_routed_to_a_snails_weighting_moves_its_path() {
    let heard_seconds = 60.0;
    let (half_hertz, full_amount) = (0.5, 100);
    let specs =
        [Data::Map(vec![(spec::TYPE.into(), spec::SNAIL.into())]), settings(&at_hertz(half_hertz))];
    let route = Data::Map(vec![
        (spec::SOURCE.into(), source_word(Source::Lfo(1)).into()),
        (spec::DESTINATION.into(), destination_word(Destination::Weight(0, 0)).into()),
        (spec::AMOUNT.into(), Data::whole(full_amount)),
        (spec::POLARITY.into(), spec::UNIPOLAR.into()),
    ]);
    let slow_y = |slots: &[Data]| {
        let mut bank = LfoBank::compiled(&specs, RATE)
            .with_weight_routes(crate::synth::matrix::weight_routes(slots));
        let mut path = Vec::new();
        for _ in 0..(heard_seconds * RATE / MOST_FRAMES as f64) as usize {
            bank.advance(0..MOST_FRAMES, &no_controls(), &[[0.0; WEIGHTED_COUNT]; LFO_COUNT]);
            path.push(bank.snail_now[0][0][1]);
        }
        path
    };
    assert_ne!(slow_y(&[]), slow_y(&[route]));
}

/// What the newest note's routes move a Snail's weighting by, worked out once a chunk, glides into the Snail over about
/// 10 ms rather than stepping at the chunk's start: a sample after the move it has gone under a hundredth of the way,
/// about two thirds by 10 ms; and the bank an edit makes goes on from where the glide stood.
#[test]
fn a_snails_weighting_moved_by_the_newest_note_glides_there() {
    let specs = [Data::Map(vec![(spec::TYPE.into(), spec::SNAIL.into())])];
    let mut bank = LfoBank::compiled(&specs, RATE);
    let (unmoved, moved_by) = ([[0.0; WEIGHTED_COUNT]; LFO_COUNT], 1.0);
    let mut noted = unmoved;
    noted[0][0] = moved_by;
    bank.advance(0..MOST_FRAMES, &no_controls(), &unmoved);
    bank.advance(0..1, &no_controls(), &noted);
    let after_a_sample = bank.noted_glides[0][0].value();
    let (hardly_begun, near) = (0.01, 0.1);
    assert!(after_a_sample > 0.0 && after_a_sample < hardly_begun * moved_by, "{after_a_sample}");
    let glide_time = (GLIDE_SECONDS * RATE) as usize;
    bank.advance(1..glide_time, &no_controls(), &noted);
    let one_time_constant = 1.0 - (-1.0f64).exp();
    let by_the_glide = bank.noted_glides[0][0].value();
    assert!((by_the_glide - one_time_constant * moved_by).abs() < near, "{by_the_glide}");
    let mut edited = LfoBank::compiled(&specs, RATE);
    edited.carry(&bank);
    assert_eq!(edited.noted_glides[0][0].value(), by_the_glide);
}

#[test]
fn every_modulator_setting_keeps_what_is_set_leaves_its_start_out_and_refuses_past_its_limits() {
    for entry in REGISTRY {
        let editor = entry.editor;
        settings_keep_what_is_set_leave_their_start_out_and_refuse_past_their_limits(
            entry.name(),
            &editor,
        );
    }
}
