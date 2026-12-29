// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person hears when they turn each control of the Amplifier from one end to the other.

use std::ops::Range;

use llamatron_core::editing::described::{HasLayout, HasSettings};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use rustfft::num_complex::Complex;
use rustfft::FftPlanner;

use super::sound_tests::HARD_CHORD_VOLTS;
use super::{
    AmplifierEffect, GuitarAmplifier, BASS, BASS_DRIVE, GAIN, MASTER, MIC_POSITION, MIDDLE,
    PRESENCE, TREBLE,
};
use crate::dsp::testing::{sine, RATE, SECOND};
use crate::dsp::volts::{InputVolts, VOLTS_A_SAMPLE};
use crate::dsp::DECIBELS_A_POWER_DECADE;

/// The notes of the chord, in whole hertz so that a second has a bin for each partial, and its highest partial.
const CHORD_HERTZ: [usize; 3] = [82, 123, 164];
const HIGHEST_PARTIAL: usize = 16_000;
/// A low note alone.
const LOW_NOTE_HERTZ: [usize; 1] = [82];
/// The two ends of every control.
const ENDS: [i64; 2] = [0, 100];
/// Everything that is heard, in hertz.
const HEARD: Range<usize> = 20..16_000;

/// What is played: every partial of some notes, each as loud as its number is low, or the notes alone.
#[derive(Clone, Copy, Debug)]
enum TestSound {
    SawChord,
    LowSine,
}

impl TestSound {
    /// Two seconds of it at a hard chord's level.
    fn samples(self) -> Vec<f64> {
        let (notes, highest) = match self {
            TestSound::SawChord => (&CHORD_HERTZ[..], HIGHEST_PARTIAL),
            TestSound::LowSine => (&LOW_NOTE_HERTZ[..], LOW_NOTE_HERTZ[0]),
        };
        let partials: Vec<(f64, f64)> = notes
            .iter()
            .flat_map(|hertz| (1..=highest / hertz).map(move |n| ((hertz * n) as f64, n as f64)))
            .collect();
        let sum = |place: usize| -> f64 {
            partials.iter().map(|(hertz, n)| sine(*hertz, n.recip(), place)).sum()
        };
        let second: Vec<f64> = (0..SECOND).map(sum).collect();
        let power = second.iter().map(|sample| sample * sample).sum::<f64>() / SECOND as f64;
        let scale = HARD_CHORD_VOLTS / VOLTS_A_SAMPLE / power.sqrt();
        second.iter().chain(&second).map(|sample| sample * scale).collect()
    }
}

/// A control, what is played to hear it, the region in hertz that it is for, and how many decibels the region rises
/// against the rest of the sound from 0 to 100, at the least, or falls where the number is under 0.
struct ControlReach {
    setting: &'static Setting<WholeKind>,
    played: TestSound,
    region: Range<usize>,
    least: f64,
}

/// Every control that has a place from 0 to 100.
static CONTROLS: [ControlReach; 8] = [
    ControlReach { setting: &GAIN, played: TestSound::LowSine, region: 150..16_000, least: 12.0 },
    ControlReach {
        setting: &BASS_DRIVE,
        played: TestSound::LowSine,
        region: 150..16_000,
        least: 12.0,
    },
    ControlReach { setting: &BASS, played: TestSound::SawChord, region: 20..150, least: 12.0 },
    ControlReach { setting: &MIDDLE, played: TestSound::SawChord, region: 400..900, least: 12.0 },
    ControlReach {
        setting: &TREBLE,
        played: TestSound::SawChord,
        region: 1_500..16_000,
        least: 12.0,
    },
    ControlReach {
        setting: &PRESENCE,
        played: TestSound::SawChord,
        region: 3_000..16_000,
        least: 12.0,
    },
    // The harder Master drives the output tubes, the less of the highs they leave against the lows.
    ControlReach {
        setting: &MASTER,
        played: TestSound::SawChord,
        region: 1_500..16_000,
        least: -6.0,
    },
    ControlReach {
        setting: &MIC_POSITION,
        played: TestSound::SawChord,
        region: 3_000..16_000,
        least: -6.0,
    },
];

/// The Amplifier with one control at a place.
fn amplifier(control: &'static Setting<WholeKind>, place: i64) -> GuitarAmplifier {
    let mut effect = AmplifierEffect::of(Settings::default());
    assert!(effect.set(control, Some(place)).is_ok());
    GuitarAmplifier::new(&effect, InputVolts::new(1.0), RATE)
}

/// The level in decibels of a region of a second of sound against the rest of what is heard.
fn region_level(second: &[f64], region: &Range<usize>) -> f64 {
    let mut bins: Vec<Complex<f64>> =
        second.iter().map(|sample| Complex::new(*sample, 0.0)).collect();
    FftPlanner::new().plan_fft_forward(second.len()).process(&mut bins);
    let power = |range: Range<usize>| -> f64 { bins[range].iter().map(|bin| bin.norm_sqr()).sum() };
    let within = power(region.clone());
    DECIBELS_A_POWER_DECADE * (within / (power(HEARD) - within)).log10()
}

/// The level of a control's region with the control at a place and every other at its start.
fn level(control: &ControlReach, place: i64) -> f64 {
    let mut played = amplifier(control.setting, place);
    let heard: Vec<f64> =
        control.played.samples().iter().map(|sample| played.process(*sample)).collect();
    region_level(&heard[SECOND..], &control.region)
}

/// Every control, turned from one end to the other, changes its own part of the sound by a stated least amount.
#[test]
fn every_control_is_plainly_heard_from_one_end_to_the_other() {
    let short: Vec<String> = CONTROLS
        .iter()
        .filter_map(|control| {
            let [lowest, highest] = ENDS.map(|place| level(control, place));
            let change = highest - lowest;
            let is_heard = change * control.least.signum() >= control.least.abs();
            (!is_heard).then(|| format!("{}: {change:.1} dB", control.setting.name()))
        })
        .collect();
    assert!(short.is_empty(), "{short:#?}");
}
