// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The columns and cells of the Mod Matrix's table.

use llamatron_backend::parts::synth::matrix::{self, slot};
use llamatron_model::file::data::Data;
use llamatron_names::file_format::MATRIX_POLARITIES;
use llamatron_names::midi::MAX_CC_NUMBER;
use llamatron_names::{fill, spec};
use llamatron_strings::{labels, named, synths};

use super::choices::MatrixChoices;
use super::SourceCell;
use crate::fields::controls::table_row::Caption;
use crate::fields::field::{ChoiceField, Field, NumberField};
use crate::pages::set::instrument::values::text;
use crate::pages::set::instrument::wiring::{Wiring, Write};
use crate::pages::set::instrument::InstrumentEditor;
use crate::playback::instrument_sound::Sound;
use crate::widgets::panels::table::{widths, TableColumn};

pub(super) struct MatrixColumn {
    heading: &'static str,
    values: fn() -> Vec<String>,
    picker: bool,
    pub(super) cell: fn(&Lane<'_>, &mut Wiring) -> Field,
}

pub(super) fn matrix_columns() -> Vec<MatrixColumn> {
    vec![
        MatrixColumn {
            heading: shown_name(&slot::SOURCE),
            values: every_source_label,
            picker: true,
            cell: |lane, wiring| lane.source_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&slot::VIA),
            values: every_source_label,
            picker: true,
            cell: |lane, wiring| lane.via_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&slot::DESTINATION),
            values: every_destination_label,
            picker: true,
            cell: |lane, wiring| lane.destination_cell(wiring),
        },
        MatrixColumn {
            heading: matrix::texts::MSG_POLARITY_HEADING,
            values: every_polarity_label,
            picker: true,
            cell: |lane, wiring| lane.polarity_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&slot::AMOUNT),
            values: every_amount_label,
            picker: false,
            cell: |lane, wiring| lane.amount_cell(wiring),
        },
    ]
}

impl MatrixColumn {
    fn headings() -> Vec<String> {
        matrix_columns()
            .iter()
            .map(|column| column.heading.to_string())
            .collect()
    }

    pub(super) fn caption() -> Caption {
        Caption {
            text: String::new(),
            headings: MatrixColumn::headings(),
        }
    }

    pub(super) fn widths() -> Vec<usize> {
        let every = matrix_columns();
        let columns: Vec<TableColumn<'_>> = every
            .iter()
            .map(|column| TableColumn::fitting(column.heading, &(column.values)(), column.picker))
            .collect();
        widths(&columns)
    }
}

pub(super) fn shown_name(setting: &llamatron_backend::parts::Setting) -> &'static str {
    setting.shown.unwrap_or(setting.label)
}

fn names_of(table: &[(&str, &str)]) -> Vec<String> {
    table.iter().map(|(_, name)| name.to_string()).collect()
}

fn every_source_label() -> Vec<String> {
    let mut sources = names_of(labels::MSG_MATRIX_SOURCE_NAMES);
    sources.push(synths::MSG_MIDI_CC_CHOICE.to_string());
    sources.push(InstrumentEditor::cc_text(MAX_CC_NUMBER));
    sources
}

fn every_destination_label() -> Vec<String> {
    names_of(labels::MSG_MATRIX_DESTINATION_NAMES)
}

fn every_polarity_label() -> Vec<String> {
    matrix::texts::MSG_POLARITY_MARKS
        .map(str::to_string)
        .to_vec()
}

fn every_amount_label() -> Vec<String> {
    [-slot::MOST_AMOUNT, slot::MOST_AMOUNT]
        .map(InstrumentEditor::amount_text)
        .to_vec()
}

pub(super) struct Lane<'a> {
    pub(super) sound: &'a Sound,
    pub(super) number: usize,
    pub(super) choices: &'a MatrixChoices,
}

impl Lane<'_> {
    fn value(&self, name: &str) -> Data {
        self.sound.matrix_setting(self.number, name)
    }

    pub(super) fn label(&self, template: &str) -> String {
        named(template, &[(fill::NUMBER, self.number.into())])
    }

    fn write(&self, name: &'static str) -> Write {
        Write::Item(spec::MATRIX, self.number, name)
    }

    pub(super) fn source_cell(&self, wiring: &mut Wiring) -> Field {
        let cell = SourceCell {
            label: &self.label(slot::SOURCE.label),
            current: &text(&self.value(spec::SOURCE)),
            via: false,
        };
        let field = InstrumentEditor::source_field(&cell, self.choices);
        wiring.connected(self.write(spec::SOURCE), field)
    }

    fn via_cell(&self, wiring: &mut Wiring) -> Field {
        let cell = SourceCell {
            label: &self.label(slot::VIA.label),
            current: &text(&self.value(spec::VIA)),
            via: true,
        };
        let field = InstrumentEditor::source_field(&cell, self.choices);
        wiring.connected(self.write(spec::VIA), field)
    }

    fn destination_cell(&self, wiring: &mut Wiring) -> Field {
        wiring.connected(
            self.write(spec::DESTINATION),
            InstrumentEditor::destination_field(
                &self.label(slot::DESTINATION.label),
                &text(&self.value(spec::DESTINATION)),
                self.choices,
            ),
        )
    }

    fn polarity_cell(&self, wiring: &mut Wiring) -> Field {
        let polarity = text(&self.value(spec::POLARITY));
        let place = MATRIX_POLARITIES
            .iter()
            .position(|each| *each == polarity)
            .unwrap_or(0);
        let mark = matrix::texts::MSG_POLARITY_MARKS[place].to_string();
        let names = matrix::texts::MSG_POLARITY_NAMES
            .map(str::to_string)
            .to_vec();
        wiring.connected(
            self.write(spec::POLARITY),
            Field::choice(ChoiceField {
                label: &self.label(slot::POLARITY.label),
                choices: MATRIX_POLARITIES
                    .iter()
                    .map(|each| each.to_string())
                    .collect(),
                names: Some(names),
                current: &polarity,
                shown: Some(mark),
                ..ChoiceField::default()
            }),
        )
    }

    fn amount_cell(&self, wiring: &mut Wiring) -> Field {
        let amount = self.value(spec::AMOUNT).as_i64().unwrap_or(0);
        let highest = slot::MOST_AMOUNT;
        wiring.connected(
            self.write(spec::AMOUNT),
            Field::number(NumberField {
                label: &self.label(slot::AMOUNT.label),
                number: Some(amount),
                lowest: Some(-highest),
                highest: Some(highest),
                start: slot::AMOUNT.default.whole().unwrap_or(0),
                shown: Some(InstrumentEditor::amount_text(amount)),
                ..NumberField::default()
            }),
        )
    }
}
