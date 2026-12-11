// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of what a musician plays in each kind of song section.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::SECTION_KINDS;
use llamatron_model::objects::generators::musician::MusicianSettings;
use llamatron_model::objects::scene;

use crate::fields::controls::table_row::{Caption, TableRowControl};
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::pages::generators::generator_editor::views::View;
use crate::pages::generators::generator_editor::writing::plain_text;
use crate::pages::generators::generator_editor::GeneratorFieldBuilder;
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::prelude::*;
use crate::tables::generator_views::SectionsView;
use crate::widgets::panels::table::{widths, TableColumn};

fn used_kinds(app: &App) -> Vec<String> {
    let mut kinds = Vec::new();
    for scene in app.document.song().scenes() {
        kinds.extend(scene.own(&scene::SECTION).map(str::to_string));
    }
    kinds
}

/// One kind of section's row of a Musician's sections table: the Musician, the kind, and each column's default, which
/// is left out of the file.
#[derive(Clone)]
struct SectionSettings {
    generator_ref: GeneratorRef,
    kind: &'static str,
    plays_default: bool,
    played_default: &'static str,
}

impl SectionSettings {
    fn write_plays(&self, app: &mut App, plays: bool) {
        let written = (plays != self.plays_default).then_some(plays);
        let kind = self.kind;
        self.generator_ref.change(app, |settings| settings.set_plays_in_section(kind, written));
    }

    fn write_played(&self, app: &mut App, played: &str) {
        let written = (played != self.played_default).then(|| played.to_string());
        let kind = self.kind;
        self.generator_ref.change(app, |settings| settings.set_played_in_section(kind, written));
    }
}

impl SectionsView {
    fn kinds(&self, builder: &GeneratorFieldBuilder<'_>) -> Vec<&'static str> {
        let used = used_kinds(builder.app);
        let mut kinds = Vec::new();
        for kind in SECTION_KINDS {
            let is_used = used.iter().any(|each| each == kind);
            let settings = builder.settings();
            let plays = settings.own_plays_in_section(kind);
            let played = settings.own_played_in_section(kind);
            if is_used || plays.is_some() || played.is_some() {
                kinds.push(*kind);
            }
        }
        kinds
    }

    fn widths(&self) -> Vec<usize> {
        let toggle_marks = [marks::MSG_TOGGLE_ON, marks::MSG_FIELD_TOGGLE_OFF];
        let toggle_values = toggle_marks.map(str::to_string);
        let mut played_values = Vec::new();
        for choice in self.played_choices {
            played_values.push(plain_text(choice));
        }
        let (toggle_picks, played_picks) = (false, true);
        widths(&[
            TableColumn::fitting(self.plays_label, &toggle_values, toggle_picks),
            TableColumn::fitting(self.played_label, &played_values, played_picks),
        ])
    }

    fn cells(&'static self, builder: &GeneratorFieldBuilder<'_>, kind: &'static str) -> Vec<Field> {
        let plays = builder.settings().own_plays_in_section(kind);
        let on = plays.unwrap_or(self.plays_default);
        let Some(generator_ref) = builder.generator_ref.clone() else {
            return Vec::new();
        };
        let section = SectionSettings {
            generator_ref,
            kind,
            plays_default: self.plays_default,
            played_default: self.played_default,
        };
        let switched = section.clone();
        let toggle =
            Field::toggle(self.plays_label, on).on_press(move |app| switched.write_plays(app, !on));
        if !on {
            let sits_out = Field::fixed(self.played_label, marks::MSG_SITS_OUT_SHOWN);
            return vec![toggle, sits_out];
        }
        let played = builder.settings().own_played_in_section(kind);
        let current = played.unwrap_or(self.played_default.to_string());
        let mut choices = Vec::new();
        for choice in self.played_choices {
            choices.push(plain_text(choice));
        }
        let how_much = Field::choice(ChoiceField {
            label: self.played_label,
            choices,
            current: &current,
            ..ChoiceField::default()
        });
        let how_much = how_much.on_change(move |app, edit| {
            if let Edit::Choice(chosen) = edit {
                section.write_played(app, chosen);
            }
        });
        vec![toggle, how_much]
    }

    fn caption(&self, headings: &[String]) -> Caption {
        Caption { text: self.caption.to_string(), headings: headings.to_vec() }
    }
}

impl View for SectionsView {
    fn fields(&'static self, builder: &mut GeneratorFieldBuilder<'_>) -> Vec<Field> {
        let widths = self.widths();
        let headings = vec![self.plays_label.to_string(), self.played_label.to_string()];
        let mut rows = Vec::new();
        for (place, kind) in self.kinds(builder).into_iter().enumerate() {
            let caption = (place == 0).then(|| self.caption(&headings));
            let row = TableRowControl {
                cells: self.cells(builder, kind),
                widths: widths.clone(),
                caption,
                remark: None,
            };
            rows.push(Field::row_of_cells(kind, row));
        }
        rows
    }

    fn has_own_field(&self) -> bool {
        false
    }
}
