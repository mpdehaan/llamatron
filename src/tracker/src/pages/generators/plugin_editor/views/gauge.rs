// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A number drawn as a gauge.

use llamatron_model::file::data::Data;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::plugin_editor::views::{View, Written};
use crate::pages::generators::plugin_editor::Made;
use crate::tables::generator_views::GaugeView;

impl View for GaugeView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        made.gauge_field(self)
    }

    /// A gauge's number is left out where it is the default.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<Written> {
        let Edit::Number(number) = edit else {
            return None;
        };
        let is_default = *number == self.default;
        Some((self.setting, (!is_default).then_some(Data::whole(*number))))
    }
}
