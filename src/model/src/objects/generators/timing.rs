// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Timing generator's settings: four parts, Glide, Shorten, Rush and Drag, each a row of steps lit or not, how long
//! each step is, and how much a lit step changes a note. Each getter gives the setting's default where the generator
//! leaves it out.

use llamatron_core::data::Data;
use llamatron_core::editing::refusal::Refusal;
use llamatron_math::Rational;

use crate::file::constants::file_format::PatternRowWords;
use crate::objects::generators::constants::generators;
use crate::objects::generators::GeneratorSettings;
use crate::schema::validation::{number, time_length, BarsOrLength};

/// The share of a whole note a lit Glide step glides over where the Timing names none, as a divisor.
const DEFAULT_GLIDE_DIVISOR: i128 = 128;
/// How many percent of its step a lit Shorten, Rush or Drag step changes a note by where the Timing names none.
const DEFAULT_SHORTEN_PERCENT: i64 = 70;
const DEFAULT_RUSH_PERCENT: i64 = 15;
const DEFAULT_DRAG_PERCENT: i64 = 20;
/// A share's whole, in percent.
const PERCENT: i128 = 100;

/// One of a Timing's four parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimingPart {
    Glide,
    Shorten,
    Rush,
    Drag,
}

impl TimingPart {
    /// The word the part's settings' names begin with in the file.
    pub(crate) fn word(self) -> &'static str {
        match self {
            TimingPart::Glide => PatternRowWords::GLIDE,
            TimingPart::Shorten => generators::SHORTEN,
            TimingPart::Rush => generators::RUSH,
            TimingPart::Drag => generators::DRAG,
        }
    }

    /// How many percent of its step a lit step changes a note by where the Timing names none; Glide's amount is a
    /// length, not a share.
    fn default_percent(self) -> i64 {
        match self {
            TimingPart::Glide | TimingPart::Shorten => DEFAULT_SHORTEN_PERCENT,
            TimingPart::Rush => DEFAULT_RUSH_PERCENT,
            TimingPart::Drag => DEFAULT_DRAG_PERCENT,
        }
    }
}

/// A Timing's settings, through its generator's settings.
pub trait TimingSettings {
    /// A part's row of steps, one true for each lit step; None where the Timing writes none.
    fn own_part_steps(&self, part: TimingPart) -> Option<Vec<bool>>;
    /// How long a part's step lasts, as written; None where it is the pattern's step.
    fn own_part_step(&self, part: TimingPart) -> Option<String>;
    /// How far a lit Glide step glides, as written; None where the Timing names none.
    fn own_glide_amount(&self) -> Option<String>;
    /// Stores how far a lit Glide step glides, written as the file writes a length, such as 1/32.
    fn set_glide_amount(&mut self, length: Option<String>) -> Result<(), Refusal>;
    /// A part's row of steps, each lit or not; empty where the Timing leaves the row out.
    fn part_steps(&self, part: TimingPart) -> Vec<bool>;
    fn set_part_steps(&mut self, part: TimingPart, steps: Option<Vec<bool>>)
        -> Result<(), Refusal>;
    /// How long each step of a part's row is; None where the row plays its clip's pattern's step.
    fn part_step(&self, part: TimingPart) -> Option<BarsOrLength>;
    /// Stores a part's step length, written as the file writes a length, such as 1/8.
    fn set_part_step(&mut self, part: TimingPart, length: Option<String>) -> Result<(), Refusal>;
    /// How far a lit Glide step glides, a share of a whole note: the Timing's own, else a hundred and twenty-eighth.
    fn glide_amount(&self) -> Rational;
    /// How much of its step a lit Shorten, Rush or Drag step changes a note by, in percent; None where the Timing leaves
    /// it out.
    fn own_part_percent(&self, part: TimingPart) -> Option<i64>;
    /// How much of its step a lit Shorten, Rush or Drag step changes a note by, as a share: the Timing's own, else the
    /// part's default.
    fn part_share(&self, part: TimingPart) -> Rational;
    fn set_part_percent(&mut self, part: TimingPart, percent: Option<i64>) -> Result<(), Refusal>;
}

impl TimingSettings for GeneratorSettings {
    fn own_part_steps(&self, part: TimingPart) -> Option<Vec<bool>> {
        let name =
            crate::objects::generators::constants::name_templates::timing_part_steps(part.word());
        let steps = self.stored_value(&name).and_then(Data::as_list)?;
        Some(steps.iter().map(Data::is_true).collect())
    }

    fn own_part_step(&self, part: TimingPart) -> Option<String> {
        self.written_text(&crate::objects::generators::constants::name_templates::timing_part_step(
            part.word(),
        ))
    }

    fn own_glide_amount(&self) -> Option<String> {
        self.written_text(
            &crate::objects::generators::constants::name_templates::timing_part_amount(
                TimingPart::Glide.word(),
            ),
        )
    }

    fn set_glide_amount(&mut self, length: Option<String>) -> Result<(), Refusal> {
        let name = crate::objects::generators::constants::name_templates::timing_part_amount(
            TimingPart::Glide.word(),
        );
        self.put(&name, Data::optional_text(length))
    }

    fn part_steps(&self, part: TimingPart) -> Vec<bool> {
        let name =
            crate::objects::generators::constants::name_templates::timing_part_steps(part.word());
        let steps = self.stored_value(&name).and_then(Data::as_list);
        steps.unwrap_or(&[]).iter().map(Data::is_true).collect()
    }

    fn set_part_steps(
        &mut self,
        part: TimingPart,
        steps: Option<Vec<bool>>,
    ) -> Result<(), Refusal> {
        let name =
            crate::objects::generators::constants::name_templates::timing_part_steps(part.word());
        let listed = steps.map(|steps| Data::List(steps.into_iter().map(Data::Bool).collect()));
        self.put(&name, listed)
    }

    fn part_step(&self, part: TimingPart) -> Option<BarsOrLength> {
        let name =
            crate::objects::generators::constants::name_templates::timing_part_step(part.word());
        let written = self.stored_value(&name)?;
        if written.is_null() {
            return None;
        }
        time_length(written).ok()
    }

    fn set_part_step(&mut self, part: TimingPart, length: Option<String>) -> Result<(), Refusal> {
        let name =
            crate::objects::generators::constants::name_templates::timing_part_step(part.word());
        self.put(&name, Data::optional_text(length))
    }

    fn glide_amount(&self) -> Rational {
        let name = crate::objects::generators::constants::name_templates::timing_part_amount(
            TimingPart::Glide.word(),
        );
        let written = self.stored_value(&name).filter(|value| !value.is_null());
        written
            .and_then(|value| number(value).ok())
            .unwrap_or(Rational::new(1, DEFAULT_GLIDE_DIVISOR))
    }

    fn own_part_percent(&self, part: TimingPart) -> Option<i64> {
        let name =
            crate::objects::generators::constants::name_templates::timing_part_amount(part.word());
        self.stored_value(&name).and_then(Data::as_i64)
    }

    fn part_share(&self, part: TimingPart) -> Rational {
        let percent = self.own_part_percent(part).unwrap_or(part.default_percent());
        Rational::new(i128::from(percent), PERCENT)
    }

    fn set_part_percent(&mut self, part: TimingPart, percent: Option<i64>) -> Result<(), Refusal> {
        let name =
            crate::objects::generators::constants::name_templates::timing_part_amount(part.word());
        self.put(&name, Data::optional_whole(percent))
    }
}
