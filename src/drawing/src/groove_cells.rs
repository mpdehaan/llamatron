// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A groove's page as every front end draws it: its name, what its cells mean, and the row of its cells' amounts.

use llamatron_model::objects::groove::choice::groove_label;
use llamatron_model::objects::groove::factory::{groove_cells, is_factory_groove};
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::text::fill;
use llamatron_strings::{labels, marks, messages, named};

use crate::constants::styles::DIM;
use crate::frame::FrameEdge;
use crate::row_grid::{HeadingStyle, RowGridLine, VisibleRowSteps};
use crate::text::Text;

/// The lines of a groove's page, its steps those of a window: the heading the editor draws, the notes on its cells, and
/// its cells' numbers over their amounts, the cursor's amount chosen.
pub fn groove_lines(
    setlist: &Setlist,
    name: &str,
    heading: &dyn Fn(String, HeadingStyle) -> RowGridLine,
    window: VisibleRowSteps,
) -> Vec<RowGridLine> {
    let VisibleRowSteps { first, last, step, .. } = window;
    let (cells, length) = groove_cells(setlist, name);
    let title = named(
        marks::MSG_GROOVE_NAME_SHOWN,
        &[(fill::LABEL, labels::MSG_NAME_LABEL.into()), (fill::NAME, groove_label(name).into())],
    );
    let note = named(messages::MSG_GROOVE_NOTE, &[(fill::LENGTH, length.as_str().into())]);
    let mut lines = vec![
        heading(title, HeadingStyle::Bold),
        RowGridLine::Drawn(Text::styled(&note, DIM)),
        RowGridLine::Drawn(Text::styled(messages::MSG_GROOVE_REPEATS_NOTE, DIM)),
    ];
    if is_factory_groove(name) {
        lines.push(RowGridLine::Drawn(Text::styled(messages::MSG_FACTORY_GROOVE_NOTE, DIM)));
    }
    let count = last - first;
    lines.push(RowGridLine::Drawn(Text::default()));
    lines.push(RowGridLine::Rule { edge: FrameEdge::Top, count });
    lines.push(RowGridLine::Row {
        label: labels::MSG_CELL_ROW_LABEL.to_string(),
        cells: (first..last).map(|place| (place, (place + 1).to_string())).collect(),
        selected: None,
        bold: true,
    });
    let amounts = (first..last)
        .map(|place| (place, cells[place].map_or("None".to_string(), |cell| cell.to_string())))
        .collect();
    lines.push(RowGridLine::Row {
        label: labels::MSG_AMOUNT_ROW_LABEL.to_string(),
        cells: amounts,
        selected: Some(step),
        bold: false,
    });
    lines.push(RowGridLine::Rule { edge: FrameEdge::Bottom, count });
    lines
}
