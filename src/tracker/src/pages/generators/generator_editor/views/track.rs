// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track of the song chosen by name, or none.

use llamatron_model::file::data::Data;
use llamatron_strings::marks;

use crate::document::settings::sorted_names;
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::writing::data_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::TrackView;

impl View for TrackView {
    fn setting(&self) -> Option<&'static str> {
        Some(self.setting)
    }

    /// None first, then the song's tracks by name, with the track written where the song has none of its name.
    fn fields(&'static self, made: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let none = marks::MSG_NONE_SHOWN;
        let written = made.stored_value(self.setting);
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
            leaves_out: Some(none),
            ..ChoiceField::default()
        });
        vec![field.with_clear(none)]
    }

    /// A track is written by its name; none, which leaves the setting out, comes as the field's clear.
    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        Some((self.setting, Some(Data::text(chosen))))
    }
}
