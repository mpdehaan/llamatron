// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab box's lines read as the details look's column groups: groups parted by blank lines, the boxes drawn inside (an
//! effect's, a modulator's) read as blank; columns starting where every line of the group has a column's gap before
//! and no value stands, each column a heading over rows of a label, its value's gap and the value as the
//! tracker draws it, some rows above the heading where the tracker draws them there (an effect's choice). A table (the modulation matrix's routes) is a group of its own, a column under each title, each cell a field
//! labeled by its row. A column of rows with no value (a kit's voices) is a list, each row a field with no value; a
//! box whose columns mix rows with values and rows without is not read.

use llamatron_ux::description::details::{
    UiColumnDescription, UiColumnGroupDescription, UiColumnMeasure, UiFieldControl,
    UiFieldDescription,
};
use llamatron_ux::window::targets::UiTargetId;

use crate::constants::{
    BLANK, BLANK_TEXT, BOXES, COLUMN_GAP, CURSOR, FROM_ABOVE, GAP, GAUGE, GAUGE_CENTER, GAUGE_END,
    GAUGE_FULL, GAUGE_GRAIN, GAUGE_START, HALF, JOINING_BLANK, LIGHT_RULE, LIST_COLUMN_GAP,
    MARK_CELLS, OWN_EDITOR, PICKER, TOGGLES_ON, TOGGLE_OFF,
};
use crate::targets::UiTargets;

/// A row of a column: its text past the cursor's mark, and whether the mark is on it.
struct UiColumnLine {
    text: String,
    is_cursor: bool,
}

/// A field as the tracker draws it: its label, its value with its marks, and whether the cursor is on it.
struct UiFieldLine {
    label: String,
    value: String,
    is_cursor: bool,
}

/// A table's column title and the cell it starts at.
struct UiTableTitle {
    start: usize,
    title: String,
}

type UiBlock = Vec<Vec<char>>;

/// The column groups of a tab box's lines, and the target of the field the cursor is on; none where the box is not
/// plain columns of fields.
pub fn column_groups(
    lines: &[String],
    targets: &mut UiTargets,
) -> Option<(Vec<UiColumnGroupDescription>, Option<UiTargetId>)> {
    let mut blocks: Vec<UiBlock> = Vec::new();
    let mut block = Vec::new();
    for line in lines.iter().map(|line| gauges_joined(line)).chain([Vec::new()]) {
        if is_blank_line(&line) {
            if !block.is_empty() {
                blocks.push(boxes_blanked(std::mem::take(&mut block)));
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
        if let Some(columns) = table_columns(&block, targets, &mut cursor) {
            groups.push(UiColumnGroupDescription { columns });
            continue;
        }
        let mut columns = Vec::new();
        for span in column_spans(&block) {
            columns.push(column(&block, span, targets, &mut cursor)?);
        }
        columns.retain(|column| !column.fields.is_empty());
        groups.push(UiColumnGroupDescription { columns });
    }
    Some((groups, cursor))
}

fn is_blank_line(cells: &[char]) -> bool {
    cells.iter().all(|cell| cell.is_whitespace())
}

/// A group with the boxes drawn inside a tab box read as blank, each box's insides then columns of their own, and the
/// lines its boxes' edges alone drew left out; a line blank inside the boxes parts no group, as a box holds together.
fn boxes_blanked(mut block: UiBlock) -> UiBlock {
    for cell in block.iter_mut().flatten() {
        if BOXES.contains(*cell) || *cell == LIGHT_RULE {
            *cell = BLANK;
        }
    }
    while block.last().is_some_and(|line| is_blank_line(line)) {
        block.pop();
    }
    let first = block.iter().position(|line| !is_blank_line(line)).unwrap_or(block.len());
    block.split_off(first)
}

/// A line's text between two cells, the cursor's mark read as blank.
fn segment(line: &[char], from: usize, to: usize) -> String {
    let cells = line.iter().take(to).skip(from);
    cells.map(|cell| if *cell == CURSOR { BLANK } else { *cell }).collect()
}

/// A table's columns, where a group is one: its first line the titles, over rows that each start with a label before
/// the first title and draw a cell under each title; each cell a field labeled by its row, the cursor on the cell
/// marked, else on the first cell of the row marked.
fn table_columns(
    block: &UiBlock,
    targets: &mut UiTargets,
    cursor: &mut Option<UiTargetId>,
) -> Option<Vec<UiColumnDescription>> {
    let (title_line, rows) = block.split_first()?;
    let titles = table_titles(title_line);
    let first = titles.first()?.start;
    let is_table = titles.len() > 1
        && !rows.is_empty()
        && rows.iter().all(|row| {
            let has_cells =
                titles.iter().all(|title| row.get(title.start).is_some_and(|cell| *cell != BLANK));
            has_cells && !segment(row, 0, first).trim().is_empty()
        });
    if !is_table {
        return None;
    }
    let ends: Vec<usize> =
        titles.iter().skip(1).map(|title| title.start).chain([usize::MAX]).collect();
    let mut cells: Vec<Vec<UiFieldLine>> = titles.iter().map(|_| Vec::new()).collect();
    for row in rows {
        let label = segment(row, 0, first).trim().to_string();
        let is_marked =
            |start: usize| start.checked_sub(1).and_then(|at| row.get(at)) == Some(&CURSOR);
        let marked = titles.iter().position(|title| is_marked(title.start));
        let cursor_cell = marked.or(row.contains(&CURSOR).then_some(0));
        for (place, (title, end)) in titles.iter().zip(&ends).enumerate() {
            let value = segment(row, title.start, *end).trim().to_string();
            let is_cursor = cursor_cell == Some(place);
            cells[place].push(UiFieldLine { label: label.clone(), value, is_cursor });
        }
    }
    let columns = titles.into_iter().zip(cells);
    let built =
        columns.map(|(title, fields)| column_of(Some(title.title), fields, targets, cursor));
    Some(built.collect())
}

/// A table's titles where they start, each parted from the next by a gap between columns.
fn table_titles(line: &[char]) -> Vec<UiTableTitle> {
    let gap_cells = LIST_COLUMN_GAP.len();
    let mut titles: Vec<UiTableTitle> = Vec::new();
    let mut blanks = gap_cells;
    for (at, cell) in segment(line, 0, usize::MAX).chars().enumerate() {
        if cell == BLANK {
            blanks += 1;
            continue;
        }
        if blanks >= gap_cells {
            titles.push(UiTableTitle { start: at, title: String::new() });
        }
        if let Some(last) = titles.last_mut() {
            if blanks > 0 && !last.title.is_empty() {
                last.title.push(BLANK);
            }
            last.title.push(cell);
        }
        blanks = 0;
    }
    titles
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

/// Where each column of a group starts: a cell some line draws, which every line has a column's gap before, and which
/// is no value: not every line drawing it has only a label before it, from the column before (labels share a width
/// across a tab's boxes, so a value may stand a column's gap past its label), or a line below the last that draws it
/// has words before it (a kit's voices, listed longer than the column beside); and where each ends,
/// where the next starts, the last at the line's end.
fn column_spans(block: &[Vec<char>]) -> Vec<(usize, Option<usize>)> {
    let width = block.iter().map(Vec::len).max().unwrap_or_default();
    let is_blank = |line: &Vec<char>, at: usize| {
        line.get(at).is_none_or(|cell| *cell == BLANK || *cell == CURSOR)
    };
    let gapped =
        (0..width).filter(|at| block.iter().any(|line| !is_blank(line, *at))).filter(|at| {
            block.iter().all(|line| {
                (at.saturating_sub(COLUMN_GAP)..*at).all(|before| is_blank(line, before))
            })
        });
    let mut starts: Vec<usize> = Vec::new();
    for at in gapped {
        let is_value = |from: usize| {
            let last = block.iter().rposition(|line| !is_blank(line, at)).unwrap_or_default();
            let after = block.iter().skip(last + 1);
            let has_words_after =
                after.into_iter().any(|line| !segment(line, from, at).trim().is_empty());
            !has_words_after
                && block.iter().filter(|line| !is_blank(line, at)).all(|line| {
                    let before = segment(line, from, at);
                    !before.trim().is_empty() && gap(&before).is_none()
                })
        };
        if starts.last().is_none_or(|from| !is_value(*from)) {
            starts.push(at);
        }
    }
    let ends = starts.iter().skip(1).map(|start| Some(*start)).chain([None]);
    starts.iter().copied().zip(ends).collect()
}

/// A column of a group: its blank lines above, its fields, and its heading, the first line that names no field where
/// more follow (under the fields above it, as an effect's settings' heading stands under the effect's choice); none
/// where some rows name no field and others do. A column whose rows all name no field is a list (a kit's voices), each
/// row a field with no value.
fn column(
    block: &[Vec<char>],
    span: (usize, Option<usize>),
    targets: &mut UiTargets,
    cursor: &mut Option<UiTargetId>,
) -> Option<UiColumnDescription> {
    let rows = column_lines(block, span);
    let heading_at = rows
        .iter()
        .position(|row| gap(&row.text).is_none() && !row.is_cursor)
        .filter(|at| at + 1 < rows.len());
    let heading = heading_at.map(|at| rows[at].text.trim().to_string());
    let below: Vec<&UiColumnLine> = rows
        .iter()
        .enumerate()
        .filter(|(at, _)| Some(*at) != heading_at)
        .map(|(_, row)| row)
        .collect();
    let is_list = heading_at.is_some() && below.iter().all(|row| gap(&row.text).is_none());
    let mut fields = Vec::new();
    for row in below {
        let (label, value) =
            if is_list { (row.text.trim().to_string(), String::new()) } else { gap(&row.text)? };
        fields.push(UiFieldLine { label, value, is_cursor: row.is_cursor });
    }
    let (start, end) = span;
    let is_blank =
        |line: &&Vec<char>| segment(line, start, end.unwrap_or(usize::MAX)).trim().is_empty();
    let mut column = column_of(heading, fields, targets, cursor);
    column.fields_above_heading = cells(heading_at.unwrap_or_default());
    column.blank_lines_above = cells(block.iter().take_while(is_blank).count());
    Some(column)
}

/// A column of fields under an optional heading, measured by its longest label and its widest value as drawn.
fn column_of(
    heading: Option<String>,
    lines: Vec<UiFieldLine>,
    targets: &mut UiTargets,
    cursor: &mut Option<UiTargetId>,
) -> UiColumnDescription {
    let widest = |text: fn(&UiFieldLine) -> &str| {
        cells(lines.iter().map(|line| text(line).chars().count()).max().unwrap_or_default())
    };
    let measure = UiColumnMeasure {
        label_cells: widest(|line| &line.label),
        value_cells: widest(|line| &line.value),
    };
    let mut fields = Vec::new();
    for line in lines {
        let field = field(line.label, &line.value, targets);
        if line.is_cursor {
            *cursor = Some(field.target);
        }
        fields.push(field);
    }
    UiColumnDescription {
        heading,
        measure,
        fields,
        fields_above_heading: 0,
        blank_lines_above: 0,
        envelope: None,
    }
}

/// A column's lines past the cursor's mark, the blank ones before its first left out; the cells before the next
/// column hold that column's mark.
fn column_lines(block: &[Vec<char>], (start, end): (usize, Option<usize>)) -> Vec<UiColumnLine> {
    let lines = block.iter().map(|line| {
        let end = end.map_or(line.len(), |end| end.saturating_sub(MARK_CELLS)).min(line.len());
        let part = &line[start.saturating_sub(MARK_CELLS).min(end)..end];
        let (mark, text) = part.split_at(MARK_CELLS.min(part.len()));
        UiColumnLine {
            text: text_of(text).trim_end().to_string(),
            is_cursor: mark.contains(&CURSOR),
        }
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
fn field(label: String, value: &str, targets: &mut UiTargets) -> UiFieldDescription {
    let (control, value_text, source_text) = control_of(value);
    UiFieldDescription {
        target: targets.next_target(),
        label,
        value_text,
        control,
        source_text,
        is_locked: false,
        edit: None,
    }
}

/// A value's control, its text and where a value from above comes from, read from its marks.
fn control_of(value: &str) -> (UiFieldControl, String, Option<String>) {
    let has_picker = value.ends_with(PICKER);
    let value = value.trim_end_matches(PICKER).trim_end();
    let (value, source) = match value.rfind(FROM_ABOVE).filter(|_| value.ends_with(')')) {
        Some(at) => (&value[..at], Some(value[at + 1..].to_string())),
        None => (value, None),
    };
    if value.is_empty() {
        return (UiFieldControl::Fixed, String::new(), source);
    }
    if let Some(is_on) = toggle(value) {
        return (UiFieldControl::Toggle { is_on }, String::new(), source);
    }
    if let Some((control, reading)) = gauge(value) {
        return (control, reading, source);
    }
    let control = if has_picker {
        UiFieldControl::Choice { choices: None }
    } else if value.starts_with(OWN_EDITOR.0) && value.ends_with(OWN_EDITOR.1) {
        UiFieldControl::OwnEditor
    } else if value.trim_start_matches(['+', '-']).starts_with(|cell: char| cell.is_ascii_digit()) {
        UiFieldControl::Stepped
    } else {
        UiFieldControl::Typed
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
fn gauge(value: &str) -> Option<(UiFieldControl, String)> {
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
    Some((UiFieldControl::Gauge { fraction, is_centered }, reading.trim().to_string()))
}

/// A count of cells as the description holds it.
pub fn cells(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}
