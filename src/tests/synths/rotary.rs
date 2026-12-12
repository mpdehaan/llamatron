// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rotary, played as the tracker writes its sound: every kind of source moves its speed.

use llamatron_backend::instrument::patch::voice::Voice;
use llamatron_backend::instrument::patch::Patch;
use llamatron_model::file::constants::file_format::TrackWords;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{EFFECT, EFFECTS, LFOS};
use llamatron_synthesis::constants::{file_format, spec};
use llamatron_synthesis::effects::knobs::Knob;
use llamatron_synthesis::effects::rotary;
use llamatron_synthesis::synth::matrix::offered::offered;
use llamatron_synthesis::synth::matrix::Destination;
use llamatron_tests::sounds::{list, DRUMS_FROM};
use llamatron_tracker::playback::instrument_sound::Sound;

use crate::synths::testing::{
    differs, first_note, instrument, route, sound, text, whole, CHUNK, HELD_SECONDS, RATE,
};

/// A stopped Rotary in the second block, the first one empty, and one route to a block's speed.
fn rotary_moved_by(source: &str, destination: &str) -> Instrument {
    let whole_amount = 100;
    let empty = sound(&[(EFFECT, text(spec::NONE))]);
    let rotary = sound(&[
        (EFFECT, text(spec::ROTARY)),
        (rotary::constants::SPEED, whole(i128::from(rotary::constants::STOP))),
    ]);
    let quick_lfo = sound(&[(spec::SHAPE, text(spec::SQUARE))]);
    instrument(sound(&[
        (EFFECTS, list(vec![empty, rotary])),
        (LFOS, list(vec![quick_lfo])),
        (spec::MATRIX, list(vec![route(source, destination, whole_amount)])),
    ]))
}

/// What an instrument plays of a held note with a MIDI CC at its highest.
fn held_under_a_cc(instrument: &Instrument, control: usize) -> Vec<f32> {
    let highest = 127.0;
    let spec =
        llamatron_tracker::playback::sound_spec::synth_spec(&Sound::of(instrument), DRUMS_FROM);
    let mut patch = Patch::compiled(&spec, RATE);
    patch.set_control(control, highest);
    let mut voice = Voice::new(first_note());
    patch.begin(&mut voice);
    let mut out = Vec::new();
    for chunk in 0..(HELD_SECONDS * RATE) as usize / CHUNK {
        patch.ready(CHUNK);
        patch.buffer[..CHUNK].fill(0.0);
        patch.play(&mut voice, (chunk * CHUNK) as i64, CHUNK);
        patch.finish(CHUNK);
        out.extend_from_slice(&patch.buffer[..CHUNK]);
    }
    out
}

/// The places of the first and second effect blocks.
const FIRST: usize = 0;
const SECOND: usize = 1;

/// The word of the destination that moves the Speed of a block's Rotary, as the Mod Matrix offers it.
fn speed_of_block(block: usize) -> String {
    let moves = Destination::Knob(block, Knob::Speed);
    let offer = offered().iter().find(|offer| offer.moves == moves);
    offer.expect("a block's Speed offered").word.clone()
}

/// A route from a note's source or the whole instrument's moves the speed of the Rotary in its own block, and a route
/// to another block's speed moves nothing.
#[test]
fn every_kind_of_source_moves_a_rotarys_speed() {
    let control = 1;
    let still = held_under_a_cc(&rotary_moved_by(spec::NONE, &speed_of_block(SECOND)), control);
    let sources = [
        TrackWords::VELOCITY.to_string(),
        file_format::SoundPart::ENV1.to_string(),
        spec::LFO1.to_string(),
        format!("{}{control}", spec::CC),
    ];
    for source in sources {
        let moved = held_under_a_cc(&rotary_moved_by(&source, &speed_of_block(SECOND)), control);
        assert!(differs(&still, &moved), "{source} moves the speed");
        let other = held_under_a_cc(&rotary_moved_by(&source, &speed_of_block(FIRST)), control);
        assert!(!differs(&still, &other), "{source} moves no other block");
    }
}
