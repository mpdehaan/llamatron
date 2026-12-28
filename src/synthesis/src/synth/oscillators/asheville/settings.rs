// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asheville's settings as an object: its panel's Model and Character, its three oscillators, each declared alike, and
//! its Noise, Ring, Snap, Drift and Feedback. Its file writes the Model and Character first, then each oscillator, then
//! the rest; its page shows each oscillator in a column of its own, then the panel's in one.

use llamatron_core::data::Data;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::picker::PickerOrder;
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::word::ClosedSet;

use super::oscillator::AshevilleSpeed;
use super::sound::{Character, OSCILLATOR_COUNT};
use super::{
    text, CHARACTER, DRIFT, FEEDBACK, FEEDBACK_ON, MODEL, NOISE_LEVEL, OSCILLATORS, RING, TUNE_SNAP,
};
use crate::constants::{spec, tabs};
use crate::registry::part_heading;
use crate::synth::oscillators::{CompiledOscillators, OscillatorSettings};
use crate::synth::speeds;
use crate::synth::text::MSG_OSCILLATORS_HEADING;

/// Whether each oscillator switches among the panel's waves, or sweeps one Shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AshevilleModel {
    Classic,
    Continuous,
}

impl ClosedSet for AshevilleModel {
    const ALL: &'static [AshevilleModel] = &[AshevilleModel::Classic, AshevilleModel::Continuous];
    const WORDS: &'static [&'static str] = &[spec::CLASSIC, spec::CONTINUOUS];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

impl ClosedSet for Character {
    const ALL: &'static [Character] = &[Character::Warm, Character::ColdStart, Character::Worn];
    const WORDS: &'static [&'static str] = &[spec::WARM, spec::COLD_START, spec::WORN];
    const ORDER: PickerOrder = PickerOrder::ByName;
}

/// The headings of the oscillators' columns, Osc 1 to Osc 3.
const OSCILLATOR_HEADINGS: [&str; OSCILLATOR_COUNT] =
    [text::MSG_OSC1_HEADING, text::MSG_OSC2_HEADING, text::MSG_OSC3_HEADING];
/// The oscillators' places, from 0, by which the page asks of each.
const OSC1: usize = 0;
const OSC2: usize = 1;
const OSC3: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AshevilleOscillators {
    settings: Settings,
}

impl AshevilleOscillators {
    /// Whether the oscillator of a place, from 0, runs at an LFO's speed, at its Rate, rather than at the note.
    pub(crate) fn runs_as_lfo(&self, place: usize) -> bool {
        self.get(&OSCILLATORS[place].speed) != AshevilleSpeed::Audio
    }

    /// The hertz the Rate of the oscillator of a place gives at its Speed.
    pub(crate) fn rate_hertz(&self, place: usize) -> f64 {
        self.hertz_at(place, self.get(&OSCILLATORS[place].rate))
    }

    /// The hertz a Rate, in percent, gives at the Speed of the oscillator of a place.
    fn hertz_at(&self, place: usize, percent: i64) -> f64 {
        speeds::hertz(self.get(&OSCILLATORS[place].speed).word(), percent as f64)
    }

    /// Whether each oscillator sweeps its Shape rather than switching among the panel's waves.
    pub(crate) fn is_continuous(&self) -> bool {
        self.get(&MODEL) == AshevilleModel::Continuous
    }

    fn is_classic(&self) -> bool {
        !self.is_continuous()
    }
}

/// Whether the oscillator of a place runs at an LFO's speed, as its page asks it of a function of the object.
fn runs_as_lfo<const PLACE: usize>(asheville: &AshevilleOscillators) -> bool {
    asheville.runs_as_lfo(PLACE)
}

/// Whether the oscillator of a place plays the note, at its Range.
fn plays_the_note<const PLACE: usize>(asheville: &AshevilleOscillators) -> bool {
    !asheville.runs_as_lfo(PLACE)
}

/// The hertz a Rate, in percent, gives at the Speed of the oscillator of a place, as its page shows it.
fn hertz_at<const PLACE: usize>(asheville: &AshevilleOscillators, _: &(), percent: i64) -> f64 {
    asheville.hertz_at(PLACE, percent)
}

/// The entries of the oscillator of a place, in the file's order: the Rate only at an LFO's speed and the Range only
/// at the Audio speed, the Wave only in the Classic model and the Shape only in the Continuous one.
fn oscillator_entries<const PLACE: usize>() -> Vec<ObjectSetting<AshevilleOscillators>> {
    let oscillator = &OSCILLATORS[PLACE];
    vec![
        ObjectSetting::of(&oscillator.speed),
        ObjectSetting::of(&oscillator.rate).when(runs_as_lfo::<PLACE>).heard_by(hertz_at::<PLACE>),
        ObjectSetting::of(&oscillator.range).when(plays_the_note::<PLACE>),
        ObjectSetting::of(&oscillator.wave).when(AshevilleOscillators::is_classic),
        ObjectSetting::of(&oscillator.shape).when(AshevilleOscillators::is_continuous),
        ObjectSetting::of(&oscillator.tune),
        ObjectSetting::of(&oscillator.fine),
        ObjectSetting::of(&oscillator.mix),
        ObjectSetting::of(&oscillator.sub),
        ObjectSetting::of(&oscillator.sub_level),
        ObjectSetting::of(&oscillator.on),
    ]
}

impl HasSettings for AshevilleOscillators {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for AshevilleOscillators {
    fn of(settings: Settings) -> AshevilleOscillators {
        AshevilleOscillators { settings }
    }

    fn layout() -> ObjectLayout<AshevilleOscillators> {
        let model = vec![ObjectSetting::of(&MODEL), ObjectSetting::of(&CHARACTER)];
        let mixer = vec![
            ObjectSetting::of(&NOISE_LEVEL),
            ObjectSetting::of(&RING),
            ObjectSetting::of(&TUNE_SNAP),
            ObjectSetting::of(&DRIFT),
            ObjectSetting::of(&FEEDBACK_ON),
            ObjectSetting::of(&FEEDBACK),
        ];
        let oscillators = [
            oscillator_entries::<OSC1>(),
            oscillator_entries::<OSC2>(),
            oscillator_entries::<OSC3>(),
        ];
        let ids = |entries: &[ObjectSetting<AshevilleOscillators>]| {
            entries.iter().map(ObjectSetting::id).collect::<Vec<_>>()
        };
        let mut columns: Vec<_> = OSCILLATOR_HEADINGS
            .iter()
            .zip(&oscillators)
            .map(|(heading, entries)| (*heading, ids(entries)))
            .collect();
        columns.push((MSG_OSCILLATORS_HEADING, [ids(&model), ids(&mixer)].concat()));
        let mut filed = model;
        filed.extend(oscillators.into_iter().flatten());
        filed.extend(mixer);
        let first = OSCILLATORS.iter().flat_map(|oscillator| {
            [
                oscillator.speed.id(),
                oscillator.range.id(),
                oscillator.wave.id(),
                oscillator.sub.id(),
            ]
        });
        ObjectLayout::filed(filed)
            .tab(tabs::OSCILLATORS, columns)
            .with_first(&first.collect::<Vec<_>>())
            .with_last(&[FEEDBACK.id(), FEEDBACK_ON.id(), TUNE_SNAP.id()])
    }

    fn heading() -> Vec<(&'static str, Data)> {
        part_heading(spec::ASHEVILLE)
    }
}

impl OscillatorSettings for AshevilleOscillators {
    fn compiled(&self, _rate: f64) -> CompiledOscillators {
        CompiledOscillators::Asheville(Box::new(super::compiled(self)))
    }
}
