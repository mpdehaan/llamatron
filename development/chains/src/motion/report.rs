// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The melodic motion printed as three plain-text tables, a row for each collection's opening themes and for the rest
//! of its movements, then each period's and all of them together, each table followed by a legend of its columns.

use llamatron_names::fill;
use llamatron_strings::named;

use crate::motion::collections::PERIODS;
use crate::motion::counts::{MotionCounts, Share, MOVES};
use crate::motion::figure_counts::{FigureKey, FigureTally, Mode, MODES, PLACES, SPANS};
use crate::motion::{CorpusCounts, GroupCounts};
use crate::names::{COLUMN_GAP, NOTE_GAP};
use crate::texts::{
    ENDINGS_COLUMNS, FIGURE_COLUMNS, MOVES_COLUMNS, MSG_ALL, MSG_FIGURE_GROUP, MSG_LEGEND_LINE,
    MSG_MOTION_ENDINGS, MSG_MOTION_FIGURES, MSG_MOTION_MOVES, MSG_MOTION_TURNS, MSG_NO_VALUE,
    MSG_REST, MSG_THEME, TURNS_COLUMNS,
};

const PERCENT: f64 = 100.0;
/// The most found figures shown for each mode, span and place.
const FIGURES_SHOWN: usize = 8;

/// A group's name and its counts, as one pair of rows.
struct NamedGroup {
    name: String,
    counts: GroupCounts,
}

/// The report's lines: its three tables, each with its title and legend.
pub(crate) fn motion_report(corpus: &CorpusCounts) -> Vec<String> {
    let groups = named_groups(corpus);
    let mut lines = vec![MSG_MOTION_MOVES.to_string()];
    lines.extend(table(&MOVES_COLUMNS, &rows(&groups, moves_cells)));
    lines.push(MSG_MOTION_TURNS.to_string());
    lines.extend(table(&TURNS_COLUMNS, &rows(&groups, turns_cells)));
    lines.push(MSG_MOTION_ENDINGS.to_string());
    lines.extend(table(&ENDINGS_COLUMNS, &rows(&groups, endings_cells)));
    lines.push(MSG_MOTION_FIGURES.to_string());
    for mode in MODES {
        lines.extend(figure_tables(corpus, mode));
    }
    lines
}

/// The most found figures of each span and place in one mode, a table each under its title.
fn figure_tables(corpus: &CorpusCounts, mode: Mode) -> Vec<String> {
    let mut lines = Vec::new();
    for span in SPANS {
        for place in PLACES {
            let kept = corpus.figures.kept(mode, span, place);
            let title = named(
                MSG_FIGURE_GROUP,
                &[
                    (fill::MODE, mode.shown().into()),
                    (fill::LENGTH, span.shown().into()),
                    (fill::PLACE, place.shown().into()),
                    (fill::COUNT, kept.len().into()),
                ],
            );
            lines.push(title);
            let rows: Vec<Vec<String>> = kept
                .iter()
                .take(FIGURES_SHOWN)
                .map(|(key, tally)| figure_row(key, tally))
                .collect();
            lines.extend(table_lines(&FIGURE_COLUMNS, &rows));
        }
    }
    lines.extend(
        FIGURE_COLUMNS
            .iter()
            .map(|(heading, description)| legend_line(heading, description)),
    );
    lines
}

fn figure_row(key: &FigureKey, tally: &FigureTally) -> Vec<String> {
    let degrees: Vec<&str> = key.notes.iter().map(|note| note.degree.as_str()).collect();
    let starts: Vec<String> = key
        .notes
        .iter()
        .map(|note| note.start.to_string())
        .collect();
    let roles: Vec<&str> = key.notes.iter().map(|note| note.role.shown()).collect();
    vec![
        tally.count.to_string(),
        tally.pieces.len().to_string(),
        tally.collections.len().to_string(),
        degrees.join(NOTE_GAP),
        starts.join(NOTE_GAP),
        roles.join(NOTE_GAP),
    ]
}

/// Each collection with scores, then each period with scores, then all.
fn named_groups(corpus: &CorpusCounts) -> Vec<NamedGroup> {
    let mut groups: Vec<NamedGroup> = corpus
        .by_collection()
        .filter(|(_, counts)| counts.theme.pieces > 0)
        .map(|(collection, counts)| NamedGroup {
            name: collection.composer.to_string(),
            counts: counts.clone(),
        })
        .collect();
    let mut all = GroupCounts::default();
    for period in PERIODS {
        let mut counts = GroupCounts::default();
        for (_, each) in corpus
            .by_collection()
            .filter(|(collection, _)| collection.period == period)
        {
            counts.add(each);
        }
        all.add(&counts);
        if counts.theme.pieces > 0 {
            groups.push(NamedGroup {
                name: period.shown().to_string(),
                counts,
            });
        }
    }
    groups.push(NamedGroup {
        name: MSG_ALL.to_string(),
        counts: all,
    });
    groups
}

/// Two rows a group, its themes' and the rest's, each its name, its part, then the cells a table asks for.
fn rows(
    groups: &[NamedGroup],
    cells: fn(&GroupCounts, &MotionCounts) -> Vec<String>,
) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for group in groups {
        for (part, counts) in [
            (MSG_THEME, &group.counts.theme),
            (MSG_REST, &group.counts.rest),
        ] {
            let mut row = vec![group.name.clone(), part.to_string()];
            row.extend(cells(&group.counts, counts));
            rows.push(row);
        }
    }
    rows
}

fn moves_cells(group: &GroupCounts, counts: &MotionCounts) -> Vec<String> {
    let left_out = Share {
        hits: group.moments_left_out,
        chances: group.moments_read,
    };
    let mut cells = vec![
        counts.pieces.to_string(),
        counts.notes.to_string(),
        percent(left_out.value()),
    ];
    cells.extend(MOVES.iter().map(|kind| percent(counts.move_share(*kind))));
    cells
}

fn turns_cells(_: &GroupCounts, counts: &MotionCounts) -> Vec<String> {
    [
        counts.steps_falling(),
        counts.step_goes_on_up,
        counts.step_goes_on_down,
        counts.leap_outward_turns,
        counts.leap_inward_turns,
        counts.leap_lands_strong,
        counts.step_lands_strong,
    ]
    .iter()
    .map(|share| percent(share.value()))
    .collect()
}

fn endings_cells(_: &GroupCounts, counts: &MotionCounts) -> Vec<String> {
    let mut cells = vec![percent(counts.phrase_end_falls.value())];
    cells.extend(
        counts
            .phrase_end_on
            .iter()
            .map(|share| percent(share.value())),
    );
    cells.extend(counts.resolved.iter().map(|share| percent(share.value())));
    cells.push(
        counts
            .middle_span()
            .map_or(MSG_NO_VALUE.to_string(), |span| span.to_string()),
    );
    cells
}

fn percent(share: Option<f64>) -> String {
    share.map_or(MSG_NO_VALUE.to_string(), |value| {
        format!("{:.0}", value * PERCENT)
    })
}

/// A table's lines, then its legend.
fn table(columns: &[(&str, &str)], rows: &[Vec<String>]) -> Vec<String> {
    let mut lines = table_lines(columns, rows);
    lines.extend(
        columns
            .iter()
            .map(|(heading, description)| legend_line(heading, description)),
    );
    lines
}

/// A table's lines: its headings, then its rows, each column as wide as its widest cell.
fn table_lines(columns: &[(&str, &str)], rows: &[Vec<String>]) -> Vec<String> {
    let headings: Vec<String> = columns
        .iter()
        .map(|(heading, _)| heading.to_string())
        .collect();
    let widths: Vec<usize> = (0..headings.len())
        .map(|column| column_width(&headings, rows, column))
        .collect();
    std::iter::once(headings.as_slice())
        .chain(rows.iter().map(Vec::as_slice))
        .map(|cells| table_line(cells, &widths))
        .collect()
}

fn legend_line(heading: &str, description: &str) -> String {
    named(
        MSG_LEGEND_LINE,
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
