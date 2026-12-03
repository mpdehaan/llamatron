// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A number drawn as a gauge from its lowest to its highest.

use llamatron_model::file::data::Data;

use crate::fields::field::{Edit, Field, NumberField};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::GaugeView;
use crate::widgets::controls::horizontal_gauge::{GaugeLayout, TextGauge};

impl View for GaugeView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let written = made.stored_value(self.setting).and_then(Data::as_whole);
        let number = written.map_or(self.default, |whole| whole as i64);
        let steps = self.highest - self.lowest;
        let place = number.to_string();
        let gauge = TextGauge {
            share: (number - self.lowest) as f64 / steps.max(1) as f64,
            cells: steps.max(0) as usize,
            value: &place,
            layout: GaugeLayout::Bare,
        };
        let field = Field::number(NumberField {
            label: self.label,
            number: Some(number),
            lowest: Some(self.lowest),
            highest: Some(self.highest),
            start: self.lowest,
            shown: Some(gauge.shown()),
            ..NumberField::default()
        });
        vec![field]
    }

    /// A gauge's number is left out where it is the default.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Number(number) = edit else {
            return None;
        };
        let is_default = *number == self.default;
        Some((self.setting, (!is_default).then_some(Data::whole(*number))))
    }
}
