// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Drone's settings as an object: Glide above two rows of three columns, the oscillators, the swarm, and the dirt and
//! the band-pass with Howl on the first, the low-pass and the sub, the sweep, and the pulses on the second.

use llamatron_core::data::Data;
use llamatron_core::editing::column::{ColumnHeading, PlacedColumn};
use llamatron_core::editing::described::{
    HasLayout, HasSettings, ObjectLayout, ObjectSetting, SettingsTab,
};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::{
    constants, text, ACCENT, BALANCE, BAND, BITE, DIRT, DIRT_TYPE, DRIFT, ENV_AMOUNT, ENV_LEAN,
    ENV_TIME, EVOLVE, FINE, FREQ, GLIDE, HOWL, INTERVAL, LEAN, PULL, PULSES, PULSE_AMOUNT, RASP,
    RESO, SHAPE1, SHAPE2, SPACING, SPEED, SPREAD, SUB, SUB_OCTAVE, SWEEP, SWEEP_SHAPE, SWELL, TALK,
    TANGLE, TUNE, TUNING, VOICES,
};
use crate::constants::tabs;
use crate::registry::part_heading;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};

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
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// The curve Dirt drives the oscillators' mix through: today's rounded tanh, a harder transistor-like knee, or a
/// lopsided diode-like curve rich in even harmonics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DroneDirt {
    Smooth,
    Hard,
    Rasp,
}

impl ClosedSet for DroneDirt {
    const ALL: &'static [DroneDirt] = &[DroneDirt::Smooth, DroneDirt::Hard, DroneDirt::Rasp];
    const WORDS: &'static [&'static str] = &[constants::SMOOTH, constants::HARD, constants::RASPY];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

/// Which band-pass the driven mix runs through: the Growl filter's circuit, or a clean state-variable filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DroneBand {
    Growl,
    Clean,
}

impl ClosedSet for DroneBand {
    const ALL: &'static [DroneBand] = &[DroneBand::Growl, DroneBand::Clean];
    const WORDS: &'static [&'static str] = &[constants::GROWL, constants::CLEAN];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// How many of Osc 1's cycles one of the sub's lasts, an octave and two octaves under.
const OCTAVE_DIVISION: u32 = 2;
const TWO_OCTAVES_DIVISION: u32 = 4;

/// How far under Osc 1 the sub sounds: an octave, or two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SubOctaves {
    One,
    Two,
}

impl ClosedSet for SubOctaves {
    const ALL: &'static [SubOctaves] = &[SubOctaves::One, SubOctaves::Two];
    const WORDS: &'static [&'static str] = &[constants::OCTAVE_DOWN, constants::TWO_OCTAVES_DOWN];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl SubOctaves {
    /// How many of Osc 1's cycles one of the sub's lasts.
    pub(super) fn division(self) -> u32 {
        match self {
            SubOctaves::One => OCTAVE_DIVISION,
            SubOctaves::Two => TWO_OCTAVES_DIVISION,
        }
    }
}

/// How many pulses lie between two that Accent makes stronger.
const EVERY_SECOND: usize = 2;
const EVERY_THIRD: usize = 3;
const EVERY_FOURTH: usize = 4;

/// Which pulses come stronger: none, or every second, third or fourth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DroneAccent {
    None,
    Second,
    Third,
    Fourth,
}

impl ClosedSet for DroneAccent {
    const ALL: &'static [DroneAccent] =
        &[DroneAccent::None, DroneAccent::Second, DroneAccent::Third, DroneAccent::Fourth];
    const WORDS: &'static [&'static str] =
        &[constants::NO_ACCENT, constants::SECOND, constants::THIRD, constants::FOURTH];
    const ORDER: PickerOrder = PickerOrder::AsOffered;
}

impl DroneAccent {
    /// Whether it falls on a pulse, counted from a note's first, which it always falls on.
    pub(super) fn falls_on(self, pulse: usize) -> bool {
        let every = match self {
            DroneAccent::None => return false,
            DroneAccent::Second => EVERY_SECOND,
            DroneAccent::Third => EVERY_THIRD,
            DroneAccent::Fourth => EVERY_FOURTH,
        };
        pulse.is_multiple_of(every)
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

/// A headed column of Drone's tab: its heading and its settings, top to bottom.
type DroneColumn = (&'static str, Vec<ObjectSetting<DroneOscillators>>);

/// The first row's columns, in the order the sound flows: the oscillators; the swarm; the dirt and the band-pass with
/// Howl.
fn sound_columns() -> Vec<DroneColumn> {
    let oscillators = vec![
        ObjectSetting::of(&SHAPE1),
        ObjectSetting::of(&SHAPE2),
        ObjectSetting::of(&INTERVAL),
        ObjectSetting::of(&TUNE),
        ObjectSetting::of(&FINE),
        ObjectSetting::of(&BALANCE),
        ObjectSetting::of(&TANGLE),
        ObjectSetting::of(&LEAN),
        ObjectSetting::of(&RASP),
    ];
    let swarm = vec![
        ObjectSetting::of(&VOICES),
        ObjectSetting::of(&TUNING),
        ObjectSetting::of(&SPREAD),
        ObjectSetting::of(&PULL),
    ];
    let dirt = vec![
        ObjectSetting::of(&DIRT_TYPE),
        ObjectSetting::of(&DIRT),
        ObjectSetting::of(&BAND),
        ObjectSetting::of(&FREQ),
        ObjectSetting::of(&RESO),
        ObjectSetting::of(&HOWL),
        ObjectSetting::of(&SPACING),
    ];
    vec![
        (text::MSG_OSCILLATORS_HEADING, oscillators),
        (text::MSG_SWARM_HEADING, swarm),
        (text::MSG_DIRT_HEADING, dirt),
    ]
}

/// The second row's columns: the envelope's low-pass and the sub; the sweep, with Evolve and Drift; the pulses.
fn motion_columns() -> Vec<DroneColumn> {
    let tone = vec![
        ObjectSetting::of(&ENV_TIME),
        ObjectSetting::of(&ENV_AMOUNT),
        ObjectSetting::of(&ENV_LEAN),
        ObjectSetting::of(&SUB),
        ObjectSetting::of(&SUB_OCTAVE),
    ];
    let sweep = vec![
        ObjectSetting::of(&SPEED),
        ObjectSetting::of(&SWEEP),
        ObjectSetting::of(&SWEEP_SHAPE),
        ObjectSetting::of(&EVOLVE),
        ObjectSetting::of(&DRIFT),
    ];
    let pulses = vec![
        ObjectSetting::of(&PULSES),
        ObjectSetting::of(&PULSE_AMOUNT),
        ObjectSetting::of(&SWELL),
        ObjectSetting::of(&BITE),
        ObjectSetting::of(&TALK),
        ObjectSetting::of(&ACCENT),
    ];
    vec![
        (text::MSG_TONE_HEADING, tone),
        (text::MSG_SWEEP_HEADING, sweep),
        (text::MSG_PULSES_HEADING, pulses),
    ]
}

impl HasLayout for DroneOscillators {
    fn of(settings: Settings) -> DroneOscillators {
        DroneOscillators { settings }
    }

    /// Glide above two rows of three columns.
    fn layout() -> ObjectLayout<DroneOscillators> {
        let glide = ObjectSetting::of(&GLIDE);
        let top = vec![glide.id()];
        let mut filed = vec![glide];
        let mut column_groups = Vec::new();
        for row in [sound_columns(), motion_columns()] {
            let mut placed = Vec::new();
            for (heading, entries) in row {
                let heading = ColumnHeading::Own(heading.to_string());
                let settings = entries.iter().map(ObjectSetting::id).collect();
                placed.push(PlacedColumn::new(heading, settings));
                filed.extend(entries);
            }
            column_groups.push(placed);
        }
        let empty = SettingsTab::new(tabs::OSCILLATORS, Vec::new());
        let tab = SettingsTab { top, column_groups, ..empty };
        // The Sub stays under its octave.
        let first =
            [DIRT_TYPE.id(), BAND.id(), SUB_OCTAVE.id(), SUB.id(), PULSES.id(), ACCENT.id()];
        ObjectLayout::filed(filed).with_tab(tab).with_first(&first)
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
