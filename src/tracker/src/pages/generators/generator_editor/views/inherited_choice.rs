// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A musician's setting whose first choice is to use the musician's default.

use llamatron_model::file::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_names::fill;
use llamatron_strings::named;

use crate::fields::field::{ChoiceField, Edit, Field};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::writing::plain_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::{label_of, InheritedChoiceView};

impl View for InheritedChoiceView {
    fn setting(&self) -> Option<GeneratorField> {
        Some(self.setting)
    }

    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let value = builder.musician_setting(self.setting);
        let is_from_above = builder.own_value(self.setting).is_none();
        let from_above = named(
            self.inherited_shown,
            &[(fill::VALUE, value.as_str().into())],
        );
        let current = if is_from_above {
            self.inherited_choice
        } else {
            value.as_str()
        };
        let shown = if is_from_above {
            from_above
        } else {
            value.clone()
        };
        let mut choices = vec![self.inherited_choice.to_string()];
        for choice in self.setting.choices() {
            choices.push(plain_text(&choice));
        }
        let field = Field::choice(ChoiceField {
            label: label_of(self.setting),
            choices,
            current,
            shown: Some(shown),
            ..ChoiceField::default()
        });
        vec![field.with_clear(self.inherited_what)]
    }

    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        let is_from_above = chosen == self.inherited_choice;
        Some((self.setting, (!is_from_above).then(|| Data::text(chosen))))
    }
}
