// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! When the generator starts again.

use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::{GENERATOR_RESTART, RESTARTS};

use crate::fields::field::{Edit, Field};
use crate::pages::generators::plugin_editor::views::{View, Written};
use crate::pages::generators::plugin_editor::Made;
use crate::tables::generator_views::RestartView;

impl View for RestartView {
    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        made.restart_field()
    }

    /// The first way of starting again leaves the setting out.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<Written> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        let is_first = chosen == RESTARTS[0];
        Some((GENERATOR_RESTART, (!is_first).then(|| Data::text(chosen))))
    }
}
