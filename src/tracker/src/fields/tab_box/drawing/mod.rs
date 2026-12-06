// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a tab box, including what is hidden when it does not fit.

mod columns;

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use self::columns::{
    bands, column_bands, column_width, draw_columns, footer_columns, HiddenColumns, COLUMN_GAP,
};
use super::layout::{TabPosition, TOP_BAND};
use super::{BoxCursor, Tab, TabBox, TabColumn};
use crate::fields::controls::{field_lines, DrawOptions, RowDrawing};
use crate::fields::field_column::FieldColumn;
use crate::screen::drawing::{Style, SPACE};
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::{arms_of, junction, Arms, Weight};
use crate::widgets::panels::frame::{Edge, Frame};
use crate::widgets::panels::legend::Legend;
use crate::widgets::panels::tab_bar::{boxed_tabs, inner_width, TabBar, TabName, NAME_LINE};
use crate::widgets::theme::{style_of, Role};
use crate::widgets::viewport::ScrollingList;

const MAX_REMARKS: usize = 3;
pub(crate) const TAB_ROW_LINES: usize = 3;
const BLANK_LINES_UNDER: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoxWindow {
    pub max_rows: usize,
    pub first_row: usize,
}

/// The height of the tallest tab, so that nothing under the box moves when the tab changes.
pub fn box_rows(options: &DrawOptions<'_>, tab_box: &TabBox, width: usize) -> usize {
    let inner = inner_width(width);
    tab_box
        .tabs
        .iter()
        .map(|tab| tab_contents(options, tab, inner, None).lines.len())
        .max()
        .unwrap_or(0)
        + BLANK_LINES_UNDER
        + foot_lines(tab_box)
}

/// The lines a box's foot takes: one in every tab when any tab says keys there, so that no tab's foot moves.
fn foot_lines(tab_box: &TabBox) -> usize {
    usize::from(tab_box.tabs.iter().any(|tab| !tab.foot.is_empty()))
}

/// The keys a tab says on the box's last line, after its tree's rule where it has one.
fn foot_line(tab: &Tab, inner: usize, rule: Option<usize>) -> Text {
    let mut line = rule_line(rule);
    let room = inner.saturating_sub(line.cell_len());
    let legend = Legend { keys: &tab.foot };
    let keys = legend.lines(room).into_iter().next().unwrap_or_default();
    line.append_text(&keys);
    line
}

#[cfg(test)]
const BOX_FRAME_LINES: usize = TAB_ROW_LINES + 1;

pub struct BoxView {
    pub chosen: usize,
    pub cursor: Option<BoxCursor>,
    pub width: usize,
    pub window: Option<BoxWindow>,
}

pub struct DrawnBox {
    pub lines: Vec<Text>,
    pub cursor_line: Option<usize>,
    pub first_row: usize,
}

pub fn draw_tab_box(options: &DrawOptions<'_>, tab_box: &TabBox, view: &BoxView) -> DrawnBox {
    let BoxView {
        chosen,
        cursor,
        width,
        window,
    } = *view;
    let inner = inner_width(width);
    let height = box_rows(options, tab_box, width);
    let on_tabs = cursor == Some(BoxCursor::Tabs);
    let field = cursor.and_then(BoxCursor::field);
    let TabContents {
        mut lines,
        cursor_line,
        hidden,
        remark,
        boxes,
        rule,
    } = tab_contents(options, &tab_box.tabs[chosen], inner, field);
    if tab_box.tabs[chosen].not_ready {
        dim_lines(&mut lines);
    }
    let row_count = lines.len();
    let foot = foot_lines(tab_box);
    lines.resize_with(height.max(row_count + foot) - foot, || rule_line(rule));
    let rows = Rows {
        lines,
        cursor: cursor_line,
        boxes,
    };
    // The foot stands under the rows that scroll, so that a box cut to fit still says it.
    let window = window.map(|window| BoxWindow {
        max_rows: window.max_rows.saturating_sub(foot).max(1),
        ..window
    });
    let (mut shown, first_row) = rows.visible(window);
    let hidden_rows = HiddenRows {
        above: first_row,
        below: row_count.saturating_sub(first_row + shown.len()),
    };
    if foot > 0 {
        shown.push(foot_line(&tab_box.tabs[chosen], inner, rule));
    }
    let names: Vec<TabName> = tab_box.tabs.iter().map(Tab::tab_name).collect();
    let bar = TabBar {
        tabs: &names,
        chosen,
        has_cursor: on_tabs,
    };
    let mut result = boxed_tabs(bar, width, &shown);
    // The bottom edge shows what is hidden, and what the cursor's row does, so that neither takes a
    // line.
    if hidden.is_any() || hidden_rows.is_any() || remark.is_some() {
        let text = BottomEdge {
            remark: remark.as_deref(),
            columns: hidden,
            rows: hidden_rows,
        };
        result.pop();
        result.push(draw_bottom_edge(&text, width));
    }
    join_rules_to_edges(&mut result);
    let cursor_line = if on_tabs {
        Some(NAME_LINE)
    } else {
        cursor_line.map(|line| TAB_ROW_LINES + line - first_row)
    };
    DrawnBox {
        lines: result,
        cursor_line,
        first_row,
    }
}

/// Where a rule between columns reaches the box's top or bottom edge, as a tree's rule does, the edge takes the
/// joint the rule makes with it.
fn join_rules_to_edges(lines: &mut [Text]) {
    let top = TAB_ROW_LINES - 1;
    let below_top = Arms {
        down: Weight::Light,
        ..Arms::default()
    };
    join_edge(lines, top, TAB_ROW_LINES, below_top);
    let Some(bottom) = lines.len().checked_sub(1) else {
        return;
    };
    let above_bottom = Arms {
        up: Weight::Light,
        ..Arms::default()
    };
    join_edge(lines, bottom, bottom.saturating_sub(1), above_bottom);
}

/// Joins an edge's line to each rule standing in the line beside it, the box's own sides left alone: the edge takes
/// the joint, or, where the edge is open there (under an open tab), the rule ends short of it.
fn join_edge(lines: &mut [Text], edge_line: usize, beside_line: usize, toward: Arms) {
    let (Some(edge), Some(beside)) = (lines.get(edge_line), lines.get(beside_line)) else {
        return;
    };
    let rule = Frame::new(Weight::Light).bar();
    let cells: Vec<String> = beside.text().chars().map(String::from).collect();
    let last = cells.len().saturating_sub(1);
    let mut joined = edge.clone();
    let mut ended = beside.clone();
    for (column, character) in edge.text().chars().enumerate() {
        if column == 0 || column >= last || cells[column] != rule {
            continue;
        }
        match arms_of(&character.to_string()) {
            Some(arms) => joined = replaced_at(&joined, column, junction(arms.with(toward))),
            None => ended = replaced_at(&ended, column, junction(toward)),
        }
    }
    lines[edge_line] = joined;
    lines[beside_line] = ended;
}

/// A line with the character at a column put in place of another, in the line's style there.
fn replaced_at(line: &Text, column: usize, character: &str) -> Text {
    let mut replaced = line.slice(0, column);
    replaced.append(character, style_of(Role::Edge));
    replaced.append_text(&line.slice(column + 1, line.len()));
    replaced
}

fn dim_lines(lines: &mut [Text]) {
    for line in lines {
        let end = line.len();
        line.stylize(Style::DIM, 0, end);
    }
}

/// The rows of a tab, the one with the cursor, and the rows of the top and the bottom edges of its boxed columns.
struct Rows {
    lines: Vec<Text>,
    cursor: Option<usize>,
    boxes: Option<BoxEdges>,
}

#[derive(Clone, Copy)]
struct BoxEdges {
    top: usize,
    bottom: usize,
}

impl BoxEdges {
    /// The row that a boxed column's edge takes at the top of rows that start inside it, if they do.
    fn top_for(self, first: usize) -> Option<usize> {
        (self.top < first && first < self.bottom).then_some(self.top)
    }

    /// The row that a boxed column's edge takes at the bottom of rows that end inside it, if they do.
    fn bottom_for(self, last: usize) -> Option<usize> {
        (self.top < last && last < self.bottom).then_some(self.bottom)
    }

    /// Whether the only row of a boxed column that shows is an edge.
    fn is_edge_alone(self, first: usize, last: usize) -> bool {
        first == self.bottom || last == self.top
    }
}

impl Rows {
    /// The rows a window shows and the first of them. A boxed column that runs on past the window has its edges drawn at
    /// the window's, so that its box is whole.
    fn visible(self, window: Option<BoxWindow>) -> (Vec<Text>, usize) {
        let Some(window) = window.filter(|window| window.max_rows < self.lines.len()) else {
            return (self.lines, 0);
        };
        let first = self.first_visible(window);
        let last = first + window.max_rows - 1;
        let mut shown = self.lines[first..=last].to_vec();
        let Some(boxes) = self.boxes else {
            return (shown, first);
        };
        if let Some(top) = boxes.top_for(first) {
            shown[0] = self.lines[top].clone();
        }
        if let Some(bottom) = boxes.bottom_for(last) {
            shown[last - first] = self.lines[bottom].clone();
        }
        if boxes.is_edge_alone(first, last) {
            let edge = if first == boxes.bottom {
                0
            } else {
                last - first
            };
            shown[edge] = Text::default();
        }
        (shown, first)
    }

    fn first_visible(&self, window: BoxWindow) -> usize {
        let last_first = self.lines.len() - window.max_rows;
        let start = window.first_row.min(last_first);
        let Some(cursor) = self.cursor else {
            return start;
        };
        let list = ScrollingList {
            item_count: self.lines.len(),
            visible_count: window.max_rows,
            previous_first: start,
            cursor,
        };
        let first = list.visible_items().start;
        let Some(boxes) = self.boxes else {
            return first;
        };
        // An edge drawn over a row never takes the cursor's.
        let last = first + window.max_rows - 1;
        if cursor == first && boxes.top_for(first).is_some() {
            first - 1
        } else if cursor == last && boxes.bottom_for(last).is_some() {
            first + 1
        } else {
            first
        }
    }
}

#[derive(Clone, Copy)]
struct ColumnPosition {
    band: i64,
    column: i64,
}

fn column_positions(
    column: &TabColumn,
    options: &DrawOptions<'_>,
    inner: usize,
    position: ColumnPosition,
) -> Vec<TabPosition> {
    let mut positions = Vec::new();
    let mut line = usize::from(column.boxed) + column.blank_lines_above;
    let mut lines = Vec::new();
    let place = RowDrawing {
        is_selected: false,
        label_width: 0,
        width: inner,
    };
    for (index, field) in column.fields.iter().enumerate() {
        if index == column.fields_above_heading {
            line += column.heading_lines();
        }
        lines.push(line);
        positions.push(TabPosition {
            band: position.band,
            column: position.column,
            line: (line + field.cursor_line()) as i64,
        });
        line += field_lines(field, options, place).len();
    }
    if column.fields_beside().next().is_none() {
        return positions;
    }
    for beside in column.beside.iter().filter(|beside| beside.field.is_some()) {
        positions.push(TabPosition {
            band: position.band,
            column: position.column + 1,
            line: lines.get(beside.of).copied().unwrap_or(line) as i64,
        });
    }
    positions
}

pub fn field_positions(options: &DrawOptions<'_>, tab: &Tab, width: usize) -> Vec<TabPosition> {
    let inner = inner_width(width);
    let mut positions: Vec<TabPosition> = (0..tab.top.len())
        .map(|place| TabPosition {
            band: TOP_BAND,
            column: 0,
            line: place as i64,
        })
        .collect();
    let drawn = draw_columns(options, tab, inner, None);
    let widths: Vec<usize> = drawn.iter().map(|(lines, _)| column_width(lines)).collect();
    for (band_index, band) in column_bands(&widths, &footer_columns(tab))
        .into_iter()
        .enumerate()
    {
        // A column with fields beside it counts as two, so that Left and Right can reach them.
        let mut column_index = 0i64;
        for place in band {
            let column = &tab.columns[place];
            let position = ColumnPosition {
                band: band_index as i64,
                column: column_index,
            };
            positions.extend(column_positions(column, options, inner, position));
            column_index += 1 + i64::from(column.fields_beside().next().is_some());
        }
    }
    positions
}

struct TabContents {
    lines: Vec<Text>,
    cursor_line: Option<usize>,
    hidden: HiddenColumns,
    remark: Option<String>,
    boxes: Option<BoxEdges>,
    /// The cell of the rule between a tree and its panel, where the tab has a tree.
    rule: Option<usize>,
}

fn tab_contents(
    options: &DrawOptions<'_>,
    tab: &Tab,
    inner: usize,
    cursor: Option<usize>,
) -> TabContents {
    // A tree's rule runs from the box's top edge to its bottom edge, so the tree starts on the box's first line.
    let mut lines = Vec::new();
    if !tab.has_tree() {
        lines.push(Text::default());
    }
    let top = FieldColumn {
        fields: &tab.top,
        gap: COLUMN_GAP,
        cursor,
        width: inner,
        least_label: tab.widest_label(),
    }
    .drawn(options);
    let mut cursor_line = top.cursor_line.map(|line| lines.len() + line);
    lines.extend(top.lines);
    if !tab.top.is_empty() && !tab.columns.is_empty() {
        lines.push(Text::default());
    }
    let after_top = cursor.and_then(|place| place.checked_sub(tab.top.len()));
    let (bands, band_cursor_line, hidden) = bands(options, tab, inner, after_top);
    if let Some(line) = band_cursor_line {
        cursor_line = Some(lines.len() + line);
    }
    let rule = bands
        .first()
        .filter(|_| tab.has_tree())
        .and_then(rule_column);
    let has_boxes = tab.columns.iter().any(|column| column.boxed);
    let boxes = has_boxes.then_some(BoxEdges {
        top: lines.len(),
        bottom: lines.len() + bands.len().saturating_sub(1),
    });
    lines.extend(bands);
    let remark = cursor
        .and_then(|place| tab.every_field().get(place).copied())
        .and_then(|field| field.remark().map(str::to_string));
    if !tab.remarks.is_empty() {
        lines.push(Text::default());
        for remark in tab.remarks.iter().take(MAX_REMARKS) {
            lines.push(Text::styled(remark, Style::DIM));
        }
    }
    TabContents {
        lines,
        cursor_line,
        hidden,
        remark,
        boxes,
        rule,
    }
}

/// The cell a line's first rule stands at, as between a tree and its panel.
fn rule_column(line: &Text) -> Option<usize> {
    let bar = Frame::new(Weight::Light).bar();
    let text = line.text();
    let at = text.find(bar)?;
    Some(cell_width(&text[..at]))
}

/// A line that holds only a tree's rule, at its cell, so that the rule runs on under the tree to the bottom edge.
fn rule_line(rule: Option<usize>) -> Text {
    let Some(rule) = rule else {
        return Text::default();
    };
    let mut line = Text::plain(&SPACE.repeat(rule));
    line.append(Frame::new(Weight::Light).bar(), style_of(Role::DimEdge));
    line
}

#[derive(Clone, Copy, Default)]
struct HiddenRows {
    above: usize,
    below: usize,
}

impl HiddenRows {
    fn is_any(self) -> bool {
        self.above > 0 || self.below > 0
    }
}

struct BottomEdge<'a> {
    remark: Option<&'a str>,
    columns: HiddenColumns,
    rows: HiddenRows,
}

fn hidden_count_text(count: usize, template: &str) -> String {
    if count == 0 {
        return String::new();
    }
    let text = named(template, &[(fill::COUNT, count.into())]);
    format!("{SPACE}{text}{SPACE}")
}

fn draw_bottom_edge(text: &BottomEdge<'_>, width: usize) -> Text {
    let mut left = match text.remark {
        Some(remark) => format!("{SPACE}{remark}{SPACE}"),
        None => hidden_count_text(text.columns.left, marks::MSG_HIDDEN_LEFT),
    };
    left.push_str(&hidden_count_text(text.rows.above, marks::MSG_HIDDEN_ABOVE));
    left.push_str(&hidden_count_text(text.rows.below, marks::MSG_HIDDEN_BELOW));
    let right = hidden_count_text(text.columns.right, marks::MSG_HIDDEN_RIGHT);
    let frame = Frame::new(Weight::Light);
    let (lead, tail) = frame.corners_and_runs(Edge::Bottom);
    let used_width = cell_width(&lead) + cell_width(&left) + cell_width(&right) + cell_width(&tail);
    let middle = frame.run(width.saturating_sub(used_width));
    let mut edge = Text::plain(&lead);
    edge.append(&left, Style::DIM);
    edge.append(&middle, Style::PLAIN);
    edge.append(&right, Style::DIM);
    edge.append(&tail, Style::PLAIN);
    edge
}

#[cfg(test)]
mod tests;
