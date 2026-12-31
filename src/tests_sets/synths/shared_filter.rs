// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A filter that the notes of a synth share, as playback writes the sound and the engine plays it: the Mod Matrix goes
//! on moving it for as long as any note sounds through it.

use llamatron_backend::constants::wire::event::NOTE_OFF;
use llamatron_backend::engine::EngineEvent;
use llamatron_core::data::Data;
use llamatron_synthesis::constants::file_format::{FilterSharingWords, SoundWords};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::matrix::Source;
use llamatron_tests_sound::sounds::{list, source_word};
use llamatron_tests_sound::synth_playing::{
    energy_apart, engine_of, instrument, rendered, route, sound, struck, text, whole, PITCH, RATE,
};

/// When the second note starts and is let go, when it has ended, and when the playing ends, in seconds.
const SECOND_STARTS: f64 = 0.1;
const SECOND_LET_GO: f64 = 0.15;
const SECOND_OVER: f64 = 0.5;
const PLAYED: f64 = 1.5;
const FIFTH: f64 = 7.0;

/// Two voices of Basic through one filter far down its range, which follows no key and no envelope.
fn two_voices_through_one_filter() -> Data {
    let (dark_cutoff, two_voices, none) = (300, 2, 0);
    let filter = sound(&[
        (spec::TYPE, text(spec::LADDER)),
        (spec::CUTOFF, whole(dark_cutoff)),
        (spec::KEY_TRACK, whole(none)),
        (spec::ENV_AMOUNT, whole(none)),
    ]);
    sound(&[
        (SoundWords::FILTER, filter),
        (spec::FILTER_SHARING, text(FilterSharingWords::SHARED)),
        (spec::VOICES, whole(two_voices)),
    ])
}

/// What sounds of a held note once a second has ended, both sides one after another: the second struck over it at a
/// pitch and let go, or, with no pitch, left out.
fn held_note_after(sound: &Data, second: Option<f64>) -> Vec<f32> {
    let mut engine = engine_of(&instrument(sound.clone()));
    engine.schedule(struck(PITCH));
    if let Some(pitch) = second {
        engine.schedule(EngineEvent { sample: (SECOND_STARTS * RATE) as i64, ..struck(pitch) });
        let let_go = (SECOND_LET_GO * RATE) as i64;
        engine.schedule(EngineEvent { sample: let_go, kind: NOTE_OFF, ..struck(pitch) });
    }
    let (left, right) = rendered(&mut engine, (PLAYED * RATE) as i64);
    let over = (SECOND_OVER * RATE) as usize;
    [&left[over..], &right[over..]].concat()
}

/// An LFO on the Cutoff goes on sweeping a held note once a newer one, let go before it, has ended: the held note
/// sounds from then on as it does with no other struck over it.
#[test]
fn an_lfo_goes_on_sweeping_a_held_note_once_a_newer_one_has_ended() {
    let whole_reach = 100;
    let still = two_voices_through_one_filter();
    let mut swept = still.clone();
    swept.set(spec::LFOS, list(vec![sound(&[(spec::ON, Data::Bool(true))])]));
    swept.set(
        spec::MATRIX,
        list(vec![route(source_word(Source::Lfo(0)), spec::CUTOFF, whole_reach)]),
    );
    let alone = held_note_after(&swept, None);
    let (much, hardly) = (0.1, 1e-4);
    assert!(energy_apart(&held_note_after(&still, None), &alone) > much, "the LFO sweeps it");
    let apart = energy_apart(&held_note_after(&swept, Some(PITCH + FIFTH)), &alone);
    assert!(apart < hardly, "and sweeps it on: {apart} apart");
}
