// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Asheville's settings as an object: its three oscillators, each an item of one type, and its panel's Model,
//! Character, Noise, Ring, Snap, Drift and Feedback.

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObject;
use llamatron_core::editing::refusal::Refusal;
use llamatron_core::editing::tab::Tab;
use llamatron_core::editing::word::ClosedSet;

use super::oscillator::AshevilleOscillator;
use super::sound::{Character, OSCILLATOR_COUNT};
use super::{CHARACTER, DRIFT, FEEDBACK, FEEDBACK_ON, MODEL, NOISE_LEVEL, RING, TUNE_SNAP};
use crate::constants::spec;
use crate::settings::{part_data, Chosen, Flag, Whole, Written};
use crate::synth::oscillators::{
    column, oscillators_tab, text, CompiledOscillators, OscillatorSettings,
};

/// Whether each oscillator switches among the panel's waves, or sweeps one Shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AshevilleModel {
    Classic,
    Continuous,
}

impl ClosedSet for AshevilleModel {
    const ALL: &'static [AshevilleModel] = &[AshevilleModel::Classic, AshevilleModel::Continuous];
    const WORDS: &'static [&'static str] = &[spec::CLASSIC, spec::CONTINUOUS];
}

impl ClosedSet for Character {
    const ALL: &'static [Character] = &[Character::Warm, Character::ColdStart, Character::Worn];
    const WORDS: &'static [&'static str] = &[spec::WARM, spec::COLD_START, spec::WORN];
}

/// The headings of the oscillators' columns, Osc 1 to Osc 3.
const OSCILLATOR_HEADINGS: [&str; OSCILLATOR_COUNT] =
    [text::MSG_OSC1_HEADING, text::MSG_OSC2_HEADING, text::MSG_OSC3_HEADING];

#[derive(Clone, Debug, PartialEq)]
pub struct AshevilleOscillators {
    oscillators: [AshevilleOscillator; OSCILLATOR_COUNT],
    model: Chosen<AshevilleModel>,
    character: Chosen<Character>,
    noise: Whole,
    ring: Whole,
    tune_snap: Flag,
    drift: Whole,
    feedback_on: Flag,
    feedback: Whole,
}

impl AshevilleOscillators {
    pub fn oscillators(&self) -> &[AshevilleOscillator; OSCILLATOR_COUNT] {
        &self.oscillators
    }

    pub fn model(&self) -> AshevilleModel {
        self.model.played()
    }

    pub fn set_model(&mut self, model: Option<AshevilleModel>) -> Result<(), Refusal> {
        self.model.set(model)
    }

    pub fn character(&self) -> Character {
        self.character.played()
    }

    pub fn set_character(&mut self, character: Option<Character>) -> Result<(), Refusal> {
        self.character.set(character)
    }

    /// The noise's level in the mix, in percent.
    pub fn noise_level(&self) -> i64 {
        self.noise.played()
    }

    pub fn set_noise_level(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.noise.set(percent)
    }

    /// The ring modulator's level in the mix, in percent.
    pub fn ring(&self) -> i64 {
        self.ring.played()
    }

    pub fn set_ring(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.ring.set(percent)
    }

    /// Whether each oscillator's Tune is pulled toward unison, fifths and octaves.
    pub fn is_tune_snap_on(&self) -> bool {
        self.tune_snap.played()
    }

    pub fn set_tune_snap_on(&mut self, on: Option<bool>) {
        self.tune_snap.set(on);
    }

    /// How far the oscillators drift, in percent.
    pub fn drift(&self) -> i64 {
        self.drift.played()
    }

    pub fn set_drift(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.drift.set(percent)
    }

    pub fn is_feedback_on(&self) -> bool {
        self.feedback_on.played()
    }

    pub fn set_feedback_on(&mut self, on: Option<bool>) {
        self.feedback_on.set(on);
    }

    /// How much of the output loops back into the mixer, in percent.
    pub fn feedback(&self) -> i64 {
        self.feedback.played()
    }

    pub fn set_feedback(&mut self, percent: Option<i64>) -> Result<(), Refusal> {
        self.feedback.set(percent)
    }

    fn is_continuous(&self) -> bool {
        self.model() == AshevilleModel::Continuous
    }
}

impl SavedObject for AshevilleOscillators {
    fn from_data(data: &Data) -> AshevilleOscillators {
        AshevilleOscillators {
            oscillators: std::array::from_fn(|place| AshevilleOscillator::read(place, data)),
            model: Chosen::read(&MODEL, data),
            character: Chosen::read(&CHARACTER, data),
            noise: Whole::read(&NOISE_LEVEL, data),
            ring: Whole::read(&RING, data),
            tune_snap: Flag::read(&TUNE_SNAP, data),
            drift: Whole::read(&DRIFT, data),
            feedback_on: Flag::read(&FEEDBACK_ON, data),
            feedback: Whole::read(&FEEDBACK, data),
        }
    }

    fn to_data(&self) -> Data {
        let mut written = Written::new();
        self.model.write(&mut written);
        self.character.write(&mut written);
        for oscillator in &self.oscillators {
            oscillator.write(&mut written);
        }
        self.noise.write(&mut written);
        self.ring.write(&mut written);
        self.tune_snap.write(&mut written);
        self.drift.write(&mut written);
        self.feedback_on.write(&mut written);
        self.feedback.write(&mut written);
        part_data(spec::ASHEVILLE, written)
    }

    fn tabs(&self) -> Vec<Tab<AshevilleOscillators, ()>> {
        type Panel = AshevilleOscillators;
        let mut columns = Vec::new();
        for (place, oscillator) in self.oscillators.iter().enumerate() {
            let rows = oscillator.rows(
                move |panel: &Panel| &panel.oscillators[place],
                move |panel: &mut Panel| &mut panel.oscillators[place],
                Panel::is_continuous,
            );
            columns.push(column(Some(OSCILLATOR_HEADINGS[place]), rows));
        }
        let panel = vec![
            self.model.row(|panel: &Panel| &panel.model, Panel::set_model),
            self.character.row(|panel: &Panel| &panel.character, Panel::set_character),
            self.noise.row(|panel: &Panel| &panel.noise, Panel::set_noise_level),
            self.ring.row(|panel: &Panel| &panel.ring, Panel::set_ring),
            self.tune_snap.row(|panel: &Panel| &panel.tune_snap, Panel::set_tune_snap_on),
            self.drift.row(|panel: &Panel| &panel.drift, Panel::set_drift),
            self.feedback_on.row(|panel: &Panel| &panel.feedback_on, Panel::set_feedback_on),
            self.feedback.row(|panel: &Panel| &panel.feedback, Panel::set_feedback),
        ];
        columns.push(column(None, panel));
        oscillators_tab(columns)
    }
}

impl OscillatorSettings for AshevilleOscillators {
    fn compiled(&self, _rate: f64) -> CompiledOscillators {
        CompiledOscillators::Asheville(Box::new(super::compiled(self)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::synth::testing::{a_round_trip_keeps_what_is_set, part_of};

    #[test]
    fn ashevilles_settings_come_back_from_their_data_with_defaults_left_out() {
        let (eight_feet, mix, cents) = (8, 70, -6);
        let two_on = part_of(
            spec::ASHEVILLE,
            &[
                (spec::MODEL, Data::text(spec::CONTINUOUS)),
                (spec::OSC1_RANGE, Data::whole(eight_feet)),
                (spec::OSC1_WAVE, Data::text(spec::SQUARE)),
                (spec::OSC1_TUNE, Data::whole(cents)),
                (spec::OSC1_MIX, Data::whole(mix)),
                (spec::OSC3_ON, Data::Bool(false)),
                (spec::FEEDBACK_ON, Data::Bool(true)),
            ],
        );
        a_round_trip_keeps_what_is_set::<AshevilleOscillators>(&two_on);
        let (sixteen_feet, eight_cents) = (16, 8);
        let defaults = part_of(
            spec::ASHEVILLE,
            &[
                (spec::OSC2_RANGE, Data::whole(sixteen_feet)),
                (spec::OSC2_TUNE, Data::whole(eight_cents)),
                (spec::OSC3_WAVE, Data::text(spec::SQUARE)),
            ],
        );
        assert_eq!(
            AshevilleOscillators::from_data(&defaults).to_data(),
            part_of(spec::ASHEVILLE, &[])
        );
    }

    #[test]
    fn ashevilles_oscillators_refuse_a_range_they_do_not_offer() {
        let defaults = part_of(spec::ASHEVILLE, &[]);
        let (first_place, third_place) = (0, OSCILLATOR_COUNT - 1);
        let low = super::super::LOW_RANGE;
        let mut first = AshevilleOscillator::read(first_place, &defaults);
        assert!(first.set_range(Some(low)).is_err(), "only Osc 3 has a low range");
        let mut third = AshevilleOscillator::read(third_place, &defaults);
        assert!(third.set_range(Some(low)).is_ok());
        let past_two_octaves = 2401;
        assert!(third.set_tune(Some(past_two_octaves)).is_err());
    }
}
