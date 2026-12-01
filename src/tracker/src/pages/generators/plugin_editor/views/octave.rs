// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An end of a range of octaves.

use llamatron_model::file::data::Data;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::octave_edit::OctaveEnd;
use crate::pages::generators::plugin_editor::views::{View, Written};
use crate::pages::generators::plugin_editor::Made;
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

    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        let end = self.end(made.kind);
        made.octave_field(&end)
    }

    /// An octave is left out where it is the default.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<Written> {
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
