// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Texture Space measured alone: its level never climbs, Hold leaves the tail's level as it was, and the tail ends.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::word::ClosedSet;

use super::*;
use crate::dsp::resample::StereoPair;
use crate::dsp::testing::{rms, sine, RATE, SECOND, TENTH_SECOND};
use crate::dsp::{Random, DECIBELS_A_POWER_DECADE, HALF, PERCENT};
use crate::effects::knobs::{Knob, KNOB_COUNT};

/// How many windows the level is read over a second.
const WINDOWS_A_SECOND: usize = 4;
const WINDOW: usize = SECOND / WINDOWS_A_SECOND;
const SEED: u64 = 7;
/// Full Shimmer, in percent.
const FULL: i64 = PERCENT as i64;

/// Texture Space with the settings given and every other at its default, seeded.
fn space(pairs: &[(&str, Data)]) -> TextureSpace {
    let data = Data::map_of(pairs.to_vec());
    let mut space = TextureSpace::compiled(&TextureSpaceEffect::from_data(&data), RATE);
    space.seed(SEED);
    space
}

/// A Decay's value, in milliseconds.
fn decay(milliseconds: i64) -> (&'static str, Data) {
    (constants::DECAY, Data::whole(milliseconds))
}

/// What it plays on each side for a sound fed into both sides, sample by sample.
fn played(
    space: &mut TextureSpace,
    samples: usize,
    mut sound: impl FnMut(usize) -> f64,
) -> Vec<StereoPair> {
    (0..samples)
        .map(|place| {
            let sample = sound(place);
            space.process(StereoPair { left: sample, right: sample })
        })
        .collect()
}

/// Silence, a sample at a time.
fn silence(_place: usize) -> f64 {
    0.0
}

/// A second of seeded noise at half scale, then silence.
fn second_of_noise() -> impl FnMut(usize) -> f64 {
    let mut random = Random::new(SEED);
    move |place| if place < SECOND { HALF * random.between(-1.0, 1.0) } else { 0.0 }
}

/// The left side of a playing.
fn left_of(playing: &[StereoPair]) -> Vec<f32> {
    playing.iter().map(|sides| sides.left as f32).collect()
}

/// Each window's level over both sides, in decibels: the mean of their powers.
fn window_levels(playing: &[StereoPair], window: usize) -> Vec<f64> {
    let sides = 2;
    playing
        .chunks(window)
        .map(|frame| {
            let power: f64 =
                frame.iter().map(|pair| pair.left * pair.left + pair.right * pair.right).sum();
            DECIBELS_A_POWER_DECADE * (power / (sides * frame.len()) as f64).log10()
        })
        .collect()
}

/// How far the Mod Matrix moves Hold to switch it on, and to leave it off.
const HOLD_ON: f64 = 1.0;
const HOLD_OFF: f64 = 0.0;

/// The knobs with Hold moved by the Mod Matrix, and no other.
fn hold_moved(amount: f64) -> [f64; KNOB_COUNT] {
    let mut moves = [0.0; KNOB_COUNT];
    moves[Knob::Hold.index()] = amount;
    moves
}

/// Hold leaves the tail's level for 30 s within a decibel of where it was a second after Hold went on, while the sound
/// goes on moving; let go, it decays again.
#[test]
fn hold_leaves_the_tails_level_as_it_was_while_it_moves_and_off_it_decays() {
    let short_decay = 3_000;
    let mut space = space(&[decay(short_decay)]);
    played(&mut space, SECOND, second_of_noise());
    space.move_knobs(&hold_moved(HOLD_ON));
    let (held_seconds, later_second, let_go_seconds) = (30, 20, 4);
    let held = played(&mut space, held_seconds * SECOND, silence);
    let levels = window_levels(&held, SECOND);
    let start = levels[1];
    let near = 1.0;
    for (second, level) in levels.iter().enumerate().skip(1) {
        assert!((level - start).abs() < near, "{level:.2} dB at {second} s, {start:.2} at first");
    }
    let first = left_of(&held[SECOND..SECOND + TENTH_SECOND]);
    let later_start = later_second * SECOND;
    let later = left_of(&held[later_start..later_start + TENTH_SECOND]);
    let apart: Vec<f32> = first.iter().zip(&later).map(|(one, other)| one - other).collect();
    assert!(rms(&apart) > rms(&first) * HALF, "the held sound moves");
    space.move_knobs(&hold_moved(HOLD_OFF));
    let let_go = window_levels(&played(&mut space, let_go_seconds * SECOND, silence), SECOND);
    let most_fallen = 30.0;
    let fallen = start - let_go[let_go.len() - 1];
    assert!(fallen > most_fallen, "{fallen:.1} dB fallen");
}

/// At every interval and at full shimmer, at the least size and the longest decay, the level never climbs more than a
/// decibel above what it was when the sound stopped, read a quarter second at a time; and with the hold switched on
/// and off every second under input at twice full scale, every sample stays finite and under 100.
#[test]
fn the_level_never_climbs_and_the_tail_stays_bounded() {
    let (longest_decay, least_size) = (120_000, 5);
    let shimmering = |interval: &str| {
        space(&[
            decay(longest_decay),
            (constants::SHIMMER, Data::whole(FULL)),
            (constants::INTERVAL, Data::from(interval)),
            (constants::SIZE, Data::whole(least_size)),
        ])
    };
    let (run, climb) = (20, 1.0);
    for interval in ShimmerInterval::WORDS {
        let mut space = shimmering(interval);
        let levels = window_levels(&played(&mut space, run * SECOND, second_of_noise()), WINDOW);
        let stopped = levels[WINDOWS_A_SECOND];
        let highest = levels[WINDOWS_A_SECOND..].iter().copied().fold(f64::MIN, f64::max);
        assert!(highest < stopped + climb, "{interval}: {highest:.1} dB over {stopped:.1}");
    }
    let mut space = shimmering(constants::OCTAVE_UP);
    let (twice_full, high_hertz, low_hertz, bound) = (2.0, 1_000.0, 97.0, 100.0);
    let loud =
        |place: usize| sine(high_hertz, twice_full, place) + sine(low_hertz, twice_full, place);
    for second in 0..run {
        let every_other = 2;
        let hold = if second.is_multiple_of(every_other) { HOLD_ON } else { HOLD_OFF };
        space.move_knobs(&hold_moved(hold));
        for sides in played(&mut space, SECOND, |place| loud(place + second * SECOND)) {
            assert!(sides.left.is_finite() && sides.left.abs() < bound, "{}", sides.left);
        }
    }
}

/// From rest, silence in gives exact silence out, at the defaults, held and at full shimmer; after a sound, the tail
/// falls under 120 dB down once it ends.
#[test]
fn silence_stays_silent_and_a_tail_ends() {
    for pairs in [
        vec![],
        vec![(constants::HOLD, Data::Bool(true))],
        vec![(constants::SHIMMER, Data::whole(FULL))],
    ] {
        let mut space = space(&pairs);
        let playing = played(&mut space, SECOND, silence);
        assert!(playing.iter().all(|sides| sides.left == 0.0 && sides.right == 0.0));
    }
    let (one_second, run, unheard) = (1_000, 4, -120.0);
    let mut space = space(&[decay(one_second)]);
    let levels = window_levels(&played(&mut space, run * SECOND, second_of_noise()), WINDOW);
    let last = levels[levels.len() - 1];
    assert!(last < unheard, "{last:.1} dB");
}
