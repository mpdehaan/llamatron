// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab box's lines read as the details look's column groups: groups parted by blank lines, columns starting where
//! every line of the group has a column's gap before, each column a heading over rows of a label, its value's gap and
//! the value as the tracker draws it. A box that is no plain columns of fields (a box drawn inside it, a row with no
//! value) is not read.

use llamatron_ux::description::details::{
    ColumnDescription, ColumnGroupDescription, ColumnMeasure, FieldControl, FieldDescription,
};
use llamatron_ux::window::targets::TargetId;

use crate::constants::{
    BLANK, BLANK_TEXT, BOXES, COLUMN_GAP, CURSOR, FROM_ABOVE, GAP, GAUGE, GAUGE_CENTER, GAUGE_END,
    GAUGE_FULL, GAUGE_GRAIN, GAUGE_START, HALF, JOINING_BLANK, MARK_CELLS, OWN_EDITOR, PICKER,
    TOGGLES_ON, TOGGLE_OFF,
};
use crate::targets::Targets;

/// A row of a column: its text past the cursor's mark, and whether the mark is on it.
struct ColumnLine {
    text: String,
    is_cursor: bool,
}

/// The column groups of a tab box's lines, and the target of the field the cursor is on; none where the box is not
/// plain columns of fields.
pub fn column_groups(
    lines: &[String],
    targets: &mut Targets,
) -> Option<(Vec<ColumnGroupDescription>, Option<TargetId>)> {
    let mut blocks: Vec<Vec<Vec<char>>> = Vec::new();
    let mut block = Vec::new();
    for line in lines.iter().map(|line| gauges_joined(line)).chain([Vec::new()]) {
        if line.iter().all(|cell| cell.is_whitespace()) {
            if !block.is_empty() {
                blocks.push(std::mem::take(&mut block));
            }
        } else {
            block.push(line);
        }
    }
    // A last line alone that names no field is a remark under the fields, which the info bar will carry.
    if blocks.len() > 1
        && blocks.last().is_some_and(|last| last.len() == 1 && gap(&text_of(&last[0])).is_none())
    {
        blocks.pop();
    }
    let mut cursor = None;
    let mut groups = Vec::new();
    for block in blocks {
        if block.iter().flatten().any(|cell| BOXES.contains(*cell)) {
            return None;
        }
        let mut columns = Vec::new();
        for span in column_starts(&block).into_iter().zip(column_ends(&block)) {
            columns.push(column(&block, span, targets, &mut cursor)?);
        }
        columns.retain(|column| !column.fields.is_empty());
        groups.push(ColumnGroupDescription { columns });
    }
    Some((groups, cursor))
}

/// A line as cells, a gauge and its reading joined into one value: the spaces between them never start a column.
fn gauges_joined(line: &str) -> Vec<char> {
    let mut cells: Vec<char> = line.chars().collect();
    let mut is_after_gauge = false;
    for cell in &mut cells {
        if *cell == GAUGE_END {
            is_after_gauge = true;
        } else if is_after_gauge && *cell == BLANK {
            *cell = JOINING_BLANK;
        } else {
            is_after_gauge = false;
        }
    }
    cells
}

fn text_of(cells: &[char]) -> String {
    cells.iter().collect()
}

/// Where each column of a group starts: a cell some line draws, which every line has a column's gap before.
fn column_starts(block: &[Vec<char>]) -> Vec<usize> {
    let width = block.iter().map(Vec::len).max().unwrap_or_default();
    let is_blank = |line: &Vec<char>, at: usize| {
        line.get(at).is_none_or(|cell| *cell == BLANK || *cell == CURSOR)
    };
    (0..width)
        .filter(|at| block.iter().any(|line| !is_blank(line, *at)))
        .filter(|at| {
            block.iter().all(|line| {
                (at.saturating_sub(COLUMN_GAP)..*at).all(|before| is_blank(line, before))
            })
        })
        .collect()
}

/// Where each column ends: where the next starts, the last at the line's end.
fn column_ends(block: &[Vec<char>]) -> Vec<Option<usize>> {
    let starts = column_starts(block);
    starts.iter().skip(1).map(|start| Some(*start)).chain([None]).collect()
}

/// A column of a group: its heading, where its first line names no field and more follow, then its fields; none where
/// a row names no field.
fn column(
    block: &[Vec<char>],
    span: (usize, Option<usize>),
    targets: &mut Targets,
    cursor: &mut Option<TargetId>,
) -> Option<ColumnDescription> {
    let rows = column_lines(block, span);
    let heading = rows
        .first()
        .filter(|first| gap(&first.text).is_none() && !first.is_cursor && rows.len() > 1);
    let heading_text = heading.map(|first| first.text.trim().to_string());
    let skipped = usize::from(heading_text.is_some());
    let mut fields = Vec::new();
    let mut widest_value = 0;
    for row in rows.iter().skip(skipped) {
        let (label, value) = gap(&row.text)?;
        widest_value = widest_value.max(value.chars().count());
        let field = field(label, &value, targets);
        if row.is_cursor {
            *cursor = Some(field.target);
        }
        fields.push(field);
    }
    let label_cells =
        fields.iter().map(|field| field.label.chars().count()).max().unwrap_or_default();
    let measure =
        ColumnMeasure { label_cells: cells(label_cells), value_cells: cells(widest_value) };
    Some(ColumnDescription { heading: heading_text, measure, fields })
}

/// A column's lines past the cursor's mark, the blank ones before its first left out; the cells before the next
/// column hold that column's mark.
fn column_lines(block: &[Vec<char>], (start, end): (usize, Option<usize>)) -> Vec<ColumnLine> {
    let lines = block.iter().map(|line| {
        let end = end.map_or(line.len(), |end| end.saturating_sub(MARK_CELLS)).min(line.len());
        let part = &line[start.saturating_sub(MARK_CELLS).min(end)..end];
        let (mark, text) = part.split_at(MARK_CELLS.min(part.len()));
        ColumnLine { text: text_of(text).trim_end().to_string(), is_cursor: mark.contains(&CURSOR) }
    });
    let kept = lines.filter(|line| !line.text.trim().is_empty() || line.is_cursor);
    kept.skip_while(|line| line.text.trim().is_empty()).collect()
}

/// A row's label and its value, parted by a value's gap; none where the row has no such gap.
fn gap(text: &str) -> Option<(String, String)> {
    let cells: Vec<char> = text.trim_start().chars().collect();
    let start = (1..cells.len()).find(|at| {
        !cells[at - 1].is_whitespace()
            && cells[*at..].iter().take(GAP).all(|cell| cell.is_whitespace())
            && cells.len() > at + GAP
    })?;
    let end = (start..cells.len()).find(|at| !cells[*at].is_whitespace())?;
    let value = text_of(&cells[end..]).trim().replace(JOINING_BLANK, BLANK_TEXT);
    Some((text_of(&cells[..start]).trim().to_string(), value))
}

/// A field from its label and its value as the tracker draws it.
fn field(label: String, value: &str, targets: &mut Targets) -> FieldDescription {
    let (control, value_text, source_text) = control_of(value);
    FieldDescription {
        target: targets.next_target(),
        label,
        value_text,
        control,
        source_text,
        is_locked: false,
    }
}

/// A value's control, its text and where a value from above comes from, read from its marks.
fn control_of(value: &str) -> (FieldControl, String, Option<String>) {
    let has_picker = value.ends_with(PICKER);
    let value = value.trim_end_matches(PICKER).trim_end();
    let (value, source) = match value.rfind(FROM_ABOVE).filter(|_| value.ends_with(')')) {
        Some(at) => (&value[..at], Some(value[at + 1..].to_string())),
        None => (value, None),
    };
    if let Some(is_on) = toggle(value) {
        return (FieldControl::Toggle { is_on }, String::new(), source);
    }
    if let Some((control, reading)) = gauge(value) {
        return (control, reading, source);
    }
    let control = if has_picker {
        FieldControl::Choice { choices: None }
    } else if value.starts_with(OWN_EDITOR.0) && value.ends_with(OWN_EDITOR.1) {
        FieldControl::OwnEditor
    } else if value.trim_start_matches(['+', '-']).starts_with(|cell: char| cell.is_ascii_digit()) {
        FieldControl::Stepped
    } else {
        FieldControl::Typed
    };
    (control, value.to_string(), source)
}

/// A toggle's state, where the value is one.
fn toggle(value: &str) -> Option<bool> {
    let mut cells = value.chars();
    let only = cells.next().filter(|_| cells.next().is_none())?;
    (only == TOGGLE_OFF || TOGGLES_ON.contains(&only)).then(|| TOGGLES_ON.contains(&only))
}

/// A gauge's place along its track and its reading, where the value is one: a run of the gauge's characters, framed
/// or not, a centered one where it shows its middle.
fn gauge(value: &str) -> Option<(FieldControl, String)> {
    let (bar, reading) = match value.split_once(GAUGE_END) {
        Some((bar, reading)) if bar.starts_with(GAUGE_START) => {
            (bar.trim_start_matches(GAUGE_START), reading)
        }
        _ => value.split_once(BLANK).unwrap_or((value, "")),
    };
    if bar.is_empty() || !bar.chars().all(|cell| GAUGE.contains(cell)) {
        return None;
    }
    let bar: Vec<char> = bar.chars().collect();
    let count = f64::from(cells(bar.len()));
    let full: Vec<f64> = bar
        .iter()
        .enumerate()
        .filter(|(_, cell)| **cell == GAUGE_FULL)
        .map(|(at, _)| f64::from(cells(at)))
        .collect();
    let is_centered = bar.iter().any(|cell| GAUGE_CENTER.contains(cell));
    let middle = count * HALF;
    let fraction = if is_centered {
        let reach = match (full.first(), full.last()) {
            (Some(first), Some(last)) if *first >= middle - HALF => last + 1.0 - middle,
            (Some(first), _) => first - middle,
            _ => 0.0,
        };
        HALF + reach / count
    } else {
        f64::from(cells(full.len())) / count
    };
    let fraction = (fraction * GAUGE_GRAIN).round() / GAUGE_GRAIN;
    Some((FieldControl::Gauge { fraction, is_centered }, reading.trim().to_string()))
}

/// A count of cells as the description holds it.
pub fn cells(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}
