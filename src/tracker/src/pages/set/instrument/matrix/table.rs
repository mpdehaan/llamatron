// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix's table: its columns, each with its heading and width, and the cells of a lane.

use llamatron_backend::parts::synth::matrix::{self, slot};
use llamatron_model::file::data::Data;
use llamatron_model::schema::tables::file_format::MATRIX_POLARITIES;
use llamatron_names::midi::MAX_CC_NUMBER;
use llamatron_names::{fill, spec};
use llamatron_strings::{labels, named, synths};

use super::offers::MatrixOffers;
use super::SourceCell;
use crate::fields::controls::table_row::Caption;
use crate::fields::field::{ChoiceField, Field, NumberField};
use crate::pages::set::instrument::values::text;
use crate::pages::set::instrument::wiring::{Wiring, Write};
use crate::pages::set::instrument::InstrumentEditor;
use crate::playback::instrument_sound::Sound;
use crate::widgets::panels::table::{widths, TableColumn};

/// One column of the Mod Matrix table, the one place each column is written: its heading, every value a cell of it can
/// show, from which its width is worked out, whether a cell opens a picker, and how a lane's cell is made.
pub(super) struct MatrixColumn {
    heading: &'static str,
    values: fn() -> Vec<String>,
    picker: bool,
    pub(super) cell: fn(&Lane<'_>, &mut Wiring) -> Field,
}

/// The Mod Matrix table's columns, in their order: Source, Via, Moves, the polarity's mark and Amount.
pub(super) fn matrix_columns() -> Vec<MatrixColumn> {
    vec![
        MatrixColumn {
            heading: shown_name(&slot::SOURCE),
            values: every_source_shown,
            picker: true,
            cell: |lane, wiring| lane.source_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&slot::VIA),
            values: every_source_shown,
            picker: true,
            cell: |lane, wiring| lane.via_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&slot::DESTINATION),
            values: every_destination_shown,
            picker: true,
            cell: |lane, wiring| lane.destination_cell(wiring),
        },
        MatrixColumn {
            heading: matrix::texts::MSG_POLARITY_HEADING,
            values: every_polarity_shown,
            picker: true,
            cell: |lane, wiring| lane.polarity_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&slot::AMOUNT),
            values: every_amount_shown,
            picker: false,
            cell: |lane, wiring| lane.amount_cell(wiring),
        },
    ]
}

impl MatrixColumn {
    /// The table's headings, a column each.
    fn headings() -> Vec<String> {
        matrix_columns()
            .iter()
            .map(|column| column.heading.to_string())
            .collect()
    }

    /// What stands above the table's first lane: no caption, and each column's heading.
    pub(super) fn caption() -> Caption {
        Caption {
            text: String::new(),
            headings: MatrixColumn::headings(),
        }
    }

    /// The table's column widths, every value a cell can show counted, so that a column never moves as its values step.
    pub(super) fn widths() -> Vec<usize> {
        let every = matrix_columns();
        let columns: Vec<TableColumn<'_>> = every
            .iter()
            .map(|column| TableColumn::fitting(column.heading, &(column.values)(), column.picker))
            .collect();
        widths(&columns)
    }
}

/// A slot setting's name as the table's heading shows it: its shown name, or its label where it has none.
pub(super) fn shown_name(setting: &llamatron_backend::parts::Setting) -> &'static str {
    setting.shown.unwrap_or(setting.label)
}

/// Every name a table's entries show.
fn names_of(table: &[(&str, &str)]) -> Vec<String> {
    table.iter().map(|(_, name)| name.to_string()).collect()
}

/// Every value a Source or Via cell can show: every source, MIDI CC, and a CC of the most digits.
fn every_source_shown() -> Vec<String> {
    let mut sources = names_of(labels::MSG_MATRIX_SOURCE_NAMES);
    sources.push(synths::MSG_MIDI_CC_CHOICE.to_string());
    sources.push(InstrumentEditor::cc_shown(MAX_CC_NUMBER));
    sources
}

/// Every value a Moves cell can show: every destination.
fn every_destination_shown() -> Vec<String> {
    names_of(labels::MSG_MATRIX_DESTINATION_NAMES)
}

/// Every value a polarity cell can show: each polarity's mark.
fn every_polarity_shown() -> Vec<String> {
    matrix::texts::MSG_POLARITY_MARKS
        .map(str::to_string)
        .to_vec()
}

/// Every value an Amount cell can show, counted at both ends.
fn every_amount_shown() -> Vec<String> {
    [-slot::MOST_AMOUNT, slot::MOST_AMOUNT]
        .map(InstrumentEditor::amount_shown)
        .to_vec()
}

/// One lane of the Mod Matrix table as it is drawn: the sound, the lane's number, and what the matrix offers.
pub(super) struct Lane<'a> {
    pub(super) sound: &'a Sound,
    pub(super) number: usize,
    pub(super) offers: &'a MatrixOffers,
}

impl Lane<'_> {
    /// One of the lane's slot settings, as it stands.
    fn value(&self, name: &str) -> Data {
        self.sound.matrix_setting(self.number, name)
    }

    /// A slot setting's label, numbered for this lane.
    pub(super) fn label(&self, template: &str) -> String {
        named(template, &[(fill::NUMBER, self.number.into())])
    }

    /// The write a cell of a slot setting makes.
    fn write(&self, name: &'static str) -> Write {
        Write::Item(spec::MATRIX, self.number, name)
    }

    /// The lane's Source cell.
    pub(super) fn source_cell(&self, wiring: &mut Wiring) -> Field {
        let cell = SourceCell {
            label: &self.label(slot::SOURCE.label),
            current: &text(&self.value(spec::SOURCE)),
            via: false,
        };
        let field = InstrumentEditor::source_field(&cell, self.offers);
        wiring.wired(self.write(spec::SOURCE), field)
    }

    /// The lane's Via cell, which offers no source that is a Source only.
    fn via_cell(&self, wiring: &mut Wiring) -> Field {
        let cell = SourceCell {
            label: &self.label(slot::VIA.label),
            current: &text(&self.value(spec::VIA)),
            via: true,
        };
        let field = InstrumentEditor::source_field(&cell, self.offers);
        wiring.wired(self.write(spec::VIA), field)
    }

    /// The lane's Moves cell.
    fn destination_cell(&self, wiring: &mut Wiring) -> Field {
        wiring.wired(
            self.write(spec::DESTINATION),
            InstrumentEditor::destination_field(
                &self.label(slot::DESTINATION.label),
                &text(&self.value(spec::DESTINATION)),
                self.offers,
            ),
        )
    }

    /// The lane's polarity cell, shown as its mark.
    fn polarity_cell(&self, wiring: &mut Wiring) -> Field {
        let polarity = text(&self.value(spec::POLARITY));
        let place = MATRIX_POLARITIES
            .iter()
            .position(|each| *each == polarity)
            .unwrap_or(0);
        let mark = matrix::texts::MSG_POLARITY_MARKS[place].to_string();
        wiring.wired(
            self.write(spec::POLARITY),
            Field::choice(ChoiceField {
                label: &self.label(slot::POLARITY.label),
                choices: MATRIX_POLARITIES
                    .iter()
                    .map(|each| each.to_string())
                    .collect(),
                current: &polarity,
                shown: Some(mark),
                ..ChoiceField::default()
            })
            .with_choice_labels(
                matrix::texts::MSG_POLARITY_NAMES
                    .map(str::to_string)
                    .to_vec(),
            ),
        )
    }

    /// The lane's Amount cell, stepped between the most either way.
    fn amount_cell(&self, wiring: &mut Wiring) -> Field {
        let amount = self.value(spec::AMOUNT).as_i64().unwrap_or(0);
        let highest = slot::MOST_AMOUNT;
        wiring.wired(
            self.write(spec::AMOUNT),
            Field::number(NumberField {
                label: &self.label(slot::AMOUNT.label),
                number: Some(amount),
                lowest: Some(-highest),
                highest: Some(highest),
                start: slot::AMOUNT.default.whole().unwrap_or(0),
                shown: Some(InstrumentEditor::amount_shown(amount)),
                ..NumberField::default()
            }),
        )
    }
}
