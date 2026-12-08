// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Drift generator's settings: how long each trigger lasts, how many triggers it takes from version A to version B,
//! the path it takes between them, and each drifting value's two versions. Each getter gives the setting's default where
//! the generator leaves it out.

use llamatron_names::file_format::{ClipSlotSetting, Direction, DriftDirection, DriftVersion};
use llamatron_names::generator_names;

use crate::file::data::Data;
use crate::objects::named::GeneratorSettings;
use crate::schema::tables::settings as tables;
use crate::schema::validation::{time_length, TimeLength};

/// How many triggers a drift takes from A to B where it names none, or names nothing.
const DEFAULT_STEPS_TO_B: i128 = 16;

/// The path a drift takes between its versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DriftPath {
    Forward,
    Loop,
    Pendulum,
    Brownian,
}

impl DriftPath {
    /// The path a word of the file names; brownian for any word that is none of the others.
    fn of_word(word: &str) -> DriftPath {
        match word {
            Direction::FORWARD => DriftPath::Forward,
            DriftDirection::LOOP => DriftPath::Loop,
            Direction::PENDULUM => DriftPath::Pendulum,
            _ => DriftPath::Brownian,
        }
    }
}

/// The name of one version of a drifting value, its letter and the value's word joined by an underscore.
fn version_name(letter: &str, value: &str) -> String {
    [letter, "_", value].concat()
}

/// A drift with every setting at its default, for a drift a clip hears that the set does not hold.
pub fn drift_at_defaults() -> GeneratorSettings {
    GeneratorSettings::of_checked(tables::DRIFT_SETTINGS, &Data::Map(Vec::new()))
}

/// A Drift's settings, through its generator's settings.
pub trait DriftSettings {
    /// How long one trigger lasts; None where the drift takes a bar.
    fn every(&self) -> Option<TimeLength>;
    /// How many triggers it takes from A to B.
    fn steps_to_b(&self) -> i128;
    /// The path it takes between A and B, forward where it names none.
    fn path(&self) -> DriftPath;
    /// A drifting number's versions A and B, nothing where one is not written.
    fn version_numbers(&self, value: &str) -> (i128, i128);
    /// A drifting scale's or root's versions A and B, as written; None where one is not.
    fn version_texts(&self, value: &str) -> (Option<String>, Option<String>);
}

impl DriftSettings for GeneratorSettings {
    fn every(&self) -> Option<TimeLength> {
        let written = self.stored_value(generator_names::EVERY)?;
        if written.is_null() {
            return None;
        }
        time_length(written).ok()
    }

    fn steps_to_b(&self) -> i128 {
        let steps = self
            .stored_value(generator_names::STEPS_TO_B)
            .and_then(Data::as_whole);
        steps
            .filter(|steps| *steps != 0)
            .unwrap_or(DEFAULT_STEPS_TO_B)
    }

    fn path(&self) -> DriftPath {
        self.written_text(ClipSlotSetting::DIRECTION)
            .map_or(DriftPath::Forward, |word| DriftPath::of_word(&word))
    }

    fn version_numbers(&self, value: &str) -> (i128, i128) {
        let number = |letter: &str| {
            self.stored_value(&version_name(letter, value))
                .and_then(Data::as_whole)
                .unwrap_or(0)
        };
        (number(DriftVersion::A), number(DriftVersion::B))
    }

    fn version_texts(&self, value: &str) -> (Option<String>, Option<String>) {
        let text = |letter: &str| self.written_text(&version_name(letter, value));
        (text(DriftVersion::A), text(DriftVersion::B))
    }
}
