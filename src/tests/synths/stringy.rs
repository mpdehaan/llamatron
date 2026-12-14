// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Stringy, played as the tracker writes its sound: a new Stringy starts with the Chorus in String Ensemble, and a key
//! let go rings on through its Sustain.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec::{EFFECT, EFFECTS, OSCILLATORS};
use llamatron_synthesis::effects::chorus::constants as chorus;
use llamatron_synthesis::synth::oscillators::stringy::constants as stringy;
use llamatron_tests::sounds::sent_spec;

use crate::synths::testing::{
    energy_of, instrument, played, sound, typed, HELD_SECONDS, RATE, RINGING_SECONDS,
};

/// An instrument whose sound names Stringy and nothing else.
fn a_new_stringy() -> llamatron_model::objects::instrument::Instrument {
    instrument(sound(&[(OSCILLATORS, typed(stringy::NAME))]))
}

/// A sound that names only Stringy plays the Chorus in its first effect block, in String Ensemble, its circuit's own
/// speed and depth, at full Mix.
#[test]
fn a_new_stringy_starts_with_the_string_ensemble() {
    let spec = sent_spec(&a_new_stringy());
    let blocks = spec.get(EFFECTS).and_then(Data::as_list).unwrap_or_default();
    let first = blocks.first().expect("an effect block");
    assert_eq!(first.get(EFFECT).and_then(Data::as_str), Some(chorus::NAME));
    let circuit = first.get(chorus::CIRCUIT).and_then(Data::as_str);
    assert!(circuit.is_none_or(|circuit| circuit == chorus::STRING_ENSEMBLE));
}

/// A key let go keeps sounding through its Sustain, its own contour falling, rather than stopping at once.
#[test]
fn a_key_let_go_rings_through_its_sustain() {
    let playing = played(&a_new_stringy());
    let held = (HELD_SECONDS * RATE) as usize;
    let first_of_the_ringing = 0.25;
    let ringing = &playing[held..held + (RINGING_SECONDS * first_of_the_ringing * RATE) as usize];
    let heard = energy_of(&playing[..held]) / held as f64;
    let rung = energy_of(ringing) / ringing.len() as f64;
    let audible_share = 0.01;
    assert!(rung > heard * audible_share, "{rung} against {heard}");
}
