// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track of the song chosen by name, or none.

use llamatron_model::file::data::Data;
use llamatron_strings::marks;

use crate::document::settings::sorted_names;
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::pages::generators::plugin_editor::views::{View, Written};
use crate::pages::generators::plugin_editor::writing::data_text;
use crate::pages::generators::plugin_editor::Made;
use crate::tables::generator_views::TrackView;

impl View for TrackView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    /// None first, then the song's tracks by name, with the track written where the song has none of its name.
    fn fields(&'static self, made: &mut Made<'_>) -> Vec<Field> {
        let none = marks::MSG_NONE_SHOWN;
        let written = made.written(self.setting);
        let current = written.map_or(none.to_string(), data_text);
        let mut tracks = Vec::new();
        for track in made.app.document.song().track_names() {
            tracks.push(track.to_string());
        }
        if current != none && !tracks.contains(&current) {
            tracks.push(current.clone());
        }
        let mut choices = vec![none.to_string()];
        choices.extend(sorted_names(&tracks));
        let field = Field::choice(ChoiceField {
            label: self.label,
            choices,
            current: &current,
            ..ChoiceField::default()
        });
        vec![field.with_clear(none)]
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
