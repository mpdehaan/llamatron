// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field that chooses a track of the song, or none.

use llamatron_core::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;

use crate::document::settings::sorted_names;
use crate::fields::field::{ChoiceField, Clearing, Edit, Field};
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::writing::data_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::prelude::*;
use crate::tables::generator_views::{label_of, TrackView};

impl View for TrackView {
    fn setting(&self) -> Option<GeneratorField> {
        Some(self.setting)
    }

    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let none = marks::MSG_NONE_SHOWN;
        let written = builder.own_value(self.setting);
        let current = written.map_or(none.to_string(), |value| data_text(&value));
        let mut tracks = Vec::new();
        for track in builder.app.document.song().track_names() {
            tracks.push(track.to_string());
        }
        if current != none && !tracks.contains(&current) {
            tracks.push(current.clone());
        }
        let mut choices = vec![none.to_string()];
        choices.extend(sorted_names(&tracks));
        let field = Field::choice(ChoiceField {
            label: label_of(self.setting),
            choices,
            current: &current,
            leaves_out: Some(none),
            ..ChoiceField::default()
        });
        vec![field.with_clear(Clearing::Clear)]
    }

    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        Some((self.setting, Some(Data::text(chosen))))
    }
}
