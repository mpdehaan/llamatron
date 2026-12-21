// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Growl, played as playback writes its sound: a note sounds through it, apart from the same note through every other
//! filter, and its output stage's step grits a quiet note at a low cutoff.

use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec::{self, OSCILLATORS};
use llamatron_synthesis::synth::filters::growl::constants::{NAME, UNEVEN};
use llamatron_synthesis::synth::filters::{self, NO_FILTER};
use llamatron_synthesis::synth::oscillators::frequency_of;
use llamatron_tests::sounds::list;

use crate::synths::testing::{
    differs, energy_of, energy_of_bin, held_for, instrument, mono, played, sound, text, typed,
    whole, RATE,
};

/// A note of the basic engine through a filter of a type at its defaults.
fn through(kind: &str) -> Vec<f32> {
    played(&instrument(sound(&[(SoundWords::FILTER, typed(kind))])))
}

/// A note sounds through Growl, and differs from the same note through each other filter.
#[test]
fn a_note_through_growl_sounds_apart_from_every_other_filter() {
    let growl = through(NAME);
    assert!(energy_of(&growl) > 0.0, "a note sounds through Growl");
    let others =
        filters::REGISTRY.iter().filter(|entry| entry.name != NAME && entry.name != NO_FILTER);
    for entry in others {
        assert!(differs(&growl, &through(entry.name)), "Growl against {}", entry.name);
    }
}

/// The quiet note the step is heard on, A0 at 27.5 Hz, a sine at the basic engine's level in percent; how long it
/// settles and is then heard, in seconds; the cutoffs, in hertz, at the bottom of the range and where the stage shows
/// no step; and how far its third harmonic stands from it at the least through the first, and at the most through
/// the second, in decibels.
const A_0: f64 = 21.0;
const QUIET_LEVEL: i128 = 2;
const SETTLING_SECONDS: f64 = 1.0;
const HEARD_SECONDS: f64 = 2.0;
const LOW_CUTOFF: i128 = 40;
const HIGH_CUTOFF: i128 = 1000;
const GRITTY_DECIBELS: f64 = -60.0;
const CLEAN_DECIBELS: f64 = -90.0;
const THIRD: f64 = 3.0;
const DECIBELS_A_POWER_DECADE: f64 = 10.0;

/// A quiet sine's third harmonic against it, in decibels, through a Growl at a cutoff with no Resonance, no Drive and
/// matched halves.
fn quiet_third_through(cutoff: i128) -> f64 {
    let sine = sound(&[(spec::WAVEFORM, text(spec::SINE)), (spec::LEVEL, whole(QUIET_LEVEL))]);
    let basic = sound(&[(spec::TYPE, text(spec::BASIC)), (OSCILLATORS, list(vec![sine]))]);
    let growl = sound(&[
        (spec::TYPE, text(NAME)),
        (spec::CUTOFF, whole(cutoff)),
        (spec::RESONANCE, whole(0)),
        (spec::DRIVE, whole(0)),
        (UNEVEN, whole(0)),
    ]);
    let quiet = instrument(sound(&[(OSCILLATORS, basic), (SoundWords::FILTER, growl)]));
    let (left, right) = held_for(&quiet, A_0, SETTLING_SECONDS + HEARD_SECONDS);
    // Whole seconds of a note of whole cycles, so that the fundamental leaks into no other bin.
    let mut heard = mono(&left, &right).split_off((SETTLING_SECONDS * RATE) as usize);
    heard.truncate((HEARD_SECONDS * RATE) as usize);
    let note = frequency_of(A_0);
    let ratio = energy_of_bin(&heard, THIRD * note) / energy_of_bin(&heard, note);
    DECIBELS_A_POWER_DECADE * ratio.log10()
}

/// A quiet low note through Growl at a cutoff of 40 Hz sounds the grit of its output stage's step, a third harmonic
/// over -60 dB, which through 1 kHz, where the stage shows no step, stays under -90 dB (3731 A).
#[test]
fn a_quiet_low_note_through_growl_at_a_low_cutoff_sounds_its_output_step() {
    let (gritty, clean) = (quiet_third_through(LOW_CUTOFF), quiet_third_through(HIGH_CUTOFF));
    assert!(gritty > GRITTY_DECIBELS, "through 40 Hz: {gritty:.1} dB");
    assert!(clean < CLEAN_DECIBELS, "through 1 kHz: {clean:.1} dB");
}
