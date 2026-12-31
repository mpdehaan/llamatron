// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Glitch1, played as playback writes its sound: a hit that steals a voice fades the stolen one out.

use llamatron_core::data::Data;
use llamatron_music_theory::constants::units::PERFECT_FIFTH;
use llamatron_synthesis::constants::spec::{self, GLITCH_DRUM, OSCILLATORS};
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::synth_playing::{
    edit_turns, engine_of, instrument, rendered, sound, struck, text, whole, EditPlayings, PITCH,
    UNDER_THE_LIMITER,
};

/// An Attack past the pop and barely slow, so that only the tones sound.
const PLAIN_ATTACK: i128 = 70;
/// Harmonics at its most, which sounds many tones, in percent.
const FULL: i128 = 100;
/// How far above a first hit the second is struck, in half steps.
const FIFTH: f64 = PERFECT_FIFTH as f64;
const MODES: [&str; 4] = [spec::BENT, spec::METAL, spec::NORMAL, spec::ROLL];
/// A Wave among the waves, the pulses, the bits and the folds.
const WAVES: [i128; 4] = [0, 29, 64, 100];
/// The samples a voice is stolen at, an eighth of the test note's cycle apart (110 Hz at 48 kHz), so that one falls where
/// its waves are far from 0; and how many are played.
const STOLEN_AT: [usize; 4] = [4800, 4855, 4910, 4965];
const PLAYED_SAMPLES: i64 = 9600;

/// What the engine plays of notes struck on one voice of an instrument, each at a sample, its left side.
fn struck_at(played: &PlayedInstrument, notes: &[(usize, f64)]) -> Vec<f32> {
    let mut engine = engine_of(played);
    for (order, (sample, pitch)) in notes.iter().enumerate() {
        let mut event = struck(*pitch);
        event.sample = *sample as i64;
        event.order = order as u64;
        engine.schedule(event);
    }
    rendered(&mut engine, PLAYED_SAMPLES).0
}

/// Glitch1 playing many plain tones a hit in a Mode, its Wave at a percent, quiet enough that the output's limiter never
/// acts.
fn many_tones(mode: &str, wave: i128) -> PlayedInstrument {
    let oscillators: &[(&str, Data)] = &[
        (spec::TYPE, text(GLITCH_DRUM)),
        (spec::MODE, text(mode)),
        (spec::WAVE, whole(wave)),
        (spec::HARMONICS, whole(FULL)),
        (spec::ATTACK, whole(PLAIN_ATTACK)),
    ];
    instrument(sound(&[
        (OSCILLATORS, sound(oscillators)),
        (spec::VOLUME, whole(UNDER_THE_LIMITER)),
    ]))
}

/// In every Mode and at each part of the Wave, a hit struck while the last still sounds, a fifth above it, turns the sound
/// no sharper than either hit alone does, where cutting the last off would click.
#[test]
fn a_hit_that_steals_a_voice_does_not_click() {
    let mut can_click = 0;
    for mode in MODES {
        for wave in WAVES {
            let played = many_tones(mode, wave);
            let unstolen = struck_at(&played, &[(0, PITCH)]);
            for edit in STOLEN_AT {
                let second = (edit, PITCH + FIFTH);
                let turns = edit_turns(&EditPlayings {
                    edited: &struck_at(&played, &[(0, PITCH), second]),
                    unedited: &unstolen,
                    edited_alone: &struck_at(&played, &[second]),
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
