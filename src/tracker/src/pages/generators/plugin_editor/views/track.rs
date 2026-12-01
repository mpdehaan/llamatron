// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track of the song chosen by name, or none.

use llamatron_model::file::data::Data;
use llamatron_strings::marks;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::plugin_editor::views::{View, Written};
use crate::pages::generators::plugin_editor::Made;
use crate::tables::generator_views::TrackView;

impl View for TrackView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        made.track_field(self.setting, self.label)
    }

    /// A track is written by its name, and none leaves the setting out.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<Written> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        let is_none = chosen == marks::MSG_NONE_SHOWN;
        Some((self.setting, (!is_none).then(|| Data::text(chosen))))
    }
}
