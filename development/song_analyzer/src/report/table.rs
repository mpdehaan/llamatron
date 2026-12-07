// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A plain-text table: its headings, then its rows, each column as wide as its widest cell, and the legend under it
//! saying what each column measures.

use llamatron_names::fill;
use llamatron_strings::named;

use crate::names::{COLUMN_GAP, LEGEND_LINE};

/// A table's lines, then its legend's.
pub(crate) fn table_with_legend(columns: &[(&str, &str)], rows: &[Vec<String>]) -> Vec<String> {
    let headings: Vec<String> = columns
        .iter()
        .map(|(heading, _)| heading.to_string())
        .collect();
    let mut lines = table(&headings, rows);
    lines.extend(
        columns
            .iter()
            .map(|(heading, description)| legend_line(heading, description)),
    );
    lines
}

/// A table's lines: its headings, then its rows.
pub(crate) fn table(headings: &[String], rows: &[Vec<String>]) -> Vec<String> {
    let widths: Vec<usize> = (0..headings.len())
        .map(|column| column_width(headings, rows, column))
        .collect();
    std::iter::once(headings)
        .chain(rows.iter().map(Vec::as_slice))
        .map(|cells| table_line(cells, &widths))
        .collect()
}

fn legend_line(heading: &str, description: &str) -> String {
    named(
        LEGEND_LINE,
        &[
            (fill::NAME, heading.into()),
            (fill::DESCRIPTION, description.into()),
        ],
    )
}

fn column_width(headings: &[String], rows: &[Vec<String>], column: usize) -> usize {
    rows.iter()
        .filter_map(|cells| cells.get(column))
        .chain(std::iter::once(&headings[column]))
        .map(|cell| cell.chars().count())
        .max()
        .unwrap_or(0)
}

fn table_line(cells: &[String], widths: &[usize]) -> String {
    let padded: Vec<String> = cells
        .iter()
        .zip(widths)
        .map(|(cell, width)| format!("{cell:<width$}"))
        .collect();
    padded.join(COLUMN_GAP).trim_end().to_string()
}
