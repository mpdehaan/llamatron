// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Drift generator's settings: how long each trigger lasts, how many triggers it takes from version A to version B,
//! the path it takes between them, and each drifting value's two versions. Each getter gives the setting's default where
//! the generator leaves it out.

use llamatron_description::plain::{AsPlain, Plain};
use llamatron_description::refusal::Refusal;
use llamatron_names::file_format::{ClipSlotSetting, Direction, DriftDirection, DriftVersion};
use llamatron_names::generator_names;

use crate::file::data::Data;
use crate::objects::generators::GeneratorSettings;
use crate::schema::tables::settings::{self as tables, Described};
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
    fn word(self) -> &'static str {
        match self {
            DriftPath::Forward => DriftDirection::FORWARD,
            DriftPath::Loop => DriftDirection::LOOP,
            DriftPath::Pendulum => DriftDirection::PENDULUM,
            DriftPath::Brownian => DriftDirection::BROWNIAN,
        }
    }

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

/// The whole numbers one version of a drifting value may take, by the Drift's table; None for a value that is not a
/// number.
pub fn version_limits(letter: &str, value: &str) -> Option<(i64, i64)> {
    let name = version_name(letter, value);
    let setting = tables::DRIFT_SETTINGS
        .iter()
        .find(|setting| setting.name == name)?;
    match setting.described {
        Described::WholeNumber {
            lowest, highest, ..
        } => Some((lowest.unwrap_or(i64::MIN), highest.unwrap_or(i64::MAX))),
        _ => None,
    }
}

/// A drift with every setting at its default, for a drift a clip hears that the set does not hold.
pub fn drift_at_defaults() -> GeneratorSettings {
    GeneratorSettings::of_checked(tables::DRIFT_SETTINGS, &Data::Map(Vec::new()))
}

/// The DriftPath as a page shows and edits it: its word in the file, and only a word one of its values has.
impl AsPlain for DriftPath {
    fn to_plain(&self) -> Plain {
        Plain::Text(self.word().to_string())
    }

    fn from_plain(plain: &Plain) -> Option<DriftPath> {
        let Plain::Text(word) = plain else {
            return None;
        };
        [
            DriftPath::Forward,
            DriftPath::Loop,
            DriftPath::Pendulum,
            DriftPath::Brownian,
        ]
        .into_iter()
        .find(|value| value.word() == word)
    }
}

/// A Drift's settings, through its generator's settings.
pub trait DriftSettings {
    /// How long one trigger lasts, as written; None where it takes a bar.
    fn own_every(&self) -> Option<String>;
    /// Stores how long one trigger lasts, written as the file writes a length, such as 1/4.
    fn set_every(&mut self, length: Option<String>) -> Result<(), Refusal>;
    fn own_steps_to_b(&self) -> Option<i64>;
    fn set_steps_to_b(&mut self, steps: Option<i64>) -> Result<(), Refusal>;
    fn own_path(&self) -> Option<DriftPath>;
    fn set_path(&mut self, path: Option<DriftPath>) -> Result<(), Refusal>;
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
    /// One version of a drifting number, by its letter; None where it is not written.
    fn own_version_number(&self, letter: &str, value: &str) -> Option<i64>;
    fn set_version_number(
        &mut self,
        letter: &str,
        value: &str,
        number: Option<i64>,
    ) -> Result<(), Refusal>;
    /// One version of a drifting scale or root, by its letter; None where it is not written.
    fn own_version_text(&self, letter: &str, value: &str) -> Option<String>;
    fn set_version_text(
        &mut self,
        letter: &str,
        value: &str,
        text: Option<String>,
    ) -> Result<(), Refusal>;
}

impl DriftSettings for GeneratorSettings {
    fn own_every(&self) -> Option<String> {
        self.written_text(generator_names::EVERY)
    }

    fn set_every(&mut self, length: Option<String>) -> Result<(), Refusal> {
        self.put(generator_names::EVERY, Data::optional_text(length))
    }

    fn own_steps_to_b(&self) -> Option<i64> {
        self.stored_value(generator_names::STEPS_TO_B)
            .and_then(Data::as_i64)
    }

    fn set_steps_to_b(&mut self, steps: Option<i64>) -> Result<(), Refusal> {
        self.put(generator_names::STEPS_TO_B, Data::optional_whole(steps))
    }

    fn own_path(&self) -> Option<DriftPath> {
        let word = self.written_text(ClipSlotSetting::DIRECTION)?;
        DriftPath::from_plain(&Plain::Text(word))
    }

    fn set_path(&mut self, path: Option<DriftPath>) -> Result<(), Refusal> {
        let word = path.map(|path| Data::text(path.word()));
        self.put(ClipSlotSetting::DIRECTION, word)
    }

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

    fn own_version_number(&self, letter: &str, value: &str) -> Option<i64> {
        self.stored_value(&version_name(letter, value))
            .and_then(Data::as_i64)
    }

    fn set_version_number(
        &mut self,
        letter: &str,
        value: &str,
        number: Option<i64>,
    ) -> Result<(), Refusal> {
        self.put(&version_name(letter, value), Data::optional_whole(number))
    }

    fn own_version_text(&self, letter: &str, value: &str) -> Option<String> {
        self.written_text(&version_name(letter, value))
    }

    fn set_version_text(
        &mut self,
        letter: &str,
        value: &str,
        text: Option<String>,
    ) -> Result<(), Refusal> {
        self.put(&version_name(letter, value), Data::optional_text(text))
    }
}
