// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person hears when they turn each control of the Amplifier from one end to the other, and that a control turned
//! while a sound plays ends where the sound would be had it been there from the start.

use std::ops::Range;

use llamatron_core::editing::described::{HasLayout, HasSettings};
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_core::editing::settings::Settings;
use llamatron_math::constants::units::PAIR;
use rustfft::num_complex::Complex;
use rustfft::FftPlanner;

use super::reference::HARD_CHORD_VOLTS;
use super::{
    AmplifierEffect, GuitarAmplifier, BASS, BASS_DRIVE, GAIN, MASTER, MIC_POSITION, MIDDLE,
    PRESENCE, TREBLE,
};
use crate::dsp::testing::{sine, RATE, SECOND};
use crate::dsp::volts::{InputVolts, VOLTS_A_SAMPLE};
use crate::dsp::{DECIBELS_A_POWER_DECADE, HALF};

/// The places of a control that are heard, evenly from one end to the other, and which of them is the middle.
const PLACES: [i64; 5] = [0, 25, 50, 75, 100];
/// The notes of the chord, in whole hertz so that a second has a bin for each partial, and its highest partial.
const CHORD_HERTZ: [usize; 3] = [82, 123, 164];
const HIGHEST_PARTIAL: usize = 16_000;
/// A low note alone.
const LOW_NOTE_HERTZ: [usize; 1] = [82];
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

/// The tone controls among them, which move a region evenly at every place of Gain.
fn tone_controls() -> impl Iterator<Item = &'static ControlReach> {
    let tone = [&BASS, &MIDDLE, &TREBLE, &PRESENCE].map(Setting::id);
    CONTROLS.iter().filter(move |control| tone.contains(&control.setting.id()))
}

/// The Amplifier with some controls at places.
fn amplifier(places: &[(&'static Setting<WholeKind>, i64)]) -> GuitarAmplifier {
    let mut effect = AmplifierEffect::of(Settings::default());
    for (setting, place) in places {
        assert!(effect.set(setting, Some(*place)).is_ok());
    }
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

/// The level of a control's region with the control at each place, and Gain at one.
fn levels(control: &ControlReach, gain: i64) -> [f64; PLACES.len()] {
    let sound = control.played.samples();
    PLACES.map(|place| {
        let mut played = amplifier(&[(&GAIN, gain), (control.setting, place)]);
        let heard: Vec<f64> = sound.iter().map(|sample| played.process(*sample)).collect();
        region_level(&heard[SECOND..], &control.region)
    })
}

/// Every control, turned from one end to the other, changes its own part of the sound by a stated least amount.
#[test]
fn every_control_is_plainly_heard_from_one_end_to_the_other() {
    let gain = 40;
    let short: Vec<String> = CONTROLS
        .iter()
        .filter_map(|control| {
            let levels = levels(control, gain);
            let change = levels[PLACES.len() - 1] - levels[0];
            let shown = format!("{}: {change:.1} dB, {levels:.1?}", control.setting.name());
            println!("{shown}");
            let is_heard = change * control.least.signum() >= control.least.abs();
            (!is_heard).then_some(shown)
        })
        .collect();
    assert!(short.is_empty(), "{short:#?}");
}

/// Bass, Middle, Treble and Presence are plainly heard with Gain low and high, and move the sound evenly: each half of
/// the turn makes at least a third of the change.
#[test]
fn the_tone_controls_move_the_sound_evenly_at_every_gain() {
    let (least_share, gains) = (0.33, [20, 80]);
    for gain in gains {
        for control in tone_controls() {
            let levels = levels(control, gain);
            let [lowest, _, middle, _, highest] = levels;
            let shown = format!("{} at Gain {gain}: {levels:.1?}", control.setting.name());
            println!("{shown}");
            let (whole, half) = (highest - lowest, middle - lowest);
            assert!(whole >= control.least, "{shown}");
            assert!((half / whole - HALF).abs() < HALF - least_share, "{shown}");
            assert!(levels.windows(PAIR).all(|pair| pair[1] > pair[0]), "{shown}");
        }
    }
}

/// A control turned while a sound plays ends as the sound would be had it been there from the start: a second later the
/// difference is 50 dB under the sound, where that of the sound with the control at its start is over 30 dB under.
#[test]
fn a_control_turned_while_a_sound_plays_ends_where_it_was_turned_to() {
    let sound = TestSound::SawChord.samples();
    let play = |played: &mut GuitarAmplifier| -> Vec<f64> {
        sound.iter().map(|sample| played.process(*sample)).collect()
    };
    let power = |samples: &[f64]| samples.iter().map(|sample| sample * sample).sum::<f64>();
    let apart = |one: &[f64], other: &[f64]| {
        let between: Vec<f64> = one.iter().zip(other).map(|(one, other)| one - other).collect();
        DECIBELS_A_POWER_DECADE * (power(&between[SECOND..]) / power(&other[SECOND..])).log10()
    };
    let (ends, most_apart, least_moved) = ([0, 100], -50.0, -30.0);
    for control in &CONTROLS {
        for place in ends {
            let mut started = amplifier(&[]);
            let unturned = play(&mut started);
            let mut turned = amplifier(&[(control.setting, place)]);
            turned.carry(&mut started);
            let turned = play(&mut turned);
            let built = play(&mut amplifier(&[(control.setting, place)]));
            let key = control.setting.name();
            let left = apart(&turned, &built);
            assert!(left < most_apart, "{key} {place}: {left}");
            assert!(apart(&unturned, &built) > least_moved, "{key} {place} changes nothing");
        }
    }
}
