// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a musician does with a setting left out, and a shape's fields.

use llamatron_model::file::data::Data;
use llamatron_names::file_format::{SHAPE_PARTS, SHAPE_THENS};
use llamatron_names::units::UNCHANGED_PERCENT;
use llamatron_names::{file_format, fill, generator_names};
use llamatron_strings::{labels, legends, marks, named};

use super::generator_fields::GeneratorFieldBuilder;
use super::writing::{data_text, plain_text};
use super::{LEAST_SHAPE_PERCENT, MOST_DENSITY_PERCENT, MOST_SHAPE_PERCENT, MOST_SWELL_PERCENT};
use crate::document::settings::named_in;
use crate::fields::field::{ChoiceField, Field, NumberField};
use crate::fields::settings_target::SettingsTarget;
use crate::tables::choices::musicians::{MusicianKind, MUSICIAN_DEFAULTS, MUSICIAN_KINDS};

impl<'a> GeneratorFieldBuilder<'a> {
    /// The musician's kind, which plays the instrument named: whether it plays pitches, and how it gives way and holds its notes.
    pub(super) fn musician_kind(&self) -> MusicianKind {
        let instrument = self
            .stored_value(file_format::TrackSetting::INSTRUMENT)
            .map_or("rhythm guitarist".to_string(), data_text);
        *MUSICIAN_KINDS
            .iter()
            .find(|kind| kind.instrument == instrument)
            .unwrap_or(&MUSICIAN_KINDS[0])
    }

    /// One of the musician's settings, or what the musician does with it left out.
    pub(super) fn musician_own(&self, setting: &str) -> String {
        if let Some(written) = self.stored_value(setting) {
            return data_text(written);
        }
        let kind = self.musician_kind();
        match setting {
            generator_names::GIVES_WAY => kind.gives_way.to_string(),
            file_format::SetlistSetting::NOTES => kind.notes.to_string(),
            _ => MUSICIAN_DEFAULTS
                .iter()
                .find(|(name, _)| *name == setting)
                .map_or(String::new(), |(_, value)| plain_text(value)),
        }
    }

    /// A shape's section, stored in a target: its heading, then its start and end, each a percentage, how long it
    /// takes, and what it does then.
    pub fn shape_fields<T: SettingsTarget>(&mut self, shape: &str, target: &T) -> Vec<Field> {
        let is_set = SHAPE_PARTS
            .iter()
            .any(|part| self.stored_value(&shape_setting(shape, part)).is_some());
        let heading = Field::heading(&named_in(labels::MSG_SHAPE_NAMES, shape), is_set);
        let parts = [
            (
                file_format::RampPart::START,
                self.shape_end_field(shape, file_format::RampPart::START),
            ),
            (
                file_format::RampPart::END,
                self.shape_end_field(shape, file_format::RampPart::END),
            ),
            (file_format::RampPart::OVER, self.shape_over_field(shape)),
            (file_format::ShapePart::THEN, self.shape_then_field(shape)),
        ];
        let mut fields = vec![heading];
        for (part, field) in parts {
            let labeled = field.with_label_override(&named_in(labels::MSG_SHAPE_PART_LABELS, part));
            fields.push(labeled.store_in_setting(target, &shape_setting(shape, part)));
        }
        fields
    }

    /// A shape's start or end, a percentage.
    fn shape_end_field(&self, shape: &str, part: &str) -> Field {
        let stored = self.stored_value(&shape_setting(shape, part));
        let percent = stored.and_then(Data::as_i64);
        let shown = percent.map_or(marks::MSG_NONE_SHOWN.to_string(), shape_percent_text);
        let (lowest, highest) = shape_percents(shape);
        Field::number(NumberField {
            label: &shape_label(shape, part),
            number: percent,
            lowest: Some(lowest),
            highest: Some(highest),
            start: UNCHANGED_PERCENT,
            shown: Some(shown),
            ..NumberField::default()
        })
        .with_clear(legends::What::CLEAR)
    }

    /// How long a shape takes.
    fn shape_over_field(&mut self, shape: &str) -> Field {
        let part = file_format::RampPart::OVER;
        self.time_field(
            &shape_label(shape, part),
            &shape_setting(shape, part),
            labels::MSG_WHOLE_SPAN,
        )
    }

    /// What a shape does once it has run.
    fn shape_then_field(&self, shape: &str) -> Field {
        let part = file_format::ShapePart::THEN;
        let stored = self.stored_value(&shape_setting(shape, part));
        let then = stored.map_or(SHAPE_THENS[0].to_string(), data_text);
        Field::choice(ChoiceField {
            label: &shape_label(shape, part),
            choices: SHAPE_THENS.iter().map(|each| each.to_string()).collect(),
            current: &then,
            ..ChoiceField::default()
        })
    }
}

/// The setting a shape's part is stored in.
fn shape_setting(shape: &str, part: &str) -> String {
    format!("{shape}_{part}")
}

/// A shape's part by its whole name, such as a prompt asks for it by.
fn shape_label(shape: &str, part: &str) -> String {
    let name = named_in(labels::MSG_SHAPE_NAMES, shape);
    named(
        &named_in(labels::MSG_SHAPE_FIELD_LABELS, part),
        &[(fill::SHAPE, name.as_str().into())],
    )
}

/// A shape's percentage as its field shows it.
fn shape_percent_text(percent: i64) -> String {
    named(
        marks::MSG_SHAPE_PERCENT_SHOWN,
        &[(fill::PERCENT, percent.into())],
    )
}

/// The lowest and highest percentages a shape starts or ends at.
fn shape_percents(shape: &str) -> (i64, i64) {
    match shape {
        file_format::Shape::DENSITY => (0, MOST_DENSITY_PERCENT),
        file_format::Shape::SWELL => (0, MOST_SWELL_PERCENT),
        _ => (LEAST_SHAPE_PERCENT, MOST_SHAPE_PERCENT),
    }
}
