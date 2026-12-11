// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds a musician's default settings.

use llamatron_model::objects::generators::field::GeneratorField;
use llamatron_model::objects::generators::musician::MusicianSettings;

use super::generator_fields::GeneratorFieldBuilder;
use super::writing::data_text;
use crate::tables::choices::musicians::{MusicianKind, MUSICIAN_KINDS};

impl<'a> GeneratorFieldBuilder<'a> {
    pub(super) fn musician_kind(&self) -> MusicianKind {
        let instrument = self.settings().player_name();
        *MUSICIAN_KINDS
            .iter()
            .find(|kind| kind.instrument == instrument)
            .unwrap_or(&MUSICIAN_KINDS[0])
    }

    /// A Musician's setting as written, else the player's own way where the setting is how it gives way or joins its
    /// notes.
    pub(super) fn musician_setting(&self, field: GeneratorField) -> String {
        if let Some(written) = self.own_value(field) {
            return data_text(&written);
        }
        let kind = self.musician_kind();
        match field {
            GeneratorField::GivesWay => kind.gives_way.to_string(),
            GeneratorField::MusicianNotes => kind.notes.to_string(),
            _ => String::new(),
        }
    }
}
