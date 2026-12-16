// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the grid of a one-row editor, such as a groove's cells or an arpeggiator's offsets.

use crate::boxes::Weight;
use crate::frame::{Frame, FrameEdge};
use crate::geometry::{Size, WidgetArea};
use crate::map::Map;
use crate::text::{cell_width, Text};
use crate::theme::{style_of, TextRole};
use crate::{fit, fit_aligned, Align};

pub const LABEL_WIDTH: usize = 8;
const BAR_WIDTH: usize = 1;
/// The column a row's first cell starts at: after the bar, the label and the bar after it.
const FIRST_CELL_LEFT: usize = BAR_WIDTH + LABEL_WIDTH + BAR_WIDTH;
const HEADING_GAP: &str = " ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadingStyle {
    Dim,
    Bold,
    Plain,
}

impl HeadingStyle {
    fn role(self) -> TextRole {
        match self {
            HeadingStyle::Dim => TextRole::Remark,
            HeadingStyle::Bold => TextRole::Heading,
            HeadingStyle::Plain => TextRole::Plain,
        }
    }
}

pub enum RowGridLine {
    Heading { text: String, style: HeadingStyle, steps_text: String },
    Rule { edge: FrameEdge, count: usize },
    Row { label: String, cells: Vec<(usize, String)>, selected: Option<usize>, bold: bool },
    Drawn(Text),
}

/// The steps a one-row editor shows: the first, and the one past the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleRowSteps {
    pub first: usize,
    pub last: usize,
}

impl VisibleRowSteps {
    /// The steps of a row of a count shown where there is room for some, a room's worth at a time, those around the
    /// cursor's step, the last as many as the first.
    pub fn around(count: usize, step: usize, room: usize) -> VisibleRowSteps {
        let shown = room.max(1);
        let first = (step / shown * shown).min(count.saturating_sub(shown));
        VisibleRowSteps { first, last: (first + shown).min(count) }
    }

    /// How many steps are shown.
    pub fn count(&self) -> usize {
        self.last - self.first
    }
}

pub struct RowGrid {
    pub lines: Vec<RowGridLine>,
    pub cell_width: usize,
}

impl RowGrid {
    fn line(&self, line: &RowGridLine, width: usize) -> Text {
        match line {
            RowGridLine::Drawn(text) => text.clone(),
            RowGridLine::Rule { edge, count } => {
                let mut cells = vec![LABEL_WIDTH];
                cells.extend(vec![self.cell_width; *count]);
                let rule = Frame::new(Weight::Light).rule(*edge, &cells);
                Text::styled(&rule, style_of(TextRole::Remark))
            }
            RowGridLine::Row { .. } => self.row_line(line),
            RowGridLine::Heading { text, style, steps_text } => {
                heading_line(text, *style, steps_text, width)
            }
        }
    }

    fn row_line(&self, row: &RowGridLine) -> Text {
        let RowGridLine::Row { label, cells, selected, bold } = row else {
            return Text::default();
        };
        let bar = Frame::new(Weight::Light).bar();
        let mut line = Text::plain(bar);
        line.append(&fit(label, LABEL_WIDTH), style_of(TextRole::Plain));
        line.append(bar, style_of(TextRole::Plain));
        let other_role = if *bold { TextRole::Heading } else { TextRole::Plain };
        for (place, text) in cells {
            let role = if Some(*place) == *selected { TextRole::Key } else { other_role };
            let cell = fit_aligned(text, self.cell_width, Align::Center);
            line.append(&cell, style_of(role));
            line.append(bar, style_of(TextRole::Plain));
        }
        line
    }

    fn cursor_cell(&self, line: &RowGridLine, top: usize) -> Option<WidgetArea> {
        let RowGridLine::Row { cells, selected, .. } = line else {
            return None;
        };
        let selected = (*selected)?;
        let place = cells.iter().position(|(step, _)| *step == selected)?;
        Some(WidgetArea {
            left: self.cell_left(place),
            top,
            size: Size { width: self.cell_width, height: 1 },
        })
    }

    /// The column a row's cell at a place along it starts at, from 0.
    fn cell_left(&self, place: usize) -> usize {
        FIRST_CELL_LEFT + place * (self.cell_width + BAR_WIDTH)
    }

    /// The place along a row of the cell drawn at a column, from 0; none left of the first cell.
    pub fn place_at(&self, column: usize) -> Option<usize> {
        let along = column.checked_sub(self.cell_left(0))?;
        Some(along / (self.cell_width + BAR_WIDTH))
    }

    /// How many cells of a width a row has room for at a width of its own, at least one.
    pub fn cells_room(cell_width: usize, width: usize) -> usize {
        (width.saturating_sub(FIRST_CELL_LEFT) / (cell_width + BAR_WIDTH)).max(1)
    }
}

fn heading_line(text: &str, style: HeadingStyle, steps_text: &str, width: usize) -> Text {
    let style = style_of(style.role());
    if steps_text.is_empty() {
        return Text::styled(text, style);
    }
    let text_width = width.saturating_sub(cell_width(steps_text) + HEADING_GAP.len());
    let mut line = Text::styled(&fit(text, text_width), style);
    line.append(HEADING_GAP, style);
    line.append(steps_text, style_of(TextRole::Remark));
    line
}

impl RowGrid {
    /// The grid's lines at a width, the cursor's cell marked on the map.
    pub fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        let mut drawn = Vec::new();
        for line in &self.lines {
            if let Some(area) = self.cursor_cell(line, drawn.len()) {
                map.mark_cursor(area);
            }
            drawn.push(self.line(line, width));
        }
        drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALUE: &str = "5";
    const STEPS_SHOWN: &str = "1-3 of 3";

    fn grid() -> RowGrid {
        let (heading, label) = ("Offsets", "Note");
        let (cursor_step, steps) = (1, 3);
        let shown = |step: usize| if step == cursor_step { VALUE } else { "" };
        let cells = (0..steps).map(|step| (step, shown(step).to_string())).collect();
        let cell_width = 4;
        RowGrid {
            lines: vec![
                RowGridLine::Heading {
                    text: heading.to_string(),
                    style: HeadingStyle::Dim,
                    steps_text: STEPS_SHOWN.to_string(),
                },
                RowGridLine::Row {
                    label: label.to_string(),
                    cells,
                    selected: Some(cursor_step),
                    bold: false,
                },
            ],
            cell_width,
        }
    }

    #[test]
    fn the_cursors_cell_and_the_steps_shown_are_where_they_belong() {
        let grid = grid();
        let width = 40;
        let mut map = Map::default();
        let lines = grid.draw(width, &mut map);
        let drawn = map.cursor_text(&lines);
        assert_eq!(drawn.trim(), VALUE, "{drawn}");
        let heading = lines[0].text();
        assert!(heading.ends_with(STEPS_SHOWN), "{heading}");
        assert_eq!(lines[0].cell_len(), width);
    }
}
