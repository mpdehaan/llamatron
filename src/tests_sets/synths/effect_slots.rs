// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An instrument's effect slots edited while a note plays, as playback writes their sound and the engine takes each
//! edit: Bypass fades an effect out and in, and a slot moved onto another plays on, neither with a click.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec::{self, BYPASS, EFFECT, EFFECTS, OSCILLATORS};
use llamatron_synthesis::effects::{chorus, multitap};
use llamatron_synthesis::synth::sound::SynthSound;
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::sounds::list;
use llamatron_tests_sound::synth_playing::{
    held_through_edit, instrument, sharpest_turn_about, sound, text, turns_of_edit, whole,
    EDITED_AT,
};

/// Basic's one sine through effect slots, each a block's data.
pub(super) fn sine_through(blocks: Vec<Data>) -> Data {
    let sine = sound(&[(spec::WAVEFORM, text(spec::SINE))]);
    let oscillators = sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![sine]))]);
    sound(&[(OSCILLATORS, oscillators), (EFFECTS, list(blocks))])
}

/// A slot holding an effect at full Mix, its Bypass as given.
fn slot(effect: &str, bypass: bool) -> Data {
    let full_mix = 100;
    sound(&[(EFFECT, text(effect)), (spec::MIX, whole(full_mix)), (BYPASS, Data::Bool(bypass))])
}

/// An edit made while a note plays makes no click: across it the sound turns no sharper than either sound alone does
/// there, or the sound it passes through, while a cut from one sound to the other about the edit would.
fn assert_no_click(
    before: &PlayedInstrument,
    after: &PlayedInstrument,
    passed: Option<&PlayedInstrument>,
) {
    let mut turns = turns_of_edit(before, after);
    let passed = passed
        .map_or(0.0, |passed| sharpest_turn_about(&held_through_edit(passed, passed), EDITED_AT));
    turns.alone = turns.alone.max(passed);
    assert!(turns.can_click(), "a cut clicks: {} against {}", turns.cut, turns.alone);
    assert!(!turns.clicks(), "{} against {} alone", turns.across, turns.alone);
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
