// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Values that move while a note sounds, as playback writes the sound and the engine plays it: each glides to its new
//! place, so that no move is heard as a click or a zipper.

use llamatron_backend::constants::wire::event::CONTROL;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::file_format::{FilterSharingWords, SoundWords};
use llamatron_synthesis::constants::spec::{self, ENVELOPES, FILTER_SHARING, OSCILLATORS};
use llamatron_synthesis::dsp::MAX_CC_VALUE;
use llamatron_tests::sounds::list;

use crate::synths::testing::{
    energy_of, engine_of, held_through_edit, instrument, rendered, route, sharpest_turn, sound,
    struck, text, turns_of_edit, whole, CHUNK, PITCH,
};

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

/// The settings of a held sine whose edits are tried: the Amp's Drive (a Transistor amp), Env 1's Sustain, the
/// Ladder's Cutoff, Resonance and Env amount (Env 2 holding at half), and Basic's Level, each as a page sets it.
#[derive(Clone, Copy)]
struct Tried {
    drive: i128,
    sustain: i128,
    cutoff: i128,
    resonance: i128,
    env_amount: i128,
    level: i128,
}

/// The tried settings an edit starts from.
const UNEDITED: Tried =
    Tried { drive: 0, sustain: 100, cutoff: 4000, resonance: 0, env_amount: 0, level: 100 };

/// Env 2's Sustain, which the Env amount sweeps the cutoff by.
const ENV2_SUSTAIN: i128 = 50;

/// How near the edited sound's energy at its end comes to the edit's sound played from the start.
const HEARD_WITHIN: f64 = 0.01;

/// The sharpest an edit's glide may turn a held note past CLICK_MARGIN times either sound alone, as a share of the turn
/// a cut from the old sound to the new makes: a resonant filter's own peak rings a little as its Resonance glides up in
/// 10 ms (five times either sound alone at full Resonance, thirteen thousand times less than a cut), which a slower
/// glide would not ring.
const CLICK_UNDER_CUT: f64 = 1e-3;

/// Basic's one sine through the tried settings, its filter each note's own and nothing tracking the key.
fn held_sine(tried: Tried) -> Instrument {
    let no_key_tracking = 0;
    let sine = sound(&[(spec::WAVEFORM, text(spec::SINE)), (spec::LEVEL, whole(tried.level))]);
    let oscillators = sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![sine]))]);
    let adsr =
        |sustain: i128| sound(&[(spec::TYPE, text(spec::ADSR)), (spec::SUSTAIN, whole(sustain))]);
    let filter = sound(&[
        (spec::TYPE, text(spec::LADDER)),
        (spec::CUTOFF, whole(tried.cutoff)),
        (spec::RESONANCE, whole(tried.resonance)),
        (spec::ENV_AMOUNT, whole(tried.env_amount)),
        (spec::KEY_TRACK, whole(no_key_tracking)),
    ]);
    let amp = sound(&[(spec::TYPE, text(spec::TRANSISTOR)), (spec::DRIVE, whole(tried.drive))]);
    instrument(sound(&[
        (OSCILLATORS, oscillators),
        (ENVELOPES, list(vec![adsr(tried.sustain), adsr(ENV2_SUSTAIN)])),
        (SoundWords::FILTER, filter),
        (FILTER_SHARING, text(FilterSharingWords::PER_NOTE)),
        (spec::AMP, amp),
    ]))
}

/// Each setting whose edit on a held note glides, by its name for a failure's message, with the settings it is edited
/// to.
fn gliding_edits() -> Vec<(&'static str, Tried)> {
    let (full, a_third, dark) = (100, 30, 150);
    vec![
        ("Amp Drive", Tried { drive: full, ..UNEDITED }),
        ("Env 1 Sustain", Tried { sustain: a_third, ..UNEDITED }),
        ("Cutoff", Tried { cutoff: dark, ..UNEDITED }),
        ("Resonance", Tried { resonance: full, ..UNEDITED }),
        ("Env amount", Tried { env_amount: full, ..UNEDITED }),
        ("Basic Level", Tried { level: a_third, ..UNEDITED }),
    ]
}

/// The Amp's Drive, Env 1's Sustain, the filter's Cutoff, Resonance and Env amount, and Basic's Level, each edited on a
/// held note, glide there: the note turns no sharper across the edit than CLICK_MARGIN times either sound alone, or a
/// thousandth of what a cut from the old sound to the new makes, where a cut clicks, and it ends sounding as the edited
/// sound does.
#[test]
fn each_setting_edited_on_a_held_note_glides_without_a_click() {
    let mut failures = Vec::new();
    for (name, edited) in gliding_edits() {
        let (before, after) = (held_sine(UNEDITED), held_sine(edited));
        let turns = turns_of_edit(&before, &after);
        if !turns.can_click() {
            failures.push(format!(
                "{name}: a cut would not click ({} against {})",
                turns.cut, turns.alone
            ));
        }
        if turns.clicks() && turns.across > CLICK_UNDER_CUT * turns.cut {
            failures.push(format!("{name}: {} against {} alone", turns.across, turns.alone));
        }
        let (played, alone) =
            (held_through_edit(&before, &after), held_through_edit(&after, &after));
        let end = played.len() - CHUNK..played.len();
        let (heard, edited_sound) = (energy_of(&played[end.clone()]), energy_of(&alone[end]));
        if (heard / edited_sound - 1.0).abs() > HEARD_WITHIN {
            failures
                .push(format!("{name}: ends at {heard} where the edit's sound is {edited_sound}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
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
