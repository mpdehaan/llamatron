// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds a musician's default settings, and builds the fields of a shape.

use llamatron_core::data::Data;
use llamatron_math::constants::units::UNCHANGED_PERCENT;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{SHAPE_PARTS, SHAPE_THENS};
use llamatron_model::objects::choices::shape::{Shape, ShapePart};
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::objects::generators::musician::MusicianSettings;
use llamatron_model::objects::named_choice::{shown_name_or_word, NamedChoice};

use super::generator_fields::GeneratorFieldBuilder;
use super::writing::data_text;
use super::{LEAST_SHAPE_PERCENT, MOST_DENSITY_PERCENT, MOST_SHAPE_PERCENT, MOST_SWELL_PERCENT};
use crate::fields::field::{ChoiceField, Clearing, Field, NumberField};
use crate::fields::settings_target::SettingsTarget;
use crate::prelude::*;
use crate::tables::choices::musicians::{MusicianKind, MUSICIAN_KINDS};

impl<'a> GeneratorFieldBuilder<'a> {
    pub(super) fn musician_kind(&self) -> MusicianKind {
        let instrument = self.settings().player_name();
        *MUSICIAN_KINDS
            .iter()
            .find(|kind| kind.instrument == instrument)
            .unwrap_or(&MUSICIAN_KINDS[0])
    }

    /// A Musician's setting as written, else the player's own way where the setting is how it gives way or joins its
    /// notes.
    pub(super) fn musician_setting(&self, field: GeneratorField) -> String {
        if let Some(written) = self.own_value(field) {
            return data_text(&written);
        }
        let kind = self.musician_kind();
        match field {
            GeneratorField::GivesWay => kind.gives_way.to_string(),
            GeneratorField::MusicianNotes => kind.notes.to_string(),
            _ => String::new(),
        }
    }

    pub fn shape_fields<T: SettingsTarget>(&mut self, shape: &str, target: &T) -> Vec<Field> {
        let document = &self.app.document;
        let stored = |part: &str| {
            let key = target.shape_key(shape, part)?;
            target.stored_value(document, key)
        };
        let is_set = SHAPE_PARTS.iter().any(|part| stored(part).is_some());
        let start = stored(file_format::RampPartWords::START);
        let end = stored(file_format::RampPartWords::END);
        let over = stored(file_format::RampPartWords::OVER);
        let then = stored(file_format::ShapePartWords::THEN);
        let heading = Field::heading(shown_name_or_word::<Shape>(shape), is_set);
        let parts = [
            (
                file_format::RampPartWords::START,
                shape_end_field(shape, file_format::RampPartWords::START, start.as_ref()),
            ),
            (
                file_format::RampPartWords::END,
                shape_end_field(shape, file_format::RampPartWords::END, end.as_ref()),
            ),
            (file_format::RampPartWords::OVER, self.shape_over_field(shape, over)),
            (file_format::ShapePartWords::THEN, shape_then_field(shape, then)),
        ];
        let mut fields = vec![heading];
        for (part, field) in parts {
            let labeled = field.with_label_override(shown_name_or_word::<ShapePart>(part));
            let stored = match target.shape_key(shape, part) {
                Some(key) => labeled.store_in_setting(target, key),
                None => labeled,
            };
            fields.push(stored);
        }
        fields
    }

    fn shape_over_field(&mut self, shape: &str, over: Option<Data>) -> Field {
        let part = file_format::RampPartWords::OVER;
        self.time_field(&shape_label(shape, part), over, labels::MSG_WHOLE_SPAN)
    }
}

/// A shape's start or end field, showing its percent as written.
fn shape_end_field(shape: &str, part: &str, stored: Option<&Data>) -> Field {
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
    .with_clear(Clearing::Reset)
}

/// A shape's Then field, showing what it does after its length as written.
fn shape_then_field(shape: &str, stored: Option<Data>) -> Field {
    let part = file_format::ShapePartWords::THEN;
    let then = stored.map_or(SHAPE_THENS[0].to_string(), |value| data_text(&value));
    Field::choice(ChoiceField {
        label: &shape_label(shape, part),
        choices: SHAPE_THENS.iter().map(|each| each.to_string()).collect(),
        current: &then,
        ..ChoiceField::default()
    })
}

fn shape_label(shape: &str, part: &str) -> String {
    let name = shown_name_or_word::<Shape>(shape).to_string();
    named(
        ShapePart::named(part).map_or(part, |known| known.field_label()),
        &[(fill::SHAPE, name.as_str().into())],
    )
}

fn shape_percent_text(percent: i64) -> String {
    named(marks::MSG_SHAPE_PERCENT_SHOWN, &[(fill::PERCENT, percent.into())])
}

fn shape_percents(shape: &str) -> (i64, i64) {
    match shape {
        file_format::ShapeWords::DENSITY => (0, MOST_DENSITY_PERCENT),
        file_format::ShapeWords::SWELL => (0, MOST_SWELL_PERCENT),
        _ => (LEAST_SHAPE_PERCENT, MOST_SHAPE_PERCENT),
    }
}
