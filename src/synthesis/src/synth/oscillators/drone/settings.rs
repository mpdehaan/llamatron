// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's settings as an object: Mode, Glide and DroneGate above three columns, the oscillators, the filter with Howl
//! and the sub, and the motion.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{
    constants, text, BALANCE, DETUNE, DIRT, ENV_AMOUNT, ENV_TIME, FREQ, GATE, GLIDE, HOWL,
    INTERVAL, MODE, OSC1_WAVE, OSC2_WAVE, PULL, PULSE, PULSE_AMOUNT, RESO, SLIDE, SPEED, SPREAD,
    SUB, SUB_LEVEL, SWEEP, TUNING, VOICES, WANDER,
};
use crate::constants::tabs;
use crate::registry::part_heading;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};

/// Which of Drone's modes plays; only the Drone mode is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DroneMode {
    Drone,
}

impl ClosedSet for DroneMode {
    const ALL: &'static [DroneMode] = &[DroneMode::Drone];
    const WORDS: &'static [&'static str] = &[constants::DRONE];
}

/// One of Drone's oscillators' waves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DroneWave {
    Square,
    Triangle,
    Saw,
}

impl ClosedSet for DroneWave {
    const ALL: &'static [DroneWave] = &[DroneWave::Square, DroneWave::Triangle, DroneWave::Saw];
    const WORDS: &'static [&'static str] =
        &[constants::SQUARE, constants::TRIANGLE, constants::SAW];
}

/// Where the swarm's further pairs of oscillators sit against the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DroneTuning {
    Unison,
    Octaves,
    Fifths,
    Just,
}

impl ClosedSet for DroneTuning {
    const ALL: &'static [DroneTuning] =
        &[DroneTuning::Unison, DroneTuning::Octaves, DroneTuning::Fifths, DroneTuning::Just];
    const WORDS: &'static [&'static str] =
        &[constants::UNISON, constants::OCTAVES, constants::FIFTHS, constants::JUST];
}

/// How many of Osc 1's cycles one of the sub's lasts, an octave and two octaves under, and none where there is no sub.
const NO_DIVISION: u32 = 1;
const OCTAVE_DIVISION: u32 = 2;
const TWO_OCTAVES_DIVISION: u32 = 4;
/// How many pulses each choice of Pulse plays in a saw cycle.
const PULSES_TWO: f64 = 2.0;
const PULSES_FOUR: f64 = 4.0;
const PULSES_EIGHT: f64 = 8.0;
const PULSES_SIXTEEN: f64 = 16.0;

/// How far under Osc 1 the sub sounds: not at all, an octave, or two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SubOctaves {
    Off,
    One,
    Two,
}

impl ClosedSet for SubOctaves {
    const ALL: &'static [SubOctaves] = &[SubOctaves::Off, SubOctaves::One, SubOctaves::Two];
    const WORDS: &'static [&'static str] =
        &[constants::OFF, constants::OCTAVE_DOWN, constants::TWO_OCTAVES_DOWN];
}

impl SubOctaves {
    /// How many of Osc 1's cycles one of the sub's lasts: 1 where there is no sub.
    pub(super) fn division(self) -> u32 {
        match self {
            SubOctaves::Off => NO_DIVISION,
            SubOctaves::One => OCTAVE_DIVISION,
            SubOctaves::Two => TWO_OCTAVES_DIVISION,
        }
    }
}

/// How many of the pulse's cycles one of the saw's holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PulseMultiple {
    Two,
    Four,
    Eight,
    Sixteen,
}

impl ClosedSet for PulseMultiple {
    const ALL: &'static [PulseMultiple] =
        &[PulseMultiple::Two, PulseMultiple::Four, PulseMultiple::Eight, PulseMultiple::Sixteen];
    const WORDS: &'static [&'static str] =
        &[constants::TIMES_2, constants::TIMES_4, constants::TIMES_8, constants::TIMES_16];
}

impl PulseMultiple {
    pub(super) fn count(self) -> f64 {
        match self {
            PulseMultiple::Two => PULSES_TWO,
            PulseMultiple::Four => PULSES_FOUR,
            PulseMultiple::Eight => PULSES_EIGHT,
            PulseMultiple::Sixteen => PULSES_SIXTEEN,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DroneOscillators {
    settings: Settings,
}

impl HasSettings for DroneOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for DroneOscillators {
    fn of(settings: Settings) -> DroneOscillators {
        DroneOscillators { settings }
    }

    /// Mode, Glide and DroneGate above three columns: the oscillators; the filter, Howl, the envelope and the sub; the
    /// motion.
    fn layout() -> ObjectLayout<DroneOscillators> {
        let top =
            vec![ObjectSetting::of(&MODE), ObjectSetting::of(&GLIDE), ObjectSetting::of(&GATE)];
        let oscillators = vec![
            ObjectSetting::of(&OSC1_WAVE),
            ObjectSetting::of(&OSC2_WAVE),
            ObjectSetting::of(&INTERVAL),
            ObjectSetting::of(&DETUNE),
            ObjectSetting::of(&BALANCE),
            ObjectSetting::of(&PULL),
            ObjectSetting::of(&VOICES),
            ObjectSetting::of(&TUNING),
            ObjectSetting::of(&SPREAD),
        ];
        let filter = vec![
            ObjectSetting::of(&DIRT),
            ObjectSetting::of(&FREQ),
            ObjectSetting::of(&RESO),
            ObjectSetting::of(&HOWL),
            ObjectSetting::of(&ENV_TIME),
            ObjectSetting::of(&ENV_AMOUNT),
            ObjectSetting::of(&SUB),
            ObjectSetting::of(&SUB_LEVEL),
        ];
        let motion = vec![
            ObjectSetting::of(&SPEED),
            ObjectSetting::of(&PULSE),
            ObjectSetting::of(&SWEEP),
            ObjectSetting::of(&PULSE_AMOUNT),
            ObjectSetting::of(&SLIDE),
            ObjectSetting::of(&WANDER),
        ];
        let ids = |entries: &[ObjectSetting<DroneOscillators>]| {
            entries.iter().map(ObjectSetting::id).collect::<Vec<_>>()
        };
        let tab = SettingsTab {
            name: tabs::OSCILLATORS,
            top: ids(&top),
            columns: vec![
                (Some(text::MSG_OSCILLATORS_HEADING), ids(&oscillators)),
                (Some(text::MSG_FILTER_HEADING), ids(&filter)),
                (Some(text::MSG_MOTION_HEADING), ids(&motion)),
            ],
            remarks: &[],
        };
        let filed = [top, oscillators, filter, motion].into_iter().flatten().collect();
        ObjectLayout::filed(filed).with_tab(tab)
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(constants::NAME)
    }
}

impl OscillatorSettings for DroneOscillators {
    fn compiled(&self, rate: f64) -> CompiledOscillators {
        CompiledOscillators::Drone(Box::new(super::Drone::compiled(self, rate)))
    }
}
