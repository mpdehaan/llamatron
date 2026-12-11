// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The columns and cells of the Mod Matrix's table.

use llamatron_core::editing::described::HasSettings;
use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::setting_declaration::SettingDeclaration;
use llamatron_core::editing::word::ClosedSet;
use llamatron_midi::MAX_CC_NUMBER;
use llamatron_strings::synths;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::matrix::settings::{MatrixRoute, Polarity};
use llamatron_synthesis::synth::matrix::text::{
    MSG_MATRIX_DESTINATION_NAMES, MSG_MATRIX_SOURCE_NAMES,
};
use llamatron_synthesis::synth::matrix::{
    self, AMOUNT, DESTINATION, MOST_AMOUNT, POLARITY, SOURCE, VIA,
};

use super::choices::MatrixChoices;
use super::SourceCell;
use crate::fields::controls::table_row::Caption;
use crate::fields::field::{ChoiceField, Field, NumberField};
use crate::pages::set::instrument::wiring::{Wiring, Write};
use crate::pages::set::instrument::InstrumentEditor;
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;
use crate::widgets::panels::table::{widths, TableColumn};

pub(super) struct MatrixColumn {
    heading: &'static str,
    values: fn() -> Vec<String>,
    picker: bool,
    pub(super) cell: fn(&RouteRow<'_>, &mut Wiring) -> Field,
}

pub(super) fn matrix_columns() -> Vec<MatrixColumn> {
    vec![
        MatrixColumn {
            heading: shown_name(&SOURCE),
            values: every_source_label,
            picker: true,
            cell: |lane, wiring| lane.source_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&VIA),
            values: every_source_label,
            picker: true,
            cell: |lane, wiring| lane.via_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&DESTINATION),
            values: every_destination_label,
            picker: true,
            cell: |lane, wiring| lane.destination_cell(wiring),
        },
        MatrixColumn {
            heading: matrix::text::MSG_POLARITY_HEADING,
            values: every_polarity_label,
            picker: true,
            cell: |lane, wiring| lane.polarity_cell(wiring),
        },
        MatrixColumn {
            heading: shown_name(&AMOUNT),
            values: every_amount_label,
            picker: false,
            cell: |lane, wiring| lane.amount_cell(wiring),
        },
    ]
}

impl MatrixColumn {
    fn headings() -> Vec<String> {
        matrix_columns().iter().map(|column| column.heading.to_string()).collect()
    }

    pub(super) fn caption() -> Caption {
        Caption { text: String::new(), headings: MatrixColumn::headings() }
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

fn shown_name<K: ValueKind>(setting: &SettingDeclaration<K>) -> &'static str {
    setting.short_label().unwrap_or(setting.label())
}

fn names_of(table: &[(&str, &str)]) -> Vec<String> {
    table.iter().map(|(_, name)| name.to_string()).collect()
}

fn every_source_label() -> Vec<String> {
    let mut sources = names_of(MSG_MATRIX_SOURCE_NAMES);
    sources.push(synths::MSG_MIDI_CC_CHOICE.to_string());
    sources.push(InstrumentEditor::cc_text(MAX_CC_NUMBER));
    sources
}

fn every_destination_label() -> Vec<String> {
    names_of(MSG_MATRIX_DESTINATION_NAMES)
}

fn every_polarity_label() -> Vec<String> {
    matrix::text::MSG_POLARITY_MARKS.map(str::to_string).to_vec()
}

fn every_amount_label() -> Vec<String> {
    [-MOST_AMOUNT, MOST_AMOUNT].map(InstrumentEditor::amount_text).to_vec()
}

pub(super) struct RouteRow<'a> {
    pub(super) sound: &'a Sound,
    pub(super) number: usize,
    pub(super) choices: &'a MatrixChoices,
}

impl RouteRow<'_> {
    fn route(&self) -> MatrixRoute {
        self.sound.matrix_route(self.number)
    }

    pub(super) fn label(&self, template: &str) -> String {
        named(template, &[(fill::NUMBER, self.number.into())])
    }

    fn write(&self, name: &'static str) -> Write {
        Write::Item(spec::MATRIX, self.number, name)
    }

    pub(super) fn source_cell(&self, wiring: &mut Wiring) -> Field {
        let cell = SourceCell {
            label: &self.label(SOURCE.label()),
            current: &self.route().get(&SOURCE),
            via: false,
        };
        let field = InstrumentEditor::source_field(&cell, self.choices);
        wiring.connected(self.write(spec::SOURCE), field)
    }

    fn via_cell(&self, wiring: &mut Wiring) -> Field {
        let cell = SourceCell {
            label: &self.label(VIA.label()),
            current: &self.route().get(&VIA),
            via: true,
        };
        let field = InstrumentEditor::source_field(&cell, self.choices);
        wiring.connected(self.write(spec::VIA), field)
    }

    fn destination_cell(&self, wiring: &mut Wiring) -> Field {
        wiring.connected(
            self.write(spec::DESTINATION),
            InstrumentEditor::destination_field(
                &self.label(DESTINATION.label()),
                self.route().get(&DESTINATION),
                self.choices,
            ),
        )
    }

    fn polarity_cell(&self, wiring: &mut Wiring) -> Field {
        let polarity = self.route().get(&POLARITY);
        let mark = matrix::text::MSG_POLARITY_MARKS[polarity.place()].to_string();
        let names = matrix::text::MSG_POLARITY_NAMES.iter().map(|(_, name)| name.to_string());
        wiring.connected(
            self.write(spec::POLARITY),
            Field::choice(ChoiceField {
                label: &self.label(POLARITY.label()),
                choices: Polarity::WORDS.iter().map(|each| each.to_string()).collect(),
                names: Some(names.collect()),
                current: polarity.word(),
                shown: Some(mark),
                ..ChoiceField::default()
            }),
        )
    }

    fn amount_cell(&self, wiring: &mut Wiring) -> Field {
        let amount = self.route().get(&AMOUNT);
        let highest = MOST_AMOUNT;
        wiring.connected(
            self.write(spec::AMOUNT),
            Field::number(NumberField {
                label: &self.label(AMOUNT.label()),
                number: Some(amount),
                lowest: Some(-highest),
                highest: Some(highest),
                start: AMOUNT.default_value(),
                shown: Some(InstrumentEditor::amount_text(amount)),
                ..NumberField::default()
            }),
        )
    }
}
