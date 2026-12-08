// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Shapes generator's settings: three shapes, Density, Swell and Articulate, each a start and an end in percent, how
//! long it takes and what it does after, and the Swell's accent. A shape is named by its word, such as density.

use llamatron_description::refusal::Refusal;
use llamatron_math::Rational;
use llamatron_names::file_format::{RampPart, ShapePart};
use llamatron_names::generator_names;

use crate::file::data::Data;
use crate::objects::generators::GeneratorSettings;
use crate::schema::validation::{time_length, TimeLength};

/// The name of one part of a shape, its shape's word and the part's joined by an underscore.
pub(crate) fn part_name(shape: &str, part: &str) -> String {
    [shape, "_", part].concat()
}

/// A percentage as the file writes it, whole or not; None for anything else.
fn percent(value: &Data) -> Option<Rational> {
    match value {
        Data::Whole(number) => Some(Rational::whole(*number)),
        Data::Float(number) => Some(Rational::from_float(*number)),
        _ => None,
    }
}

/// A Shapes generator's settings, through its generator's settings.
pub trait ShapesSettings {
    /// A shape's start as written, in whole percent; None where the generator leaves it out.
    fn own_shape_start(&self, shape: &str) -> Option<i64>;
    /// A shape's end as written, in whole percent; None where the generator leaves it out.
    fn own_shape_end(&self, shape: &str) -> Option<i64>;
    /// How long a shape takes, as written; None where it takes its run.
    fn own_shape_over(&self, shape: &str) -> Option<String>;
    /// Stores how long a shape takes, written as the file writes a length, such as 4.
    fn set_shape_over(&mut self, shape: &str, length: Option<String>) -> Result<(), Refusal>;
    fn set_shape_then(&mut self, shape: &str, then: Option<String>) -> Result<(), Refusal>;
    fn own_swell_accent(&self) -> Option<i64>;
    fn set_swell_accent(&mut self, accent: Option<i64>) -> Result<(), Refusal>;
    /// A shape's start, in percent; None where the generator leaves it out.
    fn shape_start(&self, shape: &str) -> Option<Rational>;
    /// A shape's end, in percent; None where the generator leaves it out.
    fn shape_end(&self, shape: &str) -> Option<Rational>;
    /// How long a shape takes; None where it takes its run.
    fn shape_over(&self, shape: &str) -> Option<TimeLength>;
    /// What a shape does after it has taken its length; None where the generator leaves it out.
    fn shape_then(&self, shape: &str) -> Option<String>;
    /// How much louder the Swell plays an accented step; nothing where the generator leaves it out.
    fn swell_accent(&self) -> i64;
    fn set_shape_start(&mut self, shape: &str, percent: Option<i64>) -> Result<(), Refusal>;
    fn set_shape_end(&mut self, shape: &str, percent: Option<i64>) -> Result<(), Refusal>;
}

impl ShapesSettings for GeneratorSettings {
    fn own_shape_start(&self, shape: &str) -> Option<i64> {
        self.stored_value(&part_name(shape, RampPart::START))
            .and_then(Data::as_i64)
    }

    fn own_shape_end(&self, shape: &str) -> Option<i64> {
        self.stored_value(&part_name(shape, RampPart::END))
            .and_then(Data::as_i64)
    }

    fn own_shape_over(&self, shape: &str) -> Option<String> {
        self.written_text(&part_name(shape, RampPart::OVER))
    }

    fn set_shape_over(&mut self, shape: &str, length: Option<String>) -> Result<(), Refusal> {
        let name = part_name(shape, RampPart::OVER);
        self.put(&name, Data::optional_text(length))
    }

    fn set_shape_then(&mut self, shape: &str, then: Option<String>) -> Result<(), Refusal> {
        let name = part_name(shape, ShapePart::THEN);
        self.put(&name, Data::optional_text(then))
    }

    fn own_swell_accent(&self) -> Option<i64> {
        self.stored_value(generator_names::SWELL_ACCENT)
            .and_then(Data::as_i64)
    }

    fn set_swell_accent(&mut self, accent: Option<i64>) -> Result<(), Refusal> {
        self.put(generator_names::SWELL_ACCENT, Data::optional_whole(accent))
    }

    fn shape_start(&self, shape: &str) -> Option<Rational> {
        self.stored_value(&part_name(shape, RampPart::START))
            .and_then(percent)
    }

    fn shape_end(&self, shape: &str) -> Option<Rational> {
        self.stored_value(&part_name(shape, RampPart::END))
            .and_then(percent)
    }

    fn shape_over(&self, shape: &str) -> Option<TimeLength> {
        let written = self.stored_value(&part_name(shape, RampPart::OVER))?;
        if written.is_null() {
            return None;
        }
        time_length(written).ok()
    }

    fn shape_then(&self, shape: &str) -> Option<String> {
        self.written_text(&part_name(shape, ShapePart::THEN))
            .filter(|then| !then.is_empty())
    }

    fn swell_accent(&self) -> i64 {
        self.stored_value(generator_names::SWELL_ACCENT)
            .and_then(Data::as_i64)
            .unwrap_or(0)
    }

    fn set_shape_start(&mut self, shape: &str, percent: Option<i64>) -> Result<(), Refusal> {
        let name = part_name(shape, RampPart::START);
        self.put(&name, Data::optional_whole(percent))
    }

    fn set_shape_end(&mut self, shape: &str, percent: Option<i64>) -> Result<(), Refusal> {
        let name = part_name(shape, RampPart::END);
        self.put(&name, Data::optional_whole(percent))
    }
}
