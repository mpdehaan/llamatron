// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar's presets as its tests play them, quiet enough that the output's limiter never acts, and what an instrument
//! plays of some notes.

use llamatron_core::data::Data;
use llamatron_model::objects::instrument::Instrument;
use llamatron_synthesis::constants::spec::{OSCILLATORS, VOLUME};
use llamatron_synthesis::synth::oscillators::guitar::constants::{NAME, PICK_NOISE};
use llamatron_synthesis::synth::oscillators::presets;
use llamatron_tests_sets::instruments::built_in;
use llamatron_tests_sound::played_instrument::PlayedInstrument;
use llamatron_tests_sound::synth_playing::{
    engine_of, rendered, schedule_notes, whole, NoteAtSample, UNDER_THE_LIMITER,
};

/// The presets that play with a pick, a fingertip, a tapping finger, a bass's fingertip, a muted thumb and a slapping
/// hand, as the Preset list names them.
pub(crate) const PICKED: &str = "Electric: Neck single coil";
pub(crate) const FINGERSTYLE: &str = "Electric: Neck single coil, fingerstyle";
pub(crate) const TAPPED: &str = "Electric: Bridge two coils, tapped";
pub(crate) const BASS_FINGERSTYLE: &str = "Bass: Round wound fingerstyle";
pub(crate) const BASS_MUTED_THUMB: &str = "Bass: Muted thumb";
pub(crate) const BASS_SLAPPED: &str = "Bass: Slap";

/// The Guitar's preset of a name, some of its oscillators' settings set.
fn preset_with(name: &str, own: &[(&str, Data)]) -> Instrument {
    let preset = presets(NAME).iter().find(|preset| preset.name() == name);
    let mut sound: Data = preset.expect("the preset").to_data();
    let mut oscillators = sound.get(OSCILLATORS).expect("its oscillators").clone();
    for (key, value) in own {
        oscillators.set(key, value.clone());
    }
    sound.set(OSCILLATORS, oscillators);
    sound.set(VOLUME, whole(UNDER_THE_LIMITER));
    built_in(sound)
}

/// The Guitar's preset of a name as it is.
pub(crate) fn preset_named(name: &str) -> Instrument {
    preset_with(name, &[])
}

/// The Guitar's preset of a name with no Pick noise, so that a string at rest sounds from its note on.
pub(crate) fn preset_without_pick_noise(name: &str) -> Instrument {
    preset_without_pick_noise_with(name, &[])
}

/// The Guitar's preset of a name with no Pick noise and settings of its own.
pub(crate) fn preset_without_pick_noise_with(name: &str, own: &[(&str, Data)]) -> Instrument {
    preset_with(name, &[&[(PICK_NOISE, whole(0))][..], own].concat())
}

/// What an instrument plays of some notes, up to a sample.
pub(crate) fn played(guitar: &PlayedInstrument, notes: &[NoteAtSample], end: usize) -> Vec<f32> {
    let mut engine = engine_of(guitar);
    schedule_notes(&mut engine, notes);
    rendered(&mut engine, end as i64).0
}
