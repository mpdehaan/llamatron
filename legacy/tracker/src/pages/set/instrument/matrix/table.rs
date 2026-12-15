// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mod Matrix's table as the tracker draws it: its columns' headings over the lanes, each column as wide as its
//! widest value.

use llamatron_model::objects::setlist::Setlist;
use llamatron_session::document::matrix_columns::matrix_columns;

use crate::fields::controls::table_row::Caption;
use crate::widgets::panels::table::{widths, TableColumn};

pub(super) fn matrix_caption() -> Caption {
    let headings = matrix_columns().iter().map(|column| column.heading.to_string()).collect();
    Caption { text: String::new(), headings }
}

pub(super) fn matrix_widths(setlist: &Setlist) -> Vec<usize> {
    let every = matrix_columns();
    let columns: Vec<TableColumn<'_>> = every
        .iter()
        .map(|column| {
            TableColumn::fitting(column.heading, &(column.values)(setlist), column.is_picker)
        })
        .collect();
    widths(&columns)
}
