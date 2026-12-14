// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chorus, played as the tracker writes its sound: the String Ensemble wavers a held note's pitch about its own.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{EFFECT, EFFECTS, OSCILLATORS};
use llamatron_synthesis::effects::chorus::constants;
use llamatron_tests::sounds::list;

use crate::synths::testing::{differs, instrument, played, sound, text, HELD_SECONDS, RATE};

/// Basic's one sine, alone or through the String Ensemble at full Mix.
fn sine_through(effects: Vec<Data>) -> Vec<f32> {
    let sine = sound(&[(spec::WAVEFORM, text(spec::SINE))]);
    let oscillators = sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![sine]))]);
    played(&instrument(sound(&[(OSCILLATORS, oscillators), (EFFECTS, list(effects))])))
}

/// How long the lines' first copies take to come through, in seconds.
const SETTLED_SECONDS: f64 = 0.1;

/// How many times the held part of a playing crosses zero upward, from a tenth of a second in, once the lines' first
/// copies have come through.
fn crossings_while_held(playing: &[f32]) -> usize {
    let (settled, held) = ((RATE * SETTLED_SECONDS) as usize, (HELD_SECONDS * RATE) as usize);
    let pair = 2;
    playing[settled..held].windows(pair).filter(|pair| pair[0] < 0.0 && pair[1] >= 0.0).count()
}

/// A held sine through the String Ensemble changes its sound but not its pitch: it crosses zero as often as the dry sine
/// does, the lines bending it up as much as down.
#[test]
fn the_string_ensemble_wavers_a_note_about_its_own_pitch() {
    let dry = sine_through(Vec::new());
    let ensemble = sound(&[(EFFECT, text(constants::NAME))]);
    let wet = sine_through(vec![ensemble]);
    assert!(differs(&dry, &wet));
    let stray = 1;
    let (dry_crossings, wet_crossings) = (crossings_while_held(&dry), crossings_while_held(&wet));
    assert!(
        dry_crossings.abs_diff(wet_crossings) <= stray,
        "{dry_crossings} against {wet_crossings}"
    );
}
