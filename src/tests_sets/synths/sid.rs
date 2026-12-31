// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The SID, played as playback writes its sound: a blank step of its Arpeggio is silent for its turn, which lasts the
//! frames its Speed gives at its Frame rate.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_tests_sound::sounds::list;
use llamatron_tests_sound::synth_playing::{
    energy_of, instrument, played, sound, text, typed, whole, RATE,
};

/// Every Speed, in frames a step, and every Frame rate, in frames a second.
const SPEEDS: std::ops::RangeInclusive<i128> = 1..=4;
const FRAME_RATES: [i128; 4] = [50, 60, 100, 200];
/// The frames a second the arpeggio counts where nothing sets it.
const FRAMES_A_SECOND: f64 = 50.0;
/// The frame of the note the test listens to, from 0: past the note's attack, and one the arpeggio's second step
/// plays on.
const HEARD_FRAME: usize = 5;
/// The share of a frame's samples left out at each end, so that what is heard is the frame's own step.
const FRAME_EDGE: f64 = 0.1;
/// How much quieter than its sounding frame a silent frame is, at the least.
const SILENT_SHARE: f64 = 0.01;
/// How loud the step after a blank sounds beside the same step with no blank before it, at the least.
const SOUNDING_AGAIN_SHARE: f64 = 0.5;

/// The energy of a frame of one note of the SID through no filter, its Arpeggio the steps given.
fn frame_energy(steps: Vec<Data>, frame: usize) -> f64 {
    turn_energy(&[(spec::ARPEGGIO, list(steps))], frame, RATE / FRAMES_A_SECOND)
}

/// The energy of a turn, each some samples long, of one note of the SID through no filter, with the settings given.
fn turn_energy(settings: &[(&'static str, Data)], turn: usize, turn_samples: f64) -> f64 {
    let mut oscillators = vec![(spec::TYPE, text(spec::SID))];
    oscillators.extend(settings.iter().cloned());
    let oscillators = sound(&oscillators);
    let voice = sound(&[(OSCILLATORS, oscillators), (SoundWords::FILTER, typed(spec::NONE))]);
    let playing = played(&instrument(voice));
    let start = (turn as f64 + FRAME_EDGE) * turn_samples;
    let end = (turn as f64 + 1.0 - FRAME_EDGE) * turn_samples;
    energy_of(&playing[start as usize..end as usize])
}

#[test]
fn a_blank_step_of_the_arpeggio_is_silent_for_its_frame() {
    let root = 0;
    let sounding = frame_energy(vec![whole(root), whole(root)], HEARD_FRAME);
    let blank = frame_energy(vec![whole(root), Data::Null], HEARD_FRAME);
    assert!(sounding > 0.0, "a step that is no blank sounds");
    assert!(
        blank < sounding * SILENT_SHARE,
        "the blank step's frame is silent: {blank} of {sounding}"
    );
    let next = HEARD_FRAME + 1;
    let after_the_blank = frame_energy(vec![whole(root), Data::Null], next);
    let unbroken = frame_energy(vec![whole(root), whole(root)], next);
    assert!(
        after_the_blank > unbroken * SOUNDING_AGAIN_SHARE,
        "the step after the blank sounds again"
    );
}

/// At every Speed and every Frame rate a blank step's turn lasts Speed's frames, silent, and the steps either side of it
/// sound.
#[test]
fn a_step_of_the_arpeggio_lasts_its_speeds_frames_at_the_frame_rate() {
    let blank_turn = 1;
    let every_speed = SPEEDS.flat_map(|speed| FRAME_RATES.map(|rate| (speed, rate)));
    for (speed, frame_rate) in every_speed {
        let settings = [
            (spec::ARPEGGIO, list(vec![whole(0), Data::Null, whole(0)])),
            (spec::ARPEGGIO_SPEED, whole(speed)),
            (spec::FRAME_RATE, whole(frame_rate)),
        ];
        let turn_samples = RATE * speed as f64 / frame_rate as f64;
        let energy = |turn: usize| turn_energy(&settings, turn, turn_samples);
        let blank = energy(blank_turn);
        for turn in [blank_turn - 1, blank_turn + 1] {
            let named = format!("Speed {speed}, Frame rate {frame_rate}, turn {turn}");
            assert!(blank < energy(turn) * SILENT_SHARE, "{named}");
        }
    }
}
