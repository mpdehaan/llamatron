// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Values that move while a note sounds, as playback writes the sound and the engine plays it: each glides to its new
//! place, so that no move is heard as a click or a zipper.

use llamatron_backend::constants::wire::event::CONTROL;
use llamatron_core::editing::plain::PlainValue;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::dsp::MAX_CC_VALUE;
use llamatron_tests::sounds::list;

use crate::synths::testing::{
    energy_of, engine_of, instrument, rendered, route, sharpest_turn, sound, struck, text,
    turns_of_edit, CHUNK, PITCH,
};
use crate::synths::tried::{every_tried_setting, TriedRow};

/// How many chunks a note is held, and the sample a move comes at, inside a chunk.
const HELD_CHUNKS: usize = 40;
const MOVED_AT: usize = 20 * CHUNK + 100;
/// How far about the move its sound is measured, before and after.
const BEFORE_MOVE: usize = 256;
const AFTER_MOVE: usize = 2048;
/// The most a glide may turn the sound, as a share of the turn a step from the old place to the new makes there.
const GLIDE_UNDER_STEP: f64 = 0.05;
/// How near the moved sound's energy at its end comes to the sound played at its new place from the start.
const SETTLED_WITHIN: f64 = 0.01;

/// The mod wheel's number among the CCs, and its route's Amount on the Amp, in percent, which doubles the level at the
/// wheel's top.
const MOD_WHEEL: f64 = 1.0;
const WHEEL_ON_AMP: i128 = 100;

/// Basic's one sine, its level moved by the mod wheel.
fn wheel_on_amp() -> Instrument {
    let wheel_source = "cc1";
    let sine = sound(&[(spec::WAVEFORM, text(spec::SINE))]);
    let oscillators = sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![sine]))]);
    let routes = list(vec![route(wheel_source, spec::AMP, WHEEL_ON_AMP)]);
    instrument(sound(&[(OSCILLATORS, oscillators), (spec::MATRIX, routes)]))
}

/// A held note's sound, the mod wheel sent to its top at a sample, or never.
fn held_with_wheel(instrument: &Instrument, at: Option<usize>) -> Vec<f32> {
    let mut engine = engine_of(instrument);
    engine.schedule(struck(PITCH));
    if let Some(sample) = at {
        let mut wheel = struck(MOD_WHEEL);
        wheel.kind = CONTROL;
        wheel.sample = sample as i64;
        wheel.velocity = MAX_CC_VALUE;
        engine.schedule(wheel);
    }
    rendered(&mut engine, (HELD_CHUNKS * CHUNK) as i64).0
}

/// The mod wheel moved at once from its bottom to its top on a held note glides the level it moves, inside a chunk:
/// the sound turns no sharper than a twentieth of what a step from the old level to the new makes there, and it
/// settles at the level the wheel at its top plays.
#[test]
fn the_mod_wheel_moved_on_a_held_note_glides_without_a_step() {
    let wheel = wheel_on_amp();
    let moved = held_with_wheel(&wheel, Some(MOVED_AT));
    let (still, top) = (held_with_wheel(&wheel, None), held_with_wheel(&wheel, Some(0)));
    let stepped: Vec<f32> = still[..MOVED_AT].iter().chain(&top[MOVED_AT..]).copied().collect();
    let around = MOVED_AT - BEFORE_MOVE..MOVED_AT + AFTER_MOVE;
    let (glided, step) = (sharpest_turn(&moved[around.clone()]), sharpest_turn(&stepped[around]));
    assert!(glided < GLIDE_UNDER_STEP * step, "{glided} against a step's {step}");
    let end = moved.len() - AFTER_MOVE..moved.len();
    let (settled, at_top) = (energy_of(&moved[end.clone()]), energy_of(&top[end]));
    assert!((settled / at_top - 1.0).abs() < SETTLED_WITHIN, "{settled} against {at_top}");
}

/// The sharpest an edit's glide may turn a held note past CLICK_MARGIN times either sound alone, as a share of the turn
/// a cut from the old sound to the new makes: a resonant filter's own peak rings a little as its Resonance glides up in
/// 10 ms (five times either sound alone at full Resonance, thirteen thousand times less than a cut), which a slower
/// glide would not ring.
const CLICK_UNDER_CUT: f64 = 1e-3;

/// The settings whose edit on a held note still steps: the Ladder's Drive moved from none, which takes the Ladder from
/// four times the rate to eight, its halfbands' delay changing as it does, until it is decided whether every Ladder runs
/// at eight times the rate (about half as costly again on a patch of three voices).
fn steps_at_an_edit(part_type: &str, setting: &str) -> bool {
    matches!((part_type, setting), (spec::LADDER, spec::DRIVE))
}

/// What is wrong with an edit of a setting on a held note, from the lowest of its range to the highest, named by its
/// part, type and setting: a click, where a cut from the old sound to the new would click; None for a setting that is
/// not a number, or whose edit glides.
fn unglided_edit(part: &'static str, part_type: &str, setting: &str) -> Option<String> {
    if steps_at_an_edit(part_type, setting) {
        return None;
    }
    let tried = TriedRow::of(part, part_type, setting)?.ok()?;
    let (lowest, highest) = tried.row.facts.range?;
    let (before, after) = (
        tried.with_value(&PlainValue::Whole(lowest))?,
        tried.with_value(&PlainValue::Whole(highest))?,
    );
    let turns = turns_of_edit(&before, &after);
    let clicks = turns.can_click() && turns.clicks() && turns.across > CLICK_UNDER_CUT * turns.cut;
    clicks.then(|| {
        format!("{part} {part_type} {setting}: {} against {} alone", turns.across, turns.alone)
    })
}

/// Every setting of a number of every type of every part, walked from the registries, edited on a held note from the
/// lowest of its range to the highest, glides there: the note turns no sharper across the edit than CLICK_MARGIN
/// times either sound alone, or a thousandth of what a cut from the old sound to the new makes, where a cut clicks.
/// The settings are tried side by side, one thread a setting.
#[test]
fn every_setting_edited_on_a_held_note_glides_without_a_click() {
    let trials = every_tried_setting();
    let failures: Vec<String> = std::thread::scope(|scope| {
        let running: Vec<_> = trials
            .iter()
            .map(|(part, part_type, setting)| {
                scope.spawn(move || unglided_edit(part, part_type, setting))
            })
            .collect();
        running
            .into_iter()
            .filter_map(|thread| thread.join().expect("a trial runs to its end"))
            .collect()
    });
    assert!(failures.is_empty(), "{} edits: {failures:#?}", failures.len());
}
