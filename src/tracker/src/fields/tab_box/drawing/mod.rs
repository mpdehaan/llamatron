// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tab box: a row of tabs over a box holding the chosen tab's settings in columns, as tall as its tallest tab so that
//! changing tab never moves what is under it, its columns in one row scrolling sideways where they do not fit and its
//! rows scrolling inside where it is taller than its room, its bottom edge always drawn and counting what is hidden.

mod columns;

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use self::columns::{
    bands, bands_of, column_width, drawn_columns, footer_columns, Hidden, COLUMN_GAP,
};
use super::layout::{TabPosition, TOP_BAND};
use super::{BoxCursor, Tab, TabBox, TabColumn};
use crate::fields::controls::{field_lines, FieldPlace, Looks};
use crate::fields::field_column::FieldColumn;
use crate::screen::drawing::{Style, SPACE};
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::panels::frame::{Edge, Frame, BOX_SIDES};
use crate::widgets::panels::tab_bar::{boxed_tabs, TabBar, NAME_LINE};
use crate::widgets::viewport::{Follow, Window};

const MOST_REMARKS: usize = 3;
/// The space inside each side of the box.
pub(crate) const INSET: &str = SPACE;
/// The tab row's lines over the box, the line of the tabs' names among them, and the blank line under the box.
pub(crate) const TAB_ROW_LINES: usize = 3;
const SPACE_UNDER: usize = 1;

pub fn inner_width(width: usize) -> usize {
    width.saturating_sub(BOX_SIDES + INSET.len() * BOX_SIDES)
}

/// How many of a tab box's rows are shown, where the box is taller than the space it is drawn in, and which comes first:
/// the box shows that many rows of its tab, scrolled so that the cursor's row is among them, its bottom edge always
/// drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxWindow {
    pub most_rows: usize,
    pub first_row: usize,
}

/// The rows inside a tab box, the tallest tab's, so that changing tab never moves what is under the box.
pub fn box_rows(looks: &Looks<'_>, tab_box: &TabBox, width: usize) -> usize {
    let inner = inner_width(width);
    tab_box
        .tabs
        .iter()
        .map(|tab| tab_contents(looks, tab, inner, None).lines.len())
        .max()
        .unwrap_or(0)
        + SPACE_UNDER
}

/// The lines a tab box draws over and under its rows: the row of tabs and the bottom edge.
#[cfg(test)]
const BOX_FRAME_LINES: usize = TAB_ROW_LINES + 1;

/// How a tab box is drawn: the tab chosen; where the cursor is in it, or None outside the box; the box's width; and a
/// window, where given, showing only its most rows, scrolled to keep the cursor's row in sight.
pub struct BoxView {
    pub chosen: usize,
    pub cursor: Option<BoxCursor>,
    pub width: usize,
    pub window: Option<BoxWindow>,
}

/// A tab box drawn: its lines, the place among them of the line the cursor is on, and the first of its rows shown.
pub struct DrawnBox {
    pub lines: Vec<Text>,
    pub cursor_line: Option<usize>,
    pub first_row: usize,
}

/// A tab box drawn as a view of it says.
pub fn drawn_tab_box(looks: &Looks<'_>, tab_box: &TabBox, view: &BoxView) -> DrawnBox {
    let BoxView {
        chosen,
        cursor,
        width,
        window,
    } = *view;
    let inner = inner_width(width);
    let height = box_rows(looks, tab_box, width);
    let on_tabs = cursor == Some(BoxCursor::Tabs);
    let field = cursor.and_then(BoxCursor::field);
    let Contents {
        mut lines,
        selected,
        hidden,
        said,
    } = tab_contents(looks, &tab_box.tabs[chosen], inner, field);
    if tab_box.tabs[chosen].not_ready {
        // A tab that does nothing now, such as the MIDI tab of a built-in instrument, is dim inside as well as by its name.
        dimmed(&mut lines);
    }
    let held_rows = lines.len();
    while lines.len() < height {
        lines.push(Text::default());
    }
    let (shown, first_row) = windowed_rows(lines, selected, window);
    let hidden_rows = HiddenRows {
        above: first_row,
        below: held_rows.saturating_sub(first_row + shown.len()),
    };
    let bar = TabBar {
        tabs: &tab_box.tabs,
        chosen,
        here: on_tabs,
    };
    let mut result = boxed_tabs(bar, width, &shown);
    // The columns hidden at either side and the rows hidden above and below are counted in the bottom edge, and what
    // the cursor's row does is said there, so that none takes a row of its own.
    if hidden.any() || hidden_rows.any() || said.is_some() {
        let says = EdgeSays {
            said: said.as_deref(),
            columns: hidden,
            rows: hidden_rows,
        };
        result.pop();
        result.push(bottom_edge_saying(&says, width));
    }
    let cursor_line = if on_tabs {
        Some(NAME_LINE)
    } else {
        selected.map(|line| TAB_ROW_LINES + line - first_row)
    };
    DrawnBox {
        lines: result,
        cursor_line,
        first_row,
    }
}

/// Lines drawn dim from end to end.
fn dimmed(lines: &mut [Text]) {
    for line in lines {
        let end = line.len();
        line.stylize(Style::DIM, 0, end);
    }
}

/// A box's rows cut to a window, where given and smaller than they are: from the window's first row, moved on as little
/// as keeps the selected row in sight; and the first row shown.
fn windowed_rows(
    lines: Vec<Text>,
    selected: Option<usize>,
    window: Option<BoxWindow>,
) -> (Vec<Text>, usize) {
    let Some(window) = window.filter(|window| window.most_rows < lines.len()) else {
        return (lines, 0);
    };
    let start = window.first_row.min(lines.len() - window.most_rows);
    let followed = Window {
        count: lines.len(),
        room: window.most_rows,
        start,
        important: selected.unwrap_or(start),
    };
    let shown = followed.shown(Follow::LeastScroll);
    let first = shown.start;
    let rows = lines.into_iter().skip(first).take(shown.len()).collect();
    (rows, first)
}

/// Which band of a tab a column stands in, and its place in the band.
#[derive(Clone, Copy)]
struct SpotPlace {
    band: i64,
    column: i64,
}

/// Where each of a column's fields is drawn, in a box with so much room inside, and the fields beside them in the
/// place after the column's own.
fn column_spots(
    column: &TabColumn,
    looks: &Looks<'_>,
    inner: usize,
    at: SpotPlace,
) -> Vec<TabPosition> {
    let mut spots = Vec::new();
    let mut line = usize::from(column.boxed) + usize::from(column.heading.is_some());
    let mut lines = Vec::new();
    let place = FieldPlace {
        here: false,
        label_width: 0,
        width: inner,
    };
    for field in &column.fields {
        lines.push(line);
        spots.push(TabPosition {
            band: at.band,
            column: at.column,
            line: (line + field.selected_line()) as i64,
        });
        line += field_lines(field, looks, place).len();
    }
    if column.fields_beside().next().is_none() {
        return spots;
    }
    for beside in column.beside.iter().filter(|beside| beside.field.is_some()) {
        spots.push(TabPosition {
            band: at.band,
            column: at.column + 1,
            line: lines.get(beside.of).copied().unwrap_or(line) as i64,
        });
    }
    spots
}

/// Where each of a tab's fields is drawn in a box of a width.
pub fn spots_of(looks: &Looks<'_>, tab: &Tab, width: usize) -> Vec<TabPosition> {
    let inner = inner_width(width);
    let mut spots: Vec<TabPosition> = (0..tab.top.len())
        .map(|place| TabPosition {
            band: TOP_BAND,
            column: 0,
            line: place as i64,
        })
        .collect();
    let drawn = drawn_columns(looks, tab, inner, None);
    let widths: Vec<usize> = drawn.iter().map(|(lines, _)| column_width(lines)).collect();
    for (band_place, band) in bands_of(&widths, &footer_columns(tab))
        .into_iter()
        .enumerate()
    {
        // A column with fields beside its own takes two places in its band, so that Left and Right reach them.
        let mut column_place = 0i64;
        for place in band {
            let column = &tab.columns[place];
            let at = SpotPlace {
                band: band_place as i64,
                column: column_place,
            };
            spots.extend(column_spots(column, looks, inner, at));
            column_place += 1 + i64::from(column.fields_beside().next().is_some());
        }
    }
    spots
}

/// A tab's lines inside its box, the line the cursor is on among them, how many columns are hidden at either side, and
/// what the row under the cursor says it does, where it says.
struct Contents {
    lines: Vec<Text>,
    selected: Option<usize>,
    hidden: Hidden,
    said: Option<String>,
}

fn tab_contents(looks: &Looks<'_>, tab: &Tab, inner: usize, cursor: Option<usize>) -> Contents {
    let mut lines = vec![Text::default()];
    let top = FieldColumn {
        fields: &tab.top,
        gap: COLUMN_GAP,
        cursor,
        width: inner,
    }
    .drawn(looks);
    let mut selected = top.selected.map(|line| lines.len() + line);
    lines.extend(top.lines);
    if !tab.top.is_empty() && !tab.columns.is_empty() {
        lines.push(Text::default());
    }
    let after_top = cursor.and_then(|place| place.checked_sub(tab.top.len()));
    let (bands, band_selected, hidden) = bands(looks, tab, inner, after_top);
    if let Some(line) = band_selected {
        selected = Some(lines.len() + line);
    }
    lines.extend(bands);
    // A row that says what it does says it in the box's bottom edge while the cursor is on it, taking no row.
    let said = cursor
        .and_then(|place| tab.every_field().get(place).copied())
        .and_then(|field| field.remark().map(str::to_string));
    if !tab.remarks.is_empty() {
        lines.push(Text::default());
        for remark in tab.remarks.iter().take(MOST_REMARKS) {
            lines.push(Text::styled(remark, Style::DIM));
        }
    }
    Contents {
        lines,
        selected,
        hidden,
        said,
    }
}

/// How many of a tab's rows a box cut to fit its page hides above the rows it shows, and below them.
#[derive(Clone, Copy, Default)]
struct HiddenRows {
    above: usize,
    below: usize,
}

impl HiddenRows {
    /// Whether any row is hidden.
    fn any(self) -> bool {
        self.above > 0 || self.below > 0
    }
}

/// What a tab box's bottom edge says: what the cursor's row does, where it says, and how many columns and rows are
/// hidden.
struct EdgeSays<'a> {
    said: Option<&'a str>,
    columns: Hidden,
    rows: HiddenRows,
}

/// A count of hidden things as the edge says it, a space either side, or nothing where none is hidden.
fn counted(count: usize, template: &str) -> String {
    if count == 0 {
        return String::new();
    }
    let said = named(template, &[(fill::COUNT, count.into())]);
    format!("{SPACE}{said}{SPACE}")
}

/// A tab box's bottom edge of a width, saying in dim text along the rule what the cursor's row does, or else how many
/// columns are hidden at the left; then how many rows are hidden above and below; and, at its end, how many columns
/// are hidden at the right: `└─ ◀ 1 more  ▲ 2 more  1 more ▼ ───── 3 more ▶ ─┘`.
fn bottom_edge_saying(says: &EdgeSays<'_>, width: usize) -> Text {
    let mut left = match says.said {
        Some(said) => format!("{SPACE}{said}{SPACE}"),
        None => counted(says.columns.left, marks::MSG_HIDDEN_LEFT),
    };
    left.push_str(&counted(says.rows.above, marks::MSG_HIDDEN_ABOVE));
    left.push_str(&counted(says.rows.below, marks::MSG_HIDDEN_BELOW));
    let right = counted(says.columns.right, marks::MSG_HIDDEN_RIGHT);
    // The edge's corners and the run of rule a cell long at either end, which the counts stand between.
    let frame = Frame::of(Weight::Light);
    let (lead, tail) = frame.corners_and_runs(Edge::Bottom);
    let used = cell_width(&lead) + cell_width(&left) + cell_width(&right) + cell_width(&tail);
    let middle = frame.run(width.saturating_sub(used));
    let mut edge = Text::plain(&lead);
    edge.append(&left, Style::DIM);
    edge.append(&middle, Style::PLAIN);
    edge.append(&right, Style::DIM);
    edge.append(&tail, Style::PLAIN);
    edge
}

#[cfg(test)]
mod tests;
