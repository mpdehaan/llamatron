// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Amp as a person plays it: with Env 1 set to none, a plain gate on the note, as a gate patched straight into an
//! amp would be, its edges rounded just enough never to click.

use llamatron_model::objects::instrument::sound::Sound;
use llamatron_synthesis::constants::spec;

use crate::synths::testing::{
    energy_of, instrument, played, sound, text, with_sound, HELD_SECONDS, RATE,
};

/// With Env 1 set to none, a synth sounds while its note is held, rising over a few milliseconds rather than at once,
/// and is silent soon after its note is let go: on or off, never a click.
#[test]
fn a_note_with_no_envelope_sounds_while_held_and_stops_without_a_click() {
    let (edge_seconds, after_release_seconds) = (0.001, 0.01);
    let plain = instrument(sound(&[]));
    let ungated = Sound::of(&plain).with_part_value(spec::ENV1, spec::TYPE, text(spec::NONE));
    let playing = played(&with_sound(&plain, &ungated));
    let held = (HELD_SECONDS * RATE) as usize;
    let edge = (edge_seconds * RATE) as usize;
    let loudest = playing[..held].iter().fold(0.0f32, |most, value| most.max(value.abs()));
    assert!(energy_of(&playing[held / 2..held]) > 0.0, "the held note sounds");
    let first = playing[..edge].iter().fold(0.0f32, |most, value| most.max(value.abs()));
    let half = 0.5;
    assert!(first < loudest * half, "it rises, not at once: {first} of {loudest}");
    let silent_from = held + (after_release_seconds * RATE) as usize;
    assert_eq!(energy_of(&playing[silent_from..]), 0.0, "silent after its release");
}
