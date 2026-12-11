// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of what a Musician plays in each kind of song section: a row for each kind the song's scenes are or the
//! Musician names, whether it plays there and how much.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::SECTION_KINDS;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::musician::{
    self, own_played_in_section, own_plays_in_section, BY_SECTION, SECTION_FORMS,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::scene;
use llamatron_strings::generator_texts::musician as texts;

use crate::fields::controls::table_row::{Caption, TableRowControl};
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::prelude::*;
use crate::widgets::panels::table::{widths, TableColumn};

/// Whether a Musician plays in a kind of section the section leaves out, which is left out of the file.
const PLAYS_LEFT_OUT: bool = true;

fn used_kinds(app: &App) -> Vec<String> {
    let mut kinds = Vec::new();
    for scene in app.document.song().scenes() {
        kinds.extend(scene.own(&scene::SECTION).map(str::to_string));
    }
    kinds
}

/// One kind of section's row of a Musician's sections table: the Musician and the kind.
#[derive(Clone)]
struct SectionSettings {
    generator_ref: GeneratorRef,
    kind: &'static str,
}

impl SectionSettings {
    fn write_plays(&self, app: &mut App, plays: bool) {
        let written = (plays != PLAYS_LEFT_OUT).then_some(plays);
        let kind = self.kind;
        self.generator_ref
            .change(app, |settings| musician::set_plays_in_section(settings, kind, written));
    }

    fn write_played(&self, app: &mut App, played: &str) {
        let written = (played != generators::WHOLE).then(|| played.to_string());
        let kind = self.kind;
        self.generator_ref
            .change(app, |settings| musician::set_played_in_section(settings, kind, written));
    }
}

/// The kinds of section a row shows: each the song's scenes are, or the Musician names, in the kinds' order.
fn kinds(app: &App, settings: &GeneratorSettings) -> Vec<&'static str> {
    let used = used_kinds(app);
    let mut kinds = Vec::new();
    for kind in SECTION_KINDS {
        let is_used = used.iter().any(|each| each == kind);
        let plays = own_plays_in_section(settings, kind);
        let played = own_played_in_section(settings, kind);
        if is_used || plays.is_some() || played.is_some() {
            kinds.push(*kind);
        }
    }
    kinds
}

fn column_widths() -> Vec<usize> {
    let toggle_marks = [marks::MSG_TOGGLE_ON, marks::MSG_FIELD_TOGGLE_OFF];
    let toggle_values = toggle_marks.map(str::to_string);
    let played_values: Vec<String> = SECTION_FORMS.iter().map(|form| form.to_string()).collect();
    let (toggle_picks, played_picks) = (false, true);
    widths(&[
        TableColumn::fitting(texts::MSG_PLAYS_LABEL, &toggle_values, toggle_picks),
        TableColumn::fitting(texts::MSG_PLAYED_LABEL, &played_values, played_picks),
    ])
}

fn cells(settings: &GeneratorSettings, section: SectionSettings) -> Vec<Field> {
    let kind = section.kind;
    let on = own_plays_in_section(settings, kind).unwrap_or(PLAYS_LEFT_OUT);
    let switched = section.clone();
    let toggle = Field::toggle(texts::MSG_PLAYS_LABEL, on)
        .on_press(move |app| switched.write_plays(app, !on));
    if !on {
        let sits_out = Field::fixed(texts::MSG_PLAYED_LABEL, marks::MSG_SITS_OUT_SHOWN);
        return vec![toggle, sits_out];
    }
    let played = own_played_in_section(settings, kind);
    let current = played.unwrap_or(generators::WHOLE.to_string());
    let how_much = Field::choice(ChoiceField {
        label: texts::MSG_PLAYED_LABEL,
        choices: SECTION_FORMS.iter().map(|form| form.to_string()).collect(),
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

/// The rows of a Musician's sections table, the first under the table's caption and its columns' headings.
pub(crate) fn section_rows(app: &App, generator_ref: &GeneratorRef) -> Vec<Field> {
    let Some(settings) = generator_ref.settings(&app.document) else {
        return Vec::new();
    };
    let widths = column_widths();
    let headings = vec![texts::MSG_PLAYS_LABEL.to_string(), texts::MSG_PLAYED_LABEL.to_string()];
    let mut rows = Vec::new();
    for (place, kind) in kinds(app, &settings).into_iter().enumerate() {
        let caption = (place == 0)
            .then(|| Caption { text: BY_SECTION.label().to_string(), headings: headings.clone() });
        let section = SectionSettings { generator_ref: generator_ref.clone(), kind };
        let row = TableRowControl {
            cells: cells(&settings, section),
            widths: widths.clone(),
            caption,
            remark: None,
        };
        rows.push(Field::row_of_cells(kind, row));
    }
    rows
}
