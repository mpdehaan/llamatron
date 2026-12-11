// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The fields of a shape, as the Shapes tab of a scene and a clip and a Shapes generator's page show them: its heading,
//! and its start and end in percent, how long it takes and what it does after, each stored through its target's key.

use llamatron_core::data::Data;
use llamatron_core::editing::setting_declaration::SettingId;
use llamatron_core::editing::word::ClosedSet;
use llamatron_math::constants::units::UNCHANGED_PERCENT;
use llamatron_model::file::constants::file_format::SHAPE_THENS;
use llamatron_model::objects::choices::shape::{Shape, ShapePart};
use llamatron_model::objects::generators::shapes::shape_settings;

use crate::fields::field::{ChoiceField, Clearing, Field, NumberField};
use crate::fields::settings_target::SettingsTarget;
use crate::pages::generators::editors::time_field;
use crate::prelude::*;

/// A shape's heading, marked where one of its parts is set, and its four parts.
pub fn shape_fields<T: SettingsTarget<SettingId = SettingId>>(
    app: &App,
    shape: Shape,
    target: &T,
) -> Vec<Field> {
    let stored = |part: &ShapePart| target.stored_value(&app.document, part_key(shape, *part)?);
    let is_set = ShapePart::ALL.iter().any(|part| stored(part).is_some());
    let mut fields = vec![Field::heading(shape.shown_name(), is_set)];
    for part in ShapePart::ALL {
        fields.push(shape_part_field(app, target, shape, *part));
    }
    fields
}

/// The declared setting of one part of a shape, a scene's, a clip's and a Shapes generator's alike.
fn part_key(shape: Shape, part: ShapePart) -> Option<SettingId> {
    shape_settings(shape.word())?.id_of(part.word())
}

/// One part of a shape, labeled by the part and stored through its target's key for it.
pub(crate) fn shape_part_field<T: SettingsTarget<SettingId = SettingId>>(
    app: &App,
    target: &T,
    shape: Shape,
    part: ShapePart,
) -> Field {
    let key = part_key(shape, part);
    let stored = key.and_then(|key| target.stored_value(&app.document, key));
    let label = named(part.field_label(), &[(fill::SHAPE, shape.shown_name().into())]);
    let field = match part {
        ShapePart::Over => time_field(&label, stored, labels::MSG_WHOLE_SPAN),
        ShapePart::Then => then_field(&label, stored),
        ShapePart::Start | ShapePart::End => {
            let facts = key.and_then(|key| target.row_facts(&app.document, key));
            percent_field(&label, stored.as_ref(), facts.and_then(|facts| facts.range))
        }
    };
    let labeled = field.with_label_override(part.shown_name());
    match key {
        Some(key) => labeled.store_in_setting(target, key),
        None => labeled,
    }
}

/// A shape's start or end, showing its percent as written, stepping from a hundred where it has none.
fn percent_field(label: &str, stored: Option<&Data>, range: Option<(i64, i64)>) -> Field {
    let percent = stored.and_then(Data::as_i64);
    let as_percent =
        |percent: i64| named(marks::MSG_SHAPE_PERCENT_SHOWN, &[(fill::PERCENT, percent.into())]);
    let shown = percent.map_or(marks::MSG_NONE_SHOWN.to_string(), as_percent);
    Field::number(NumberField {
        label,
        number: percent,
        lowest: range.map(|(lowest, _)| lowest),
        highest: range.map(|(_, highest)| highest),
        start: UNCHANGED_PERCENT,
        shown: Some(shown),
        ..NumberField::default()
    })
    .with_clear(Clearing::Reset)
}

/// What a shape does after its length, as written, else what it does where it says nothing.
fn then_field(label: &str, stored: Option<Data>) -> Field {
    let then = stored.map_or(SHAPE_THENS[0].to_string(), |value| value.as_written());
    Field::choice(ChoiceField {
        label,
        choices: SHAPE_THENS.iter().map(|each| each.to_string()).collect(),
        current: &then,
        ..ChoiceField::default()
    })
}
