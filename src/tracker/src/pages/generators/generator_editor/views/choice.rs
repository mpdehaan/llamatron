// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field that chooses one of a setting's values.

use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::schema::validation::plain_data;

use crate::fields::field::{ChoiceField, Edit, Field};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::writing::{data_text, plain_text};
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::{label_of, ChoiceView};

/// The order a choice field lists its choices in: the table's, or by shown name, as every generator's Mode is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum ChoiceOrder {
    AsWritten,
    ByName,
}

impl ChoiceView {
    fn name_of(&self, choice: &str) -> String {
        self.setting
            .choice_names()
            .unwrap_or(&[])
            .iter()
            .find(|(named, _)| plain_text(named) == choice)
            .map_or(choice.to_string(), |(_, name)| name.to_string())
    }

    /// The field that chooses the setting's value, its choices in an order.
    pub(crate) fn choice_field(
        &self,
        builder: &GeneratorFieldBuilder<'_>,
        order: ChoiceOrder,
    ) -> Field {
        let written = builder.own_value(self.setting);
        let current = written.map_or_else(|| plain_text(&self.default), |value| data_text(&value));
        let mut named: Vec<(String, String)> = self
            .setting
            .choices()
            .iter()
            .map(|choice| {
                let choice = plain_text(choice);
                (self.name_of(&choice), choice)
            })
            .collect();
        if order == ChoiceOrder::ByName {
            named.sort_by_key(|(name, _)| name.to_lowercase());
        }
        let (names, choices) = named.into_iter().unzip();
        let parts = ChoiceField {
            label: label_of(self.setting),
            choices,
            names: self.setting.choice_names().map(|_| names),
            current: &current,
            shown: self.setting.choice_names().map(|_| self.name_of(&current)),
            ..ChoiceField::default()
        };
        Field::choice(parts)
    }
}

impl View for ChoiceView {
    fn setting(&self) -> Option<GeneratorField> {
        Some(self.setting)
    }

    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        vec![self.choice_field(builder, ChoiceOrder::AsWritten)]
    }

    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        let value = self
            .setting
            .choices()
            .iter()
            .find(|choice| plain_text(choice) == *chosen)
            .map_or_else(|| Data::text(chosen), plain_data);
        let is_default = value == plain_data(&self.default);
        Some((self.setting, (!is_default).then_some(value)))
    }
}
