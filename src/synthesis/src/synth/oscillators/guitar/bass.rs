// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Bass mode: an electric bass of four or five wound strings on a 34-inch scale, fretted or fretless, heard
//! through a split single coil, its low half under the lower strings nearer the neck (the notes' FRETLESS_BASS.md,
//! sections 1 and 2, and its afterword: the strings and pickup the user chose by ear).

use llamatron_core::editing::described::HasSettings as _;

use super::electric::{PickupCircuit, PickupParts, PickupPlaces, PickupType};
use super::resting_hand::RingLaw;
use super::settings::{GuitarOscillators, ModeTable};
use super::strings::{wound_strung, StringPhysics, WoundGauge};
use super::touches::BASS_TECHNIQUES;
use super::{
    text, BASS_PLAYED_WITH, BASS_RING_TIME, BASS_STRINGS, BASS_TUNING, FRETLESS, MWAH, TONE,
};

/// The scale length, from the nut to the bridge, in meters: 34 inches.
const BASS_SCALE: f64 = 0.864;
/// A bass string is pulled about twice as far as a guitar's.
const BASS_PULL: f64 = 2.0;
/// A medium round-wound set's gauges, from the highest string (G) down to a fifth string's low B, in meters; the
/// cores below the highest string's are approximate.
const GAUGES: &[WoundGauge] = &[
    WoundGauge { outer: 0.00114, core: 0.00043 },
    WoundGauge { outer: 0.00165, core: 0.00055 },
    WoundGauge { outer: 0.00216, core: 0.00065 },
    WoundGauge { outer: 0.00267, core: 0.00075 },
    WoundGauge { outer: 0.00330, core: 0.00085 },
];
/// Where the split coil's two halves sit, in meters from the bridge: the half under the lower strings, and the half
/// under the higher.
const LOW_HALF: f64 = 0.164;
const HIGH_HALF: f64 = 0.136;
/// The split coil's parts: its two halves in series, a 250 kOhm volume and a 47 nF tone capacitor.
const SPLIT_COIL: PickupParts =
    PickupParts { inductance: 6.0, resistance: 11_000.0, pot: 250e3, capacitor: 47e-9 };
/// A tune is played on a bass from C2, two octaves under middle C, whose notes up to C3 its open strings and lowest
/// frets play.
const BASS_REGISTER: i64 = -2;
/// The ear weighs a bass's low notes less than a guitar's, so its sound is turned up.
const BASS_GAIN_DECIBELS: f64 = 3.8;
/// How much louder each string plays than its levels alone make it, in decibels, from the G down to the E, a low B as the
/// E: chosen by ear.
const STRING_DECIBELS: [f64; 4] = [-1.5, -0.5, 0.5, 1.5];

/// The Bass mode: under the heading Bass, its own techniques, Played with, String set, Ring time, Fretless, Mwah and
/// Tuning, a bass's strings, and its split coil with Tone.
pub(crate) static BASS: ModeTable = ModeTable {
    heading: text::MSG_BASS_HEADING,
    techniques: BASS_TECHNIQUES,
    played_with: &BASS_PLAYED_WITH,
    ring_time: &BASS_RING_TIME,
    ring_law: RingLaw { at_once: 0.5, gone_first: 1.75, heard: 1.75, rests_in: 2.0, power: 1.58 },
    tuning: &BASS_TUNING,
    register_octaves: BASS_REGISTER,
    gain_decibels: BASS_GAIN_DECIBELS,
    string_decibels: &STRING_DECIBELS,
    string_decibels_unused_with: &[],
    pull: BASS_PULL,
    can_be_fretless: true,
    strung: bass_strings,
    pickups: split_coil,
    circuit: split_circuit,
    own: const {
        &[
            BASS_PLAYED_WITH.id(),
            BASS_STRINGS.id(),
            BASS_RING_TIME.id(),
            FRETLESS.id(),
            MWAH.id(),
            BASS_TUNING.id(),
        ]
    },
};

/// A bass's strings, as its String set and Tuning set them.
fn bass_strings(bass: &GuitarOscillators) -> Vec<StringPhysics> {
    wound_strung(bass.get(&BASS_STRINGS), bass.get(&BASS_TUNING), GAUGES, BASS_SCALE)
}

/// The split coil's half under one of a count of strings: the low half under the lower half of the strings.
fn split_coil(_bass: &GuitarOscillators, string: usize, strings: usize) -> PickupPlaces {
    let place = if string < strings / 2 { LOW_HALF } else { HIGH_HALF };
    PickupPlaces::at(place, PickupType::WideSingleCoil)
}

/// The split coil's circuit, with Tone, at a sample rate.
fn split_circuit(bass: &GuitarOscillators, rate: f64) -> PickupCircuit {
    PickupCircuit::from_parts(SPLIT_COIL, bass.share_of(&TONE), rate)
}
