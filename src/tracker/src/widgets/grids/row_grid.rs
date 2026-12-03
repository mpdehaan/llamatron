// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the grid of a one-row editor.

use crate::screen::drawing::{fit, fit_aligned, Align};
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::geometry::{Area, Size};
use crate::widgets::map::Map;
use crate::widgets::panels::frame::{Edge, Frame};
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

pub const LABEL_WIDTH: usize = 8;
const BAR_WIDTH: usize = 1;
const HEADING_GAP: &str = " ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeadingStyle {
    Dim,
    Bold,
    Plain,
}

impl HeadingStyle {
    fn role(self) -> Role {
        match self {
            HeadingStyle::Dim => Role::Remark,
            HeadingStyle::Bold => Role::Heading,
            HeadingStyle::Plain => Role::Plain,
        }
    }
}

pub enum GridLine {
    Heading {
        text: String,
        style: HeadingStyle,
        steps_text: String,
    },
    Rule {
        edge: Edge,
        count: usize,
    },
    Row {
        label: String,
        cells: Vec<(usize, String)>,
        selected: Option<usize>,
        bold: bool,
    },
    Drawn(Text),
}

pub struct RowGrid {
    pub lines: Vec<GridLine>,
    pub cell_width: usize,
}

impl RowGrid {
    fn line(&self, line: &GridLine, width: usize) -> Text {
        match line {
            GridLine::Drawn(text) => text.clone(),
            GridLine::Rule { edge, count } => {
                let mut cells = vec![LABEL_WIDTH];
                cells.extend(vec![self.cell_width; *count]);
                let rule = Frame::new(Weight::Light).rule(*edge, &cells);
                Text::styled(&rule, style_of(Role::Remark))
            }
            GridLine::Row { .. } => self.row_line(line),
            GridLine::Heading {
                text,
                style,
                steps_text,
            } => heading_line(text, *style, steps_text, width),
        }
    }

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
        let bar = Frame::new(Weight::Light).bar();
        let mut line = Text::plain(bar);
        line.append(&fit(label, LABEL_WIDTH), style_of(Role::Plain));
        line.append(bar, style_of(Role::Plain));
        let other_role = if *bold { Role::Heading } else { Role::Plain };
        for (place, text) in cells {
            let role = if Some(*place) == *selected {
                Role::Key
            } else {
                other_role
            };
            let cell = fit_aligned(text, self.cell_width, Align::Center);
            line.append(&cell, style_of(role));
            line.append(bar, style_of(Role::Plain));
        }
        line
    }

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

fn heading_line(text: &str, style: HeadingStyle, steps_text: &str, width: usize) -> Text {
    let style = style_of(style.role());
    if steps_text.is_empty() {
        return Text::styled(text, style);
    }
    let text_width = width.saturating_sub(cell_width(steps_text) + HEADING_GAP.len());
    let mut line = Text::styled(&fit(text, text_width), style);
    line.append(HEADING_GAP, style);
    line.append(steps_text, style_of(Role::Remark));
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
        let cells = (0..steps)
            .map(|step| (step, shown(step).to_string()))
            .collect();
        let cell_width = 4;
        RowGrid {
            lines: vec![
                GridLine::Heading {
                    text: heading.to_string(),
                    style: HeadingStyle::Dim,
                    steps_text: STEPS_SHOWN.to_string(),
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

    #[test]
    fn the_cursors_cell_and_the_steps_shown_are_where_they_belong() {
        let grid = grid();
        let width = 40;
        let mut map = Map::default();
        let lines = grid.draw(width, &mut map);
        assert_eq!(grid.measure(width).height, lines.len());
        let cell = map.cursor().expect("the cursor's cell is reported");
        let row = lines[cell.top].text();
        let drawn: String = row.chars().skip(cell.left).take(cell.size.width).collect();
        assert_eq!(drawn.trim(), VALUE, "{row}");
        let heading = lines[0].text();
        assert!(heading.ends_with(STEPS_SHOWN), "{heading}");
        assert_eq!(lines[0].cell_len(), width);
    }
}
