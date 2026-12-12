// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The columns of the Mod Matrix's table: each a route's setting, under its heading, as wide as its widest value.

use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_midi::MAX_CC_NUMBER;
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::synths;
use llamatron_synthesis::synth::matrix::offered::destination_names;
use llamatron_synthesis::synth::matrix::text::MSG_MATRIX_SOURCE_NAMES;
use llamatron_synthesis::synth::matrix::{
    self, AMOUNT, DESTINATION, MOST_AMOUNT, POLARITY, SOURCE, VIA,
};

use super::{amount_text, control_text};
use crate::fields::controls::table_row::Caption;
use crate::widgets::panels::table::{widths, TableColumn};

pub(super) struct MatrixColumn {
    heading: &'static str,
    values: fn(&Setlist) -> Vec<String>,
    picker: bool,
    pub(super) setting: SettingId,
}

pub(super) fn matrix_columns() -> Vec<MatrixColumn> {
    vec![
        MatrixColumn {
            heading: shown_name(&SOURCE),
            values: every_source_label,
            picker: true,
            setting: SOURCE.id(),
        },
        MatrixColumn {
            heading: shown_name(&VIA),
            values: every_source_label,
            picker: true,
            setting: VIA.id(),
        },
        MatrixColumn {
            heading: shown_name(&DESTINATION),
            values: every_destination_label,
            picker: true,
            setting: DESTINATION.id(),
        },
        MatrixColumn {
            heading: matrix::text::MSG_POLARITY_HEADING,
            values: every_polarity_label,
            picker: true,
            setting: POLARITY.id(),
        },
        MatrixColumn {
            heading: shown_name(&AMOUNT),
            values: every_amount_label,
            picker: false,
            setting: AMOUNT.id(),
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

    pub(super) fn widths(setlist: &Setlist) -> Vec<usize> {
        let every = matrix_columns();
        let columns: Vec<TableColumn<'_>> = every
            .iter()
            .map(|column| {
                TableColumn::fitting(column.heading, &(column.values)(setlist), column.picker)
            })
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

fn every_source_label(_setlist: &Setlist) -> Vec<String> {
    let mut sources = names_of(MSG_MATRIX_SOURCE_NAMES);
    sources.push(synths::MSG_MIDI_CC_CHOICE.to_string());
    sources.push(control_text(MAX_CC_NUMBER));
    sources
}

fn every_destination_label(_setlist: &Setlist) -> Vec<String> {
    names_of(destination_names())
}

fn every_polarity_label(_setlist: &Setlist) -> Vec<String> {
    matrix::text::MSG_POLARITY_MARKS.map(str::to_string).to_vec()
}

fn every_amount_label(setlist: &Setlist) -> Vec<String> {
    [-MOST_AMOUNT, MOST_AMOUNT].map(|amount| amount_text(amount, setlist)).to_vec()
}
