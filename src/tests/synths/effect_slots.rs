// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's effect slots edited while a note plays, as playback writes their sound and the engine takes each
//! edit: Bypass fades an effect out and in, and a slot moved onto another plays on, neither with a click.

use llamatron_backend::constants::wire::event::NOTE_ON;
use llamatron_backend::engine::{AudioEngine, EngineEvent};
use llamatron_backend::instrument::patch::Patch;
use llamatron_core::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{self, BYPASS, EFFECT, EFFECTS, OSCILLATORS};
use llamatron_synthesis::dsp::MAX_VELOCITY;
use llamatron_synthesis::effects::{chorus, multitap};
use llamatron_synthesis::synth::sound::SynthSound;
use llamatron_tests::sounds::{list, sent_spec};

use crate::synths::testing::{instrument, sound, text, whole, CHUNK, PITCH, RATE, VELOCITY};

/// How many chunks are played before the edit, and in all.
const CHUNKS_BEFORE: usize = 40;
const CHUNKS: usize = 80;
/// How far before and after the edit a click is looked for, in samples: past the longest fade.
const BEFORE_EDIT: usize = 256;
const AFTER_EDIT: usize = 2048;
/// How much sharper than either sound alone the sound across an edit may turn: a fade's blend of the two, and the
/// echoes and copies its effects then ring with, stay within it; a cut from one to the other does not.
const CLICK_MARGIN: f64 = 3.0;
/// The cuts from one sound to the other tried at and after the edit, an eighth of the test note's cycle apart (110 Hz
/// at 48 kHz), so that one falls where the two sounds stand apart, whatever phase the note started at.
const CUTS: usize = 4;
const CUT_SPACING: usize = 55;
/// The weights of four samples in a row whose sum is their third difference.
const THIRD_DIFFERENCE: [f32; 4] = [-1.0, 3.0, -3.0, 1.0];

/// Basic's one sine through effect slots, each a block's data.
fn sine_through(blocks: Vec<Data>) -> Data {
    let sine = sound(&[(spec::WAVEFORM, text(spec::SINE))]);
    let oscillators = sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![sine]))]);
    sound(&[(OSCILLATORS, oscillators), (EFFECTS, list(blocks))])
}

/// A slot holding an effect at full Mix, its Bypass as given.
fn slot(effect: &str, bypass: bool) -> Data {
    let full_mix = 100;
    sound(&[(EFFECT, text(effect)), (spec::MIX, whole(full_mix)), (BYPASS, Data::Bool(bypass))])
}

/// A note held while one instrument plays, and the edit that makes it another taken by the engine partway, sample by
/// sample.
fn played_across(before: &Instrument, after: &Instrument) -> Vec<f32> {
    let mut engine = AudioEngine::new(RATE, None);
    engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(before), RATE)));
    let velocity = VELOCITY * MAX_VELOCITY;
    let (sample, order, kind, instrument, pitch) = (0, 0, NOTE_ON, 0, PITCH);
    engine.schedule(EngineEvent { sample, order, kind, instrument, pitch, velocity, hit: None });
    let (mut left, mut right) = (vec![0.0; CHUNK], vec![0.0; CHUNK]);
    let mut out = Vec::new();
    for chunk in 0..CHUNKS {
        if chunk == CHUNKS_BEFORE {
            engine.set_instrument(0, Box::new(Patch::compiled(&sent_spec(after), RATE)));
        }
        engine.render((chunk * CHUNK) as i64, &mut left, &mut right);
        out.extend_from_slice(&left);
    }
    out
}

/// The sharpest turn of a playing about the edit: its largest third difference there, which a slow tone and its
/// echoes hardly move and a cut from one sound to another moves by its whole jump.
fn sharpest_turn(playing: &[f32]) -> f64 {
    let edit = CHUNKS_BEFORE * CHUNK;
    let around = &playing[edit - BEFORE_EDIT..edit + AFTER_EDIT];
    let turn = |samples: &[f32]| {
        let weighted = samples.iter().zip(THIRD_DIFFERENCE).map(|(sample, weight)| sample * weight);
        f64::from(weighted.sum::<f32>().abs())
    };
    around.windows(THIRD_DIFFERENCE.len()).map(turn).fold(0.0, f64::max)
}

/// An edit made while a note plays makes no click: across it the sound turns no sharper than either sound alone does
/// there, or the sound it passes through, while a cut from one sound to the other about the edit would.
fn assert_no_click(before: &Instrument, after: &Instrument, passed: Option<&Instrument>) {
    let edited = played_across(before, after);
    let (unedited, edited_alone) = (played_across(before, before), played_across(after, after));
    let passed = passed.map_or(0.0, |passed| sharpest_turn(&played_across(passed, passed)));
    let alone = sharpest_turn(&unedited).max(sharpest_turn(&edited_alone)).max(passed);
    let edit = CHUNKS_BEFORE * CHUNK;
    let cut_at = |place: usize| -> Vec<f32> {
        unedited[..place].iter().chain(&edited_alone[place..]).copied().collect()
    };
    let at_a_cut =
        (0..CUTS).map(|cut| sharpest_turn(&cut_at(edit + cut * CUT_SPACING))).fold(0.0, f64::max);
    let across = sharpest_turn(&edited);
    assert!(at_a_cut > alone * CLICK_MARGIN, "a cut clicks: {at_a_cut} against {alone}");
    assert!(across <= alone * CLICK_MARGIN, "{across} against {alone} alone");
}

/// Bypass switched on while a note plays fades the echoes out, and switched off fades them in, with no click.
#[test]
fn bypass_toggled_while_a_note_plays_fades_without_a_click() {
    let echoes = multitap::constants::NAME;
    let on = instrument(sine_through(vec![slot(echoes, false)]));
    let bypassed = instrument(sine_through(vec![slot(echoes, true)]));
    assert_no_click(&on, &bypassed, None);
    assert_no_click(&bypassed, &on, None);
}

/// FX 1's echoes dropped on FX 2's Chorus while a note plays swap places with it, the two fading out in the old order
/// to the sound with both bypassed and in again in the new, with no click.
#[test]
fn a_slot_moved_while_a_note_plays_makes_no_click() {
    let (echoes, chorus) = (multitap::constants::NAME, chorus::constants::NAME);
    let before = sine_through(vec![slot(echoes, false), slot(chorus, false)]);
    let bypassed = instrument(sine_through(vec![slot(echoes, true), slot(chorus, true)]));
    let mut moved = SynthSound::from_data(&before);
    let (first, second) = (1, 2);
    moved.swap_effect_blocks(first, second);
    let (before, moved) = (instrument(before), instrument(moved.to_data()));
    assert_no_click(&before, &moved, Some(&bypassed));
}
