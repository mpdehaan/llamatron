// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field that chooses a track of the song, or none.

use llamatron_core::data::Data;
use llamatron_model::objects::generators::field::GeneratorField;

use crate::fields::field::{Edit, Field};
use crate::pages::generators::editors::track_field;
use crate::pages::generators::generator_editor::views::{SettingWrite, View};
use crate::pages::generators::generator_editor::writing::data_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::tables::generator_views::{label_of, TrackView};

impl View for TrackView {
    fn setting(&self) -> Option<GeneratorField> {
        Some(self.setting)
    }

    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let written = builder.own_value(self.setting).map(|value| data_text(&value));
        vec![track_field(builder.app, label_of(self.setting), written)]
    }

    fn stored(&self, edit: &Edit, _mode: Option<&str>) -> Option<SettingWrite> {
        let Edit::Choice(chosen) = edit else {
            return None;
        };
        Some((self.setting, Some(Data::text(chosen))))
    }
}
