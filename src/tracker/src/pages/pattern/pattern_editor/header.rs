// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The header above the pattern editor's grids: the pattern's settings on two lines, the scale the pattern is heard
//! in and the steps shown.

use std::collections::BTreeMap;

use llamatron_math::Rational;
use llamatron_model::file::data::Data;
use llamatron_model::objects::naming::same_name;
use llamatron_model::schema::tables::limits::MAX_GATE;
use llamatron_model::schema::validation::written_length;
use llamatron_names::file_format::PatternSetting;
use llamatron_names::{file_format, fill};
use llamatron_strings::spoken::{as_title, as_words};
use llamatron_strings::{labels, marks, messages, named, names, shown};

use super::roll::Roll;
use super::PatternEditor;
use crate::music::patterns::{self, scale_half_steps, scale_root, scales_of_pattern};
use crate::page_core::app::App;
use crate::pages::pattern::pattern_editor::drawing::fraction;
use crate::screen::drawing::fit;
use crate::screen::text::{cell_width, Text};

/// What the header above a grid shows besides the pattern's own settings: the roll it reads them from, the width it
/// fits, the first step shown and the one after the last, and the cells the view adds to its second line.
pub(super) struct Header<'a> {
    pub(super) roll: &'a Roll<'a>,
    pub(super) width: usize,
    pub(super) steps: (usize, usize),
    pub(super) extra: Vec<String>,
}

/// The header lines laid out as columns of cells, each column as wide as its widest cell, a line's last cell as it is.
fn header_cells(lines: &[Vec<String>]) -> Vec<String> {
    let mut widths: BTreeMap<usize, usize> = BTreeMap::new();
    for cells in lines {
        for (column, cell) in cells[..cells.len() - 1].iter().enumerate() {
            let width = widths.entry(column).or_insert(0);
            *width = (*width).max(cell_width(cell));
        }
    }
    lines
        .iter()
        .map(|cells| {
            let mut padded: Vec<String> = cells[..cells.len() - 1]
                .iter()
                .enumerate()
                .map(|(column, cell)| fit(cell, widths[&column]))
                .collect();
            padded.push(cells[cells.len() - 1].clone());
            format!(
                "{}{}",
                marks::MSG_HEADER_INDENT,
                padded.join(marks::MSG_HEADER_CELL_GAP)
            )
        })
        .collect()
}

impl PatternEditor {
    fn steps_shown_text(&self, count: usize, first: usize, last: usize) -> String {
        if last - first >= count {
            return String::new();
        }
        let before = if first > 0 {
            marks::MSG_MORE_BEFORE
        } else {
            ""
        };
        let after = if last < count {
            marks::MSG_MORE_AFTER
        } else {
            ""
        };
        named(
            marks::MSG_STEPS_SHOWN,
            &[
                (fill::BEFORE, before.into()),
                (fill::FIRST, (first + 1).into()),
                (fill::LAST, last.into()),
                (fill::AFTER, after.into()),
            ],
        )
    }

    /// What the header says about the scale, followed by the number of notes the pattern was written for where a scale it
    /// plays under has another number.
    pub(super) fn scale_text(&self, app: &App, roll: &Roll<'_>) -> String {
        let said = self.scale_named(app, roll);
        let Some(length) = roll
            .pattern
            .stored_value(PatternSetting::SCALE_LENGTH)
            .and_then(Data::as_whole)
        else {
            return said;
        };
        let scales = scales_of_pattern(roll.setlist, app.document.song(), &self.name);
        let unsuited = scales
            .iter()
            .any(|scale| scale_half_steps(roll.setlist, scale).len() as i128 != length);
        if !unsuited {
            return said;
        }
        named(
            labels::MSG_WRITTEN_FOR,
            &[
                (fill::SCALE, said.as_str().into()),
                (fill::LENGTH, (length as i64).into()),
            ],
        )
    }

    /// What the header says about the scale: the one the rows are drawn in, that there are several, or that drums need
    /// none.
    fn scale_named(&self, app: &App, roll: &Roll<'_>) -> String {
        if roll.pattern.is_drum() {
            return shown::scale_heading(labels::MSG_NO_SCALE_NEEDED);
        }
        let scales = scales_of_pattern(roll.setlist, app.document.song(), &self.name);
        match scales.as_slice() {
            [] => shown::scale_heading(messages::MSG_NO_SCALE),
            [scale] => one_scale_heading(roll, scale),
            _ => labels::MSG_SEVERAL_SCALES.to_string(),
        }
    }

    /// The two lines above the grid: the pattern's steps, step size, kind and direction, then its time signature and
    /// what the view adds, with the steps shown at the right where not all are.
    pub(super) fn header_lines(&self, app: &App, header: Header<'_>) -> Vec<Text> {
        let Header {
            roll,
            width,
            steps: (first, last),
            extra,
        } = header;
        let pattern = roll.pattern;
        let drum = if pattern.is_drum() {
            marks::MSG_DRUM_ON
        } else {
            marks::MSG_DRUM_OFF
        };
        let whose = |setting: &str| {
            if pattern
                .stored_value(setting)
                .is_some_and(|value| !value.is_null())
            {
                ""
            } else {
                marks::MSG_FROM_SONG_SHOWN
            }
        };
        let step_size = named(
            marks::MSG_STEP_SIZE_SHOWN,
            &[
                (fill::SIZE, fraction(roll.step_size).as_str().into()),
                (fill::WHOSE, whose(PatternSetting::STEP_SIZE).into()),
            ],
        );
        let direction_name = pattern
            .direction()
            .unwrap_or_else(|| file_format::Direction::FORWARD.to_string());
        let direction = as_words(&direction_name);
        let first_cells = vec![
            named(
                marks::MSG_STEPS_HEADER,
                &[(
                    fill::STEPS,
                    pattern.step_count().to_string().as_str().into(),
                )],
            ),
            step_size,
            named(marks::MSG_DRUM_HEADER, &[(fill::DRUM, drum.into())]),
            named(
                marks::MSG_DIRECTION_HEADER,
                &[(fill::DIRECTION, direction.as_str().into())],
            ),
        ];
        let signature = pattern
            .time_signature()
            .unwrap_or_else(|| app.document.song().time_signature());
        let mut second_cells = vec![named(
            marks::MSG_TIME_SIGNATURE_SHOWN,
            &[
                (fill::SIGNATURE, signature.to_text().as_str().into()),
                (fill::WHOSE, whose(PatternSetting::TIME_SIGNATURE).into()),
            ],
        )];
        second_cells.extend(extra);
        let lines = header_cells(&[first_cells, second_cells]);
        let shown = self.steps_shown_text(pattern.step_count() as usize, first, last);
        let mut second = lines[1].clone();
        if !shown.is_empty() {
            second = format!(
                "{} {shown}",
                fit(&second, width.saturating_sub(cell_width(&shown) + 1))
            );
        }
        vec![Text::plain(&lines[0]), Text::plain(&second)]
    }

    /// The second header line's cells after Time on the roll: the scale and the entry size.
    pub(super) fn roll_extra(&self, app: &App, roll: &Roll<'_>) -> Vec<String> {
        let pattern = roll.pattern;
        let entry = app
            .document
            .song()
            .stored_value(file_format::SongSetting::ENTRY_SIZE);
        let pattern_entry = pattern
            .stored_value(PatternSetting::ENTRY_SIZE)
            .filter(|value| !value.is_null());
        let entry_size = pattern_entry
            .or(entry)
            .and_then(|value| written_length(value, Rational::whole(i128::from(MAX_GATE))).ok())
            .unwrap_or(roll.step_size);
        let entry_whose = if pattern_entry.is_some() {
            ""
        } else {
            marks::MSG_FROM_SONG_SHOWN
        };
        vec![
            self.scale_text(app, roll),
            named(
                marks::MSG_ENTRY_SIZE_SHOWN,
                &[
                    (fill::SIZE, fraction(entry_size).as_str().into()),
                    (fill::WHOSE, entry_whose.into()),
                ],
            ),
        ]
    }
}

/// The heading for the one scale a pattern's rows are drawn in: its name, followed by its root and kind where the name
/// is not the one the tracker makes from them.
fn one_scale_heading(roll: &Roll<'_>, scale: &str) -> String {
    let root = scale_root(roll.setlist, scale);
    let kind = match roll.setlist.named_scale(scale) {
        Some(found) => found.kind().as_str().unwrap_or("").to_string(),
        _ => String::new(),
    };
    let default = named(
        names::MSG_DEFAULT_SCALE_NAME,
        &[
            (fill::ROOT, root.as_str().into()),
            (fill::KIND, kind.as_str().into()),
        ],
    );
    let legacy = named(
        names::MSG_LEGACY_SCALE_NAME,
        &[
            (fill::ROOT, root.as_str().into()),
            (fill::KIND, as_title(&as_words(&kind)).as_str().into()),
        ],
    );
    if same_name(scale, &default) || same_name(scale, &legacy) {
        return shown::scale_heading(scale);
    }
    let notes = shown::scale_root_and_kind(&root, &kind);
    let name = patterns::shown_scale_name(scale);
    let with_notes = named(
        marks::MSG_SCALE_SHOWN,
        &[
            (fill::NAME, name.as_str().into()),
            (fill::NOTES, notes.as_str().into()),
        ],
    );
    shown::scale_heading(&with_notes)
}
