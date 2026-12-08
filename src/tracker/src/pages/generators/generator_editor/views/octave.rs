// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lowest or the highest octave of a range, shown in the set's octave labels.

use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;

use crate::document::settings::shown_octave;
use crate::fields::field::{Edit, Field, NumberField};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::octave_edit::OctaveLimit;
use crate::tables::generator_views::{label_of, OctaveView};

impl OctaveView {
    fn end(&self, kind: &'static str) -> OctaveLimit {
        OctaveLimit {
            kind,
            setting: self.setting,
            label: label_of(self.setting),
            default: self.default,
        }
    }
}

impl View for OctaveView {
    fn setting(&self) -> Option<GeneratorField> {
        Some(self.setting)
    }

    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let end = self.end(builder.kind);
        let written =
            |field: GeneratorField| builder.own_value(field).as_ref().and_then(Data::as_i64);
        let octave = written(end.setting).unwrap_or(end.default);
        let (lowest, highest) = end.range(&written);
        let setlist = builder.app.document.setlist();
        let shown = |octave| shown_octave(setlist, octave);
        let default = shown(end.default);
        let field = Field::number(NumberField {
            label: label_of(end.setting),
            number: Some(shown(octave)),
            lowest: Some(shown(lowest)),
            highest: Some(shown(highest)),
            start: default,
            shown: None,
            ..NumberField::default()
        });
        vec![field.with_clear(&default.to_string())]
    }

    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Number(number) = edit else {
            return None;
        };
        let is_default = *number == self.default;
        Some((self.setting, (!is_default).then_some(Data::whole(*number))))
    }

    fn octave_limit(&self, kind: &'static str) -> Option<OctaveLimit> {
        Some(self.end(kind))
    }
}
