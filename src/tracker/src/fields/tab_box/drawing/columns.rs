// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the columns of a tab.

use llamatron_strings::marks;

use crate::fields::controls::{DrawOptions, TABLE_CELL_GAP};
use crate::fields::field::Field;
use crate::fields::field_column::FieldColumn;
use crate::fields::tab_box::{Tab, TabColumn};
use crate::screen::drawing::{cursor_mark, cursor_text, padded, wrapped, Style, INDENT, SPACE};
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::Weight;
use crate::widgets::panels::frame::{Edge, Frame, BOX_SIDES};
use crate::widgets::panels::tab_bar::INSET;
use crate::widgets::theme::{style_of, Role};

#[derive(Clone, Copy, Default)]
pub(super) struct HiddenColumns {
    pub(super) left: usize,
    pub(super) right: usize,
}

impl HiddenColumns {
    pub(super) fn is_any(self) -> bool {
        self.left > 0 || self.right > 0
    }
}

pub(super) fn bands(
    options: &DrawOptions<'_>,
    tab: &Tab,
    inner: usize,
    cursor: Option<usize>,
) -> (Vec<Text>, Option<usize>, HiddenColumns) {
    let drawn = draw_columns(options, tab, inner, cursor);
    let widths: Vec<usize> = drawn.iter().map(|(lines, _)| column_width(lines)).collect();
    let mut lines: Vec<Text> = Vec::new();
    let mut cursor_line = None;
    let mut hidden = HiddenColumns::default();
    for (band_index, band) in column_bands(&widths, &footer_columns(tab))
        .into_iter()
        .enumerate()
    {
        if !lines.is_empty() {
            lines.push(Text::default());
        }
        // A tree's panel always stands beside it, cut at the box's side where it is wider than its room, since
        // hiding it would hide what the tree's cursor chose.
        let band = if band_index == 0 && !tab.has_tree() {
            let cursor_index = band.iter().position(|index| drawn[*index].1.is_some());
            let (start, end) = visible_range(
                &band.iter().map(|index| widths[*index]).collect::<Vec<_>>(),
                inner,
                cursor_index,
            );
            let shown_alone = |places: &[usize]| {
                places
                    .iter()
                    .filter(|place| !tab.columns[**place].joined)
                    .count()
            };
            hidden = HiddenColumns {
                left: shown_alone(&band[..start]),
                right: shown_alone(&band[end + 1..]),
            };
            band[start..=end].to_vec()
        } else {
            band
        };
        let parts: Vec<&(Vec<Text>, Option<usize>)> =
            band.iter().map(|index| &drawn[*index]).collect();
        let gaps: Vec<Gap> = band
            .iter()
            .map(|index| Gap::after(&tab.columns[*index]))
            .collect();
        let start = lines.len();
        let mut drawn_band = band_lines(&parts, &gaps);
        if tab.has_tree() {
            for line in &mut drawn_band {
                fit_line(line, inner);
            }
        }
        lines.extend(drawn_band);
        for (_, column_cursor_line) in &parts {
            if let Some(line) = column_cursor_line {
                cursor_line = Some(start + line);
            }
        }
    }
    (lines, cursor_line, hidden)
}

/// A line cut to a width: only its padding where its text fits, else its text too, ending in an ellipsis.
fn fit_line(line: &mut Text, width: usize) {
    let text = line.text();
    if cell_width(text.trim_end()) <= width {
        *line = line.slice_cells(width);
    } else {
        line.truncate(width);
    }
}

/// What stands after a column, between it and the next: blank cells, or a rule, as after a tree of nodes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Gap {
    Blank,
    Ruled,
}

impl Gap {
    fn after(column: &TabColumn) -> Gap {
        if column.ruled {
            Gap::Ruled
        } else {
            Gap::Blank
        }
    }

    /// The gap drawn: a dim rule and a space after a ruled column, which take the room of the blank gap.
    fn text(self) -> Text {
        if self == Gap::Blank {
            return Text::plain(COLUMN_GAP);
        }
        let mut gap = Text::styled(Frame::new(Weight::Light).bar(), style_of(Role::DimEdge));
        gap.append(SPACE, Style::PLAIN);
        gap
    }
}

/// Columns side by side, a line each row, `gaps` saying what stands after each column.
fn band_lines(parts: &[&(Vec<Text>, Option<usize>)], gaps: &[Gap]) -> Vec<Text> {
    let widths: Vec<usize> = parts
        .iter()
        .map(|(column, _)| column_width(column))
        .collect();
    let height = parts
        .iter()
        .map(|(column, _)| column.len())
        .max()
        .unwrap_or(0);
    let mut lines = Vec::new();
    for row in 0..height {
        let mut line = Text::default();
        for (index, (column, _)) in parts.iter().enumerate() {
            // A column drawn inside the box before it takes no room of its own.
            if index > 0 && widths[index] > 0 {
                let gap = gaps.get(index - 1).copied().unwrap_or(Gap::Blank);
                line.append_text(&gap.text());
            }
            let part = column.get(row).cloned().unwrap_or_default();
            let used_width = part.cell_len();
            line.append_text(&part);
            line.append(&SPACE.repeat(widths[index] - used_width), Style::PLAIN);
        }
        lines.push(line);
    }
    lines
}

pub(super) fn draw_columns(
    options: &DrawOptions<'_>,
    tab: &Tab,
    inner: usize,
    cursor: Option<usize>,
) -> Vec<(Vec<Text>, Option<usize>)> {
    let mut drawn = Vec::new();
    let mut first = 0;
    let room = ColumnRoom {
        inner,
        least_label: tab.widest_label(),
    };
    // A column beside a ruled column has only the room the ruled one leaves, which its remarks wrap within.
    let mut beside_rule = 0;
    for column in &tab.columns {
        let count = column.field_count();
        let column_cursor = cursor
            .filter(|index| first <= *index && *index < first + count)
            .map(|index| index - first);
        let room = ColumnRoom {
            inner: room.inner - beside_rule.min(room.inner),
            ..room
        };
        let lines = column_lines(options, column, room, column_cursor);
        if column.ruled {
            beside_rule += column_width(&lines.0) + COLUMN_GAP.len();
        }
        drawn.push(lines);
        first += count;
    }
    let boxed: Vec<usize> = (0..tab.columns.len())
        .filter(|index| tab.columns[*index].boxed)
        .collect();
    if boxed.is_empty() {
        return drawn;
    }
    let width = boxed
        .iter()
        .map(|index| column_width(&drawn[*index].0))
        .max()
        .unwrap_or(0);
    let height = boxed
        .iter()
        .map(|index| drawn[*index].0.len())
        .max()
        .unwrap_or(0);
    for index in boxed {
        if tab.columns[index].joined {
            continue;
        }
        let members = joined_members(tab, index);
        drawn[index] = box_group(&drawn[index..index + members], width, height);
        for follower in index + 1..index + members {
            drawn[follower] = (Vec::new(), None);
        }
    }
    drawn
}

/// How many columns one box holds from a column on: the column and every joined column after it.
fn joined_members(tab: &Tab, first: usize) -> usize {
    1 + tab.columns[first + 1..]
        .iter()
        .take_while(|column| column.joined)
        .count()
}

/// Columns side by side in one box, each as wide as every boxed column.
fn box_group(
    members: &[(Vec<Text>, Option<usize>)],
    width: usize,
    height: usize,
) -> (Vec<Text>, Option<usize>) {
    let padded: Vec<(Vec<Text>, Option<usize>)> = members
        .iter()
        .map(|(lines, cursor_line)| (padded_lines(lines, width), *cursor_line))
        .collect();
    let parts: Vec<&(Vec<Text>, Option<usize>)> = padded.iter().collect();
    let lines = band_lines(&parts, &[]);
    let cursor_line = members.iter().find_map(|(_, cursor_line)| *cursor_line);
    box_column(&lines, cursor_line, column_width(&lines), height)
}

/// A column's lines, each filled out to a width.
fn padded_lines(lines: &[Text], width: usize) -> Vec<Text> {
    let mut filled: Vec<Text> = lines.to_vec();
    if let Some(first) = filled.first_mut() {
        let short = width.saturating_sub(first.cell_len());
        first.append(&SPACE.repeat(short), Style::PLAIN);
    }
    filled
}

pub(super) fn footer_columns(tab: &Tab) -> Vec<usize> {
    (0..tab.columns.len())
        .filter(|index| tab.columns[*index].footer)
        .collect()
}

fn visible_range(widths: &[usize], inner: usize, cursor: Option<usize>) -> (usize, usize) {
    if widths.is_empty() {
        return (0, 0);
    }
    let fits = |start: usize, end: usize| band_width(&widths[start..=end]) <= inner;
    let target = cursor.unwrap_or(0);
    let mut start = 0;
    if !fits(0, target) {
        start = target;
        while start > 0 && fits(start - 1, target) {
            start -= 1;
        }
    }
    let mut end = target.max(start);
    while end + 1 < widths.len() && fits(start, end + 1) {
        end += 1;
    }
    (start, end)
}

fn band_width(widths: &[usize]) -> usize {
    widths.iter().sum::<usize>() + COLUMN_GAP.len() * widths.len().saturating_sub(1)
}

pub(super) fn column_bands(widths: &[usize], footers: &[usize]) -> Vec<Vec<usize>> {
    let row: Vec<usize> = (0..widths.len())
        .filter(|index| !footers.contains(index))
        .collect();
    let mut bands = Vec::new();
    if !row.is_empty() {
        bands.push(row);
    }
    bands.extend(footers.iter().map(|footer| vec![*footer]));
    bands
}

/// The room a tab gives each of its columns: the box's inside width, and the fewest cells their labels take so that
/// their values start alike.
#[derive(Clone, Copy)]
struct ColumnRoom {
    inner: usize,
    least_label: usize,
}

fn column_lines(
    options: &DrawOptions<'_>,
    column: &TabColumn,
    room: ColumnRoom,
    cursor: Option<usize>,
) -> (Vec<Text>, Option<usize>) {
    // Cells in a table have no padding, so the gap after the labels is smaller too.
    let gap = if column.fields.iter().all(Field::is_table_row) {
        TABLE_CELL_GAP
    } else {
        COLUMN_GAP
    };
    let least_label = if column.shares_labels() {
        room.least_label
    } else {
        0
    };
    let fields = FieldColumn {
        fields: &column.fields,
        gap,
        cursor,
        width: room.inner,
        least_label,
    };
    let label_width = fields.label_width();
    let drawn = fields.drawn(options);
    let heading_before = drawn
        .starts
        .get(column.fields_above_heading)
        .copied()
        .unwrap_or(drawn.lines.len());
    let placed = |line: usize| column.line_of_field_line(line, heading_before);
    let mut cursor_line = drawn.cursor_line.map(placed);
    let starts: Vec<usize> = drawn.starts.iter().map(|start| placed(*start)).collect();
    let mut lines: Vec<Text> = (0..column.blank_lines_above)
        .map(|_| Text::default())
        .collect();
    let mut field_lines = drawn.lines;
    let below_heading = field_lines.split_off(heading_before.min(field_lines.len()));
    lines.extend(field_lines);
    if let Some(heading) = &column.heading {
        lines.push(Text::styled(&format!("{INDENT}{heading}"), Style::BOLD));
    }
    if column.heading.is_some() && column.gap_under_heading {
        lines.push(Text::default());
    }
    lines.extend(below_heading);
    if !column.beside.is_empty() {
        let beside_cursor = cursor.and_then(|index| index.checked_sub(column.fields.len()));
        let drawn = ColumnLines {
            lines: &mut lines,
            starts: &starts,
        };
        if let Some(line) = beside_lines(column, drawn, label_width, beside_cursor) {
            cursor_line = Some(line);
        }
    }
    if !column.fields.is_empty() && !column.remarks.is_empty() {
        lines.push(Text::default());
    }
    lines.extend(remark_lines(&column.remarks, room.inner));
    let short = column.reserved_lines.saturating_sub(lines.len());
    lines.extend((0..short).map(|_| Text::default()));
    (lines, cursor_line)
}

/// A column's remarks, each indented and wrapped to the column's room.
fn remark_lines(remarks: &[String], room: usize) -> Vec<Text> {
    let mut lines = Vec::new();
    let width = room.saturating_sub(INDENT.len()).max(1);
    for remark in remarks {
        for wrapped_line in wrapped(remark, width) {
            let mut line = Text::plain(INDENT);
            line.append(&wrapped_line.text(), style_of(Role::Remark));
            lines.push(line);
        }
    }
    lines
}

/// Considers every choice, so that nothing beside the field moves when its value changes.
fn widest_value(field: &Field) -> usize {
    let names = field.choice_labels();
    let shown = names.iter().map(|name| cell_width(name)).max();
    let mark = if field.opens_picker() {
        cell_width(marks::MSG_PICKER_MARK)
    } else {
        0
    };
    cell_width(&padded("")) + shown.unwrap_or(0).max(cell_width(field.value())) + mark
}

struct ColumnLines<'a> {
    lines: &'a mut [Text],
    starts: &'a [usize],
}

fn beside_lines(
    column: &TabColumn,
    drawn: ColumnLines<'_>,
    label_width: usize,
    cursor: Option<usize>,
) -> Option<usize> {
    let ColumnLines { lines, starts } = drawn;
    let no_cursor = false;
    // A field that has nothing beside it may extend further.
    let main_width = column
        .beside
        .iter()
        .filter_map(|beside| column.fields.get(beside.of).map(|field| (beside.of, field)))
        .map(|(of, field)| {
            let drawn = starts
                .get(of)
                .and_then(|start| lines.get(*start))
                .map_or(0, Text::cell_len);
            drawn.max(cell_width(cursor_mark(no_cursor)) + label_width + widest_value(field))
        })
        .max()
        .unwrap_or(0);
    let beside_label = column
        .beside
        .iter()
        .map(|beside| cell_width(&beside.label))
        .max()
        .unwrap_or(0)
        + COLUMN_GAP.len();
    let value_width = column
        .beside
        .iter()
        .filter_map(|beside| beside.field.as_ref())
        .map(widest_value)
        .max()
        .unwrap_or(0)
        .max(cell_width(&padded(marks::MSG_NOTHING_BESIDE)));
    let mut cursor_line = None;
    let mut field_index = 0;
    for beside in &column.beside {
        let Some(line) = starts
            .get(beside.of)
            .and_then(|start| lines.get_mut(*start))
        else {
            continue;
        };
        let has_cursor = beside.field.is_some() && cursor == Some(field_index);
        let used_width = line.cell_len();
        line.append(
            &SPACE.repeat(main_width.saturating_sub(used_width)),
            Style::PLAIN,
        );
        line.append_text(&cursor_text(has_cursor));
        let label_style = if has_cursor {
            Style::BOLD
        } else {
            Style::PLAIN
        };
        match &beside.field {
            Some(field) => {
                line.append(
                    &crate::screen::text::padded(&beside.label, beside_label),
                    label_style,
                );
                line.append(&padded(field.value()), Style::PLAIN);
                if has_cursor {
                    cursor_line = Some(starts[beside.of]);
                }
                field_index += 1;
            }
            None => {
                line.append(
                    &crate::screen::text::padded(&beside.label, beside_label),
                    Style::DIM,
                );
                line.append(
                    &format!("{:^value_width$}", marks::MSG_NOTHING_BESIDE),
                    Style::DIM,
                );
            }
        }
    }
    cursor_line
}

pub(super) fn column_width(lines: &[Text]) -> usize {
    lines.iter().map(Text::cell_len).max().unwrap_or(0)
}

pub(super) const COLUMN_GAP: &str = INDENT;

fn box_column(
    lines: &[Text],
    cursor_line: Option<usize>,
    width: usize,
    height: usize,
) -> (Vec<Text>, Option<usize>) {
    let frame = Frame::new(Weight::Light);
    let inner_width = width + INSET.len() * BOX_SIDES;
    let mut boxed = vec![Text::styled(
        &frame.edge(Edge::Top, inner_width),
        Style::DIM,
    )];
    for row in 0..height {
        // Only the bar is dim. A style on the whole line would also dim the fields inside.
        let mut line = Text::default();
        line.append(&format!("{}{INSET}", frame.bar()), Style::DIM);
        let part = lines.get(row).cloned().unwrap_or_default();
        let used_width = part.cell_len();
        line.append_text(&part);
        line.append(
            &format!("{}{INSET}", SPACE.repeat(width - used_width)),
            Style::PLAIN,
        );
        line.append(frame.bar(), Style::DIM);
        boxed.push(line);
    }
    boxed.push(Text::styled(
        &frame.edge(Edge::Bottom, inner_width),
        Style::DIM,
    ));
    (boxed, cursor_line.map(|line| line + 1))
}
