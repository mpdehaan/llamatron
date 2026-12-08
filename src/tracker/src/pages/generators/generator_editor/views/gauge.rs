// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A number drawn as a gauge.

use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;

use crate::fields::field::{Edit, Field, NumberField};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::{label_of, GaugeView};
use crate::widgets::controls::horizontal_gauge::{gauge_origin, GaugeLayout, TextGauge};

impl View for GaugeView {
    fn setting(&self) -> Option<GeneratorField> {
        Some(self.setting)
    }

    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let written = builder
            .own_value(self.setting)
            .as_ref()
            .and_then(Data::as_whole);
        let number = written.map_or(self.default, |whole| whole as i64);
        let steps = self.highest - self.lowest;
        let place = number.to_string();
        let gauge = TextGauge {
            origin: gauge_origin(self.lowest, self.highest),
            share: (number - self.lowest) as f64 / steps.max(1) as f64,
            value: &place,
            layout: GaugeLayout::Bare(steps.max(0) as usize),
        };
        let field = Field::number(NumberField {
            label: label_of(self.setting),
            number: Some(number),
            lowest: Some(self.lowest),
            highest: Some(self.highest),
            start: self.lowest,
            shown: Some(gauge.shown()),
            ..NumberField::default()
        });
        vec![field]
    }

    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Number(number) = edit else {
            return None;
        };
        let is_default = *number == self.default;
        Some((self.setting, (!is_default).then_some(Data::whole(*number))))
    }
}
