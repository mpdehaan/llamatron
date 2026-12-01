// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A choice whose first entry takes the value from above.

use llamatron_model::file::data::Data;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::plugin_editor::views::{View, Written};
use crate::pages::generators::plugin_editor::Made;
use crate::tables::generator_views::InheritedChoiceView;

impl View for InheritedChoiceView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        made.inherited_choice_field(self)
    }

    /// The entry that takes the value from above leaves the setting out.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<Written> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        let is_from_above = chosen == self.inherited_choice;
        Some((self.setting, (!is_from_above).then(|| Data::text(chosen))))
    }
}
