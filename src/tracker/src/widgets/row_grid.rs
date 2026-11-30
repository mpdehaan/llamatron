// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row grid widget: a one-row editor's grid, a heading with the steps on screen at its right, rules along and
//! across, and rows of a label and a cell per step, the cursor's cell reversed and reported in the map. The editor says
//! what each line holds, and the grid draws it.

use crate::drawing::{fit, fit_aligned, Align};
use crate::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::frame::{Edge, Frame};
use crate::widgets::geometry::{Area, Size};
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

/// How wide the grid's label column is.
pub const LABEL_WIDTH: usize = 8;
/// The id the cursor's cell is reported by in the map.
pub const CURSOR_CELL: usize = 0;
/// The columns of each bar, before the label and after each cell.
const BAR_WIDTH: usize = 1;
/// The gap between a heading and the steps on screen at its right.
const HEADING_GAP: &str = " ";

/// How a heading over the grid is drawn: dim, as a note about the row, bold, as a title, or plain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadingLook {
    Dim,
    Bold,
    Plain,
}

impl HeadingLook {
    fn role(self) -> Role {
        match self {
            HeadingLook::Dim => Role::Remark,
            HeadingLook::Bold => Role::Heading,
            HeadingLook::Plain => Role::Plain,
        }
    }
}

/// A line of the grid an editor draws.
pub enum GridLine {
    /// The line over the grid, with which steps are on screen at its right.
    Heading {
        text: String,
        look: HeadingLook,
        steps_shown: String,
    },
    /// A rule along or across the grid: top, across or bottom, crossing so many steps' cells.
    Rule { edge: Edge, count: usize },
    /// A row: its label, a cell per step on screen, the selected step's cell, and whether it is bold.
    Row {
        label: String,
        cells: Vec<(usize, String)>,
        selected: Option<usize>,
        bold: bool,
    },
    /// A line as it was drawn.
    Drawn(Text),
}

/// The row grid: its lines, top to bottom, and how wide each cell is.
pub struct RowGrid {
    pub lines: Vec<GridLine>,
    pub cell_width: usize,
}

impl RowGrid {
    /// One line drawn at a width.
    fn line(&self, line: &GridLine, width: usize) -> Text {
        match line {
            GridLine::Drawn(text) => text.clone(),
            GridLine::Rule { edge, count } => {
                let mut cells = vec![LABEL_WIDTH];
                cells.extend(vec![self.cell_width; *count]);
                let rule = Frame::of(Weight::Light).rule(*edge, &cells);
                Text::styled(&rule, style_of(Role::Remark))
            }
            GridLine::Row { .. } => self.row_line(line),
            GridLine::Heading {
                text,
                look,
                steps_shown,
            } => heading_line(text, *look, steps_shown, width),
        }
    }

    /// A row's line: its label, then each cell between bars, the selected one reversed and the rest bold where the row
    /// is.
    fn row_line(&self, row: &GridLine) -> Text {
        let GridLine::Row {
            label,
            cells,
            selected,
            bold,
        } = row
        else {
            return Text::default();
        };
        let bar = Frame::of(Weight::Light).bar();
        let mut line = Text::plain(bar);
        line.append(&fit(label, LABEL_WIDTH), style_of(Role::Plain));
        line.append(bar, style_of(Role::Plain));
        let others = if *bold { Role::Heading } else { Role::Plain };
        for (place, text) in cells {
            let role = if Some(*place) == *selected {
                Role::Key
            } else {
                others
            };
            let cell = fit_aligned(text, self.cell_width, Align::Center);
            line.append(&cell, style_of(role));
            line.append(bar, style_of(Role::Plain));
        }
        line
    }

    /// Where the cursor's cell stands in a row drawn on a line, where the row holds it.
    fn cursor_cell(&self, line: &GridLine, top: usize) -> Option<Area> {
        let GridLine::Row {
            cells, selected, ..
        } = line
        else {
            return None;
        };
        let selected = (*selected)?;
        let place = cells.iter().position(|(step, _)| *step == selected)?;
        Some(Area {
            left: BAR_WIDTH + LABEL_WIDTH + BAR_WIDTH + place * (self.cell_width + BAR_WIDTH),
            top,
            size: Size {
                width: self.cell_width,
                height: 1,
            },
        })
    }
}

/// A heading's line, cut to leave room for the steps on screen at its right, where there are some.
fn heading_line(text: &str, look: HeadingLook, steps_shown: &str, width: usize) -> Text {
    let style = style_of(look.role());
    if steps_shown.is_empty() {
        return Text::styled(text, style);
    }
    let room = width.saturating_sub(cell_width(steps_shown) + HEADING_GAP.len());
    let mut line = Text::styled(&fit(text, room), style);
    line.append(HEADING_GAP, style);
    line.append(steps_shown, style_of(Role::Remark));
    line
}

impl Widget for RowGrid {
    fn measure(&self, width: usize) -> Size {
        Size {
            width,
            height: self.lines.len(),
        }
    }

    fn draw(&self, width: usize, map: &mut Map) -> Vec<Text> {
        let mut drawn = Vec::new();
        for line in &self.lines {
            if let Some(area) = self.cursor_cell(line, drawn.len()) {
                map.add(CURSOR_CELL, area);
            }
            drawn.push(self.line(line, width));
        }
        drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The made-up value under the cursor, and the steps the heading says are on screen.
    const VALUE: &str = "5";
    const STEPS_SHOWN: &str = "1-3 of 3";

    /// A heading over a made-up row of three steps, the cursor on the second, which holds the value.
    fn grid() -> RowGrid {
        let (heading, label) = ("Offsets", "Note");
        let (cursor_step, steps) = (1, 3);
        let shown = |step: usize| if step == cursor_step { VALUE } else { "" };
        let cells = (0..steps)
            .map(|step| (step, shown(step).to_string()))
            .collect();
        let cell_width = 4;
        RowGrid {
            lines: vec![
                GridLine::Heading {
                    text: heading.to_string(),
                    look: HeadingLook::Dim,
                    steps_shown: STEPS_SHOWN.to_string(),
                },
                GridLine::Row {
                    label: label.to_string(),
                    cells,
                    selected: Some(cursor_step),
                    bold: false,
                },
            ],
            cell_width,
        }
    }

    /// The cursor's cell is reported where its value is drawn, and the heading ends with the steps on screen, the line
    /// as wide as the grid is drawn.
    #[test]
    fn the_cursors_cell_and_the_steps_shown_are_where_they_belong() {
        let grid = grid();
        let width = 40;
        let mut map = Map::default();
        let lines = grid.draw(width, &mut map);
        assert_eq!(grid.measure(width).height, lines.len());
        let cell = map
            .area_of(CURSOR_CELL)
            .expect("the cursor's cell is reported");
        let row = lines[cell.top].text();
        let drawn: String = row.chars().skip(cell.left).take(cell.size.width).collect();
        assert_eq!(drawn.trim(), VALUE, "{row}");
        let heading = lines[0].text();
        assert!(heading.ends_with(STEPS_SHOWN), "{heading}");
        assert_eq!(lines[0].cell_len(), width);
    }
}
