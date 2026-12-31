// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Vactrol as a person plays it, as Env 1 opening the Amp: a soft note's tail stays quieter than a hard one's,
//! and a short flash falls away sooner than a long-lit cell, as far as Memory reaches.

use llamatron_backend::instrument::patch::voice::{NoteStart, Voice};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec::{self, ENVELOPES, OSCILLATORS};
use llamatron_tests_sound::sounds::{list, sent_spec};
use llamatron_tests_sound::synth_playing::{
    energy_of, first_note, instrument, sound, text, typed, whole, CHUNK, RATE,
};

/// The Vactrol's slow cell's Fall in seconds (its default Response of 67%), how long a window of the tail is measured
/// over, and the Memory at its ends.
const SLOW_CELL_FALL: f64 = 0.25;
const WINDOW_SECONDS: f64 = 0.02;
const FLASH_SECONDS: f64 = 0.002;
const FULL_MEMORY: i128 = 100;
const NO_MEMORY: i128 = 0;

/// The basic engine with Env 1 a Vactrol lit while the key is held, at a Memory.
fn gated_vactrol(memory: i128) -> Data {
    let vactrol = sound(&[
        (spec::TYPE, text(spec::VACTROL)),
        (spec::TRIGGER, text(spec::GATE)),
        (spec::MEMORY, whole(memory)),
    ]);
    sound(&[(OSCILLATORS, typed(spec::BASIC)), (ENVELOPES, list(vec![vactrol]))])
}

/// The basic engine with Env 1 a Vactrol struck by its default flash, at a Memory.
fn flashed_vactrol(memory: i128) -> Data {
    let vactrol = sound(&[(spec::TYPE, text(spec::VACTROL)), (spec::MEMORY, whole(memory))]);
    sound(&[(OSCILLATORS, typed(spec::BASIC)), (ENVELOPES, list(vec![vactrol]))])
}

/// One note of a sound at a velocity, held for a time and rung out a second, sample by sample.
fn played_at(sound: &Data, velocity: f64, held_seconds: f64) -> Vec<f32> {
    let mut patch = Patch::compiled(&sent_spec(&instrument(sound.clone())), RATE);
    let (held, length) = ((held_seconds * RATE) as i64, ((held_seconds + 1.0) * RATE) as i64);
    let mut voice = Voice::new(NoteStart { level: velocity, ..first_note() });
    patch.begin(&mut voice);
    let mut out = Vec::new();
    let mut start = 0;
    while start < length {
        let frames = CHUNK.min((length - start) as usize);
        if start + frames as i64 > held && voice.release_at.is_none() {
            voice.release_at = Some(held);
        }
        patch.ready(frames);
        patch.buffer[..frames].fill(0.0);
        patch.play(&mut voice, start, frames);
        patch.finish(frames);
        out.extend_from_slice(&patch.buffer[..frames]);
        start += frames as i64;
    }
    out
}

/// How loud a playing is over a short window from a time on, in seconds: its energy there.
fn loudness_at(playing: &[f32], seconds: f64) -> f64 {
    let from = (seconds * RATE) as usize;
    energy_of(&playing[from..from + (WINDOW_SECONDS * RATE) as usize])
}

/// A note at full velocity and one at half, each held a second, stand apart one Fall time after their release by
/// about what the cell's light gives, 1.5 apart in light, its square in energy, where the cell of a pure hyperbola
/// brought them to 1.1.
#[test]
fn a_soft_notes_tail_stays_quieter_than_a_hard_ones() {
    let (held, hard, soft) = (1.0, 1.0, 0.5);
    let tail_at = held + SLOW_CELL_FALL;
    let sound = gated_vactrol(NO_MEMORY);
    let apart = (loudness_at(&played_at(&sound, hard, held), tail_at)
        / loudness_at(&played_at(&sound, soft, held), tail_at))
    .sqrt();
    let (least, most) = (1.35, 1.75);
    assert!(apart > least && apart < most, "a hard and a soft note's tails apart by {apart}");
}

/// A flash of the Vactrol's default 2 ms barely fills its cell's traps, so at full Memory its tail one Fall time on is
/// quieter than at Memory 0, where how long the cell was lit is forgotten; a note held a second fills them, and
/// sounds alike at both.
#[test]
fn a_short_flash_falls_away_sooner_as_far_as_memory_reaches() {
    let (key_held, long) = (0.1, 1.0);
    let full_velocity = 1.0;
    // A flash lights the cell for its own time, whatever the key; Gate for as long as the key is held.
    let flash = |memory: i128| {
        let playing = played_at(&flashed_vactrol(memory), full_velocity, key_held);
        loudness_at(&playing, FLASH_SECONDS + SLOW_CELL_FALL)
    };
    let held = |memory: i128| {
        let playing = played_at(&gated_vactrol(memory), full_velocity, long);
        loudness_at(&playing, long + SLOW_CELL_FALL)
    };
    let louder = 1.5;
    let (forgetting, remembering) = (flash(NO_MEMORY), flash(FULL_MEMORY));
    assert!(
        forgetting > louder * remembering,
        "a flash's tail: {forgetting} at Memory 0, {remembering} at 100"
    );
    let (forgetting, remembering) = (held(NO_MEMORY), held(FULL_MEMORY));
    let alike = 0.01;
    assert!(
        (forgetting / remembering - 1.0).abs() < alike,
        "a held note's: {forgetting}, {remembering}"
    );
}
