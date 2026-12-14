// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The columns of the Mod Matrix's table: each a route's setting under its heading, with every value it can show, so that
//! a front end makes it as wide as its widest.

use llamatron_core::editing::kind::ValueKind;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_midi::MAX_CC_NUMBER;
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::synths;
use llamatron_synthesis::synth::matrix::offered::{destination_names, source_names};
use llamatron_synthesis::synth::matrix::{
    self, AMOUNT, DESTINATION, MOST_AMOUNT, POLARITY, SOURCE, VIA,
};

use crate::document::shown_numbers::shown_number;
use crate::prelude::*;

pub struct MatrixColumn {
    pub heading: &'static str,
    pub values: fn(&Setlist) -> Vec<String>,
    pub is_picker: bool,
    pub setting: SettingId,
}

pub fn matrix_columns() -> Vec<MatrixColumn> {
    vec![
        MatrixColumn {
            heading: shown_name(&SOURCE),
            values: every_source_label,
            is_picker: true,
            setting: SOURCE.id(),
        },
        MatrixColumn {
            heading: shown_name(&VIA),
            values: every_source_label,
            is_picker: true,
            setting: VIA.id(),
        },
        MatrixColumn {
            heading: shown_name(&DESTINATION),
            values: every_destination_label,
            is_picker: true,
            setting: DESTINATION.id(),
        },
        MatrixColumn {
            heading: matrix::text::MSG_POLARITY_HEADING,
            values: every_polarity_label,
            is_picker: true,
            setting: POLARITY.id(),
        },
        MatrixColumn {
            heading: shown_name(&AMOUNT),
            values: every_amount_label,
            is_picker: false,
            setting: AMOUNT.id(),
        },
    ]
}

/// A route's Amount as its cell shows it.
pub fn amount_text(amount: i64, setlist: &Setlist) -> String {
    shown_number(&AMOUNT.format(), amount, setlist)
}

/// A CC a route reads, as its cell names it.
pub fn control_text(number: i64) -> String {
    named(matrix::text::MSG_CC_SHOWN, &[(fill::NUMBER, number.into())])
}

fn shown_name<K: ValueKind>(setting: &Setting<K>) -> &'static str {
    setting.short_label().unwrap_or(setting.label())
}

fn names_of(table: &[(&str, &str)]) -> Vec<String> {
    table.iter().map(|(_, name)| name.to_string()).collect()
}

fn every_source_label(_setlist: &Setlist) -> Vec<String> {
    let mut sources = names_of(source_names());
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
