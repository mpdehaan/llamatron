// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An end of a range of octaves, as a number in the set's octave labels.

use llamatron_model::file::data::Data;
use llamatron_strings::legends;

use crate::document::settings::shown_octave;
use crate::fields::field::{Edit, Field, NumberField};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::octave_edit::OctaveEnd;
use crate::tables::generator_views::OctaveView;

impl OctaveView {
    /// The end of a range of octaves the view shows on a kind of generator's page.
    fn end(&self, kind: &'static str) -> OctaveEnd {
        OctaveEnd {
            kind,
            setting: self.setting,
            label: self.label,
            default: self.default,
        }
    }
}

impl View for OctaveView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    /// The octave typed and stepped within the ends its description and the range's other end leave, Bksp giving
    /// back its default.
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let end = self.end(made.kind);
        let written = |setting: &str| made.stored_value(setting).and_then(Data::as_i64);
        let octave = written(end.setting).unwrap_or(end.default);
        let (lowest, highest) = end.range(&written);
        let setlist = made.app.document.get_setlist();
        let shown = |octave| shown_octave(setlist, octave);
        let default = shown(end.default);
        let field = Field::number(NumberField {
            label: end.label,
            number: Some(shown(octave)),
            lowest: Some(shown(lowest)),
            highest: Some(shown(highest)),
            start: default,
            shown: None,
            ..NumberField::default()
        });
        let field = field.with_enter(legends::What::EDIT);
        vec![field.with_clear(&default.to_string())]
    }

    /// An octave is left out where it is the default.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Number(number) = edit else {
            return None;
        };
        let is_default = *number == self.default;
        Some((self.setting, (!is_default).then_some(Data::whole(*number))))
    }

    fn octave_end(&self, kind: &'static str) -> Option<OctaveEnd> {
        Some(self.end(kind))
    }
}
