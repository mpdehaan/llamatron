// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of what a Musician plays in each kind of song section: a row for each kind the song's scenes are or the
//! Musician names, whether it plays there and how much.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::value_error::ValueError;
use llamatron_core::editing::word::ClosedSet;
use llamatron_model::objects::choices::musician::SectionForm;
use llamatron_model::objects::choices::scene_section::SceneSection;
use llamatron_model::objects::generators::musician::{
    self, sections, MusicianSection, BY_SECTION, PLAYED, PLAYS,
};
use llamatron_model::objects::generators::GeneratorSettings;
use llamatron_model::objects::scene;

use crate::fields::controls::table_row::{Caption, TableRowControl};
use crate::fields::field::{ChoiceField, Edit, Field};
use crate::pages::generators::generator_ref::GeneratorRef;
use crate::prelude::*;
use crate::widgets::panels::table::{widths, TableColumn};

fn used_kinds(app: &App) -> Vec<String> {
    let mut kinds = Vec::new();
    for scene in app.session.document.song().scenes() {
        kinds.extend(scene.own(&scene::SECTION).map(|kind| kind.word().to_string()));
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
    /// Changes the Musician's section of the row's kind.
    fn write(
        &self,
        app: &mut App,
        change: impl FnOnce(&mut MusicianSection) -> Result<(), ValueError>,
    ) {
        let kind = self.kind;
        self.generator_ref.change(app, |settings| {
            let mut section = musician::section(settings, kind);
            change(&mut section)?;
            musician::set_section(settings, kind, &section)
        });
    }
}

/// The kinds of section a row shows: each the song's scenes are, or the Musician names, in the kinds' order.
fn kinds(app: &App, settings: &GeneratorSettings) -> Vec<&'static str> {
    let used = used_kinds(app);
    let named: Vec<String> = sections(settings).items.into_iter().map(|item| item.name).collect();
    let mut kinds = Vec::new();
    for kind in SceneSection::WORDS {
        let is_used = used.iter().any(|each| each == kind);
        if is_used || named.iter().any(|each| each == kind) {
            kinds.push(*kind);
        }
    }
    kinds
}

fn column_widths() -> Vec<usize> {
    let toggle_marks = [marks::MSG_TOGGLE_ON, marks::MSG_FIELD_TOGGLE_OFF];
    let toggle_values = toggle_marks.map(str::to_string);
    let played_values: Vec<String> =
        SectionForm::WORDS.iter().map(|form| form.to_string()).collect();
    let (toggle_picks, played_picks) = (false, true);
    widths(&[
        TableColumn::fitting(musician::MSG_PLAYS_LABEL, &toggle_values, toggle_picks),
        TableColumn::fitting(musician::MSG_PLAYED_LABEL, &played_values, played_picks),
    ])
}

fn cells(settings: &GeneratorSettings, row: SectionSettings) -> Vec<Field> {
    let section = musician::section(settings, row.kind);
    let on = section.get(&PLAYS);
    let switched = row.clone();
    let toggle = Field::toggle(musician::MSG_PLAYS_LABEL, on)
        .on_press(move |app| switched.write(app, |section| section.set(&PLAYS, Some(!on))));
    if !on {
        let sits_out = Field::fixed(musician::MSG_PLAYED_LABEL, marks::MSG_SITS_OUT_SHOWN);
        return vec![toggle, sits_out];
    }
    let how_much = Field::choice(ChoiceField {
        label: musician::MSG_PLAYED_LABEL,
        title: None,
        choices: SectionForm::WORDS.iter().map(|form| form.to_string()).collect(),
        current: section.get(&PLAYED).word(),
        ..ChoiceField::default()
    });
    let how_much = how_much.on_change(move |app, edit| {
        let Edit::Choice(chosen) = edit else { return };
        let form = SectionForm::from_word(chosen);
        row.write(app, |section| section.set(&PLAYED, form));
    });
    vec![toggle, how_much]
}

/// The rows of a Musician's sections table, the first under the table's caption and its columns' headings.
pub(crate) fn section_rows(app: &App, generator_ref: &GeneratorRef) -> Vec<Field> {
    let Some(settings) = generator_ref.settings(&app.session.document) else {
        return Vec::new();
    };
    let widths = column_widths();
    let headings =
        vec![musician::MSG_PLAYS_LABEL.to_string(), musician::MSG_PLAYED_LABEL.to_string()];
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
