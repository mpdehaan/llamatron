// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A choice whose first entry takes the value from above, shown with what it takes.

use llamatron_model::file::data::Data;
use llamatron_names::fill;
use llamatron_strings::named;

use crate::fields::field::{ChoiceField, Edit, Field};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::writing::plain_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::InheritedChoiceView;

impl View for InheritedChoiceView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let value = made.musician_own(self.setting);
        let is_from_above = made.stored_value(self.setting).is_none();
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
        for choice in self.choices {
            choices.push(plain_text(choice));
        }
        let field = Field::choice(ChoiceField {
            label: self.label,
            choices,
            current,
            shown: Some(shown),
            ..ChoiceField::default()
        });
        vec![field.with_clear(self.inherited_what)]
    }

    /// The entry that takes the value from above leaves the setting out.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        let is_from_above = chosen == self.inherited_choice;
        Some((self.setting, (!is_from_above).then(|| Data::text(chosen))))
    }
}
