// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of drawing a tab box.

use llamatron_names::{file_format, fill};
use llamatron_strings::{marks, named};

use super::*;
use crate::fields::field::Field;
use crate::screen::drawing::BoxCharacters as Box;
use crate::screen::text::Segment;

fn tall_box(fields: usize) -> TabBox {
    let off = false;
    let toggles = (0..fields)
        .map(|place| Field::toggle(&format!("Field {place}"), off))
        .collect();
    let label = "Many";
    TabBox {
        label: label.to_string(),
        tabs: vec![Tab::new(label, vec![TabColumn::new(None, toggles)])],
    }
}

fn count_text(template: &str, count: usize) -> String {
    named(template, &[(fill::COUNT, count.into())])
}

#[test]
fn a_box_cut_to_fit_keeps_its_bottom_edge_and_the_cursor_in_sight() {
    let (fields, max_rows, wide) = (20, 5, 80);
    let tab_box = tall_box(fields);
    let options = DrawOptions {
        cell: 0,
        open: &|_| false,
    };
    let row_count = box_rows(&options, &tab_box, wide) - BLANK_LINES_UNDER;
    let mut first_row = 0;
    for field in 0..fields {
        let window = BoxWindow {
            max_rows,
            first_row,
        };
        let view = BoxView {
            chosen: 0,
            cursor: Some(BoxCursor::Field(field)),
            width: wide,
            window: Some(window),
        };
        let drawn = draw_tab_box(&options, &tab_box, &view);
        let lines = drawn.lines;
        assert_eq!(lines.len(), BOX_FRAME_LINES + max_rows, "field {field}");
        let bottom = lines.last().expect("a bottom edge").text();
        assert!(
            bottom.starts_with(Box::BOTTOM_LEFT) && bottom.ends_with(Box::BOTTOM_RIGHT),
            "field {field}: {bottom}"
        );
        let line = drawn.cursor_line.expect("the cursor's line");
        assert!(
            lines[line].text().contains(&format!("Field {field}")),
            "field {field} is in sight"
        );
        first_row = drawn.first_row;
        let below = row_count.saturating_sub(first_row + max_rows);
        let text_above = count_text(marks::MSG_HIDDEN_ABOVE, first_row);
        let text_below = count_text(marks::MSG_HIDDEN_BELOW, below);
        assert_eq!(bottom.contains(&text_above), first_row > 0, "{bottom}");
        assert_eq!(bottom.contains(&text_below), below > 0, "{bottom}");
    }
}

#[test]
fn a_boxed_column_cut_to_fit_has_both_its_edges_and_the_cursor_in_sight() {
    let (fields, max_rows, wide) = (20, 6, 80);
    let mut tab_box = tall_box(fields);
    tab_box.tabs[0].columns[0].boxed = true;
    let options = DrawOptions {
        cell: 0,
        open: &|_| false,
    };
    let mut first_row = 0;
    for field in 0..fields {
        let window = BoxWindow {
            max_rows,
            first_row,
        };
        let view = BoxView {
            chosen: 0,
            cursor: Some(BoxCursor::Field(field)),
            width: wide,
            window: Some(window),
        };
        let drawn = draw_tab_box(&options, &tab_box, &view);
        let mut rows = Vec::new();
        for line in &drawn.lines[TAB_ROW_LINES..TAB_ROW_LINES + max_rows] {
            rows.push(line.text());
        }
        let with = |corner: &str| rows.iter().filter(|row| row.contains(corner)).count();
        assert_eq!(with(Box::TOP_LEFT), 1, "field {field}: {rows:#?}");
        assert_eq!(with(Box::BOTTOM_LEFT), 1, "field {field}: {rows:#?}");
        let line = drawn.cursor_line.expect("the cursor's line");
        assert!(drawn.lines[line].text().contains(&format!("Field {field}")));
        first_row = drawn.first_row;
    }
}

/// An effect's second column is one more column of the same box: two blocks, the second with a column joined to it, draw
/// two boxes, and the joined column's field stands inside the second box, beside its own first field.
#[test]
fn a_joined_column_stands_inside_the_box_before_it() {
    let (first, second, joined_label, wide) = ("FX 1", "FX 2", "Service", 160);
    let boxed_column = |label: &str| {
        let mut column = TabColumn::new(None, vec![Field::toggle(label, false)]);
        column.boxed = true;
        column
    };
    let mut joined = boxed_column(joined_label);
    joined.joined = true;
    let tab = Tab::new(
        "FX",
        vec![boxed_column(first), boxed_column(second), joined],
    );
    let tab_box = TabBox {
        label: tab.label.clone(),
        tabs: vec![tab],
    };
    let options = DrawOptions {
        cell: 0,
        open: &|_| false,
    };
    let view = BoxView {
        chosen: 0,
        cursor: None,
        width: wide,
        window: None,
    };
    let lines: Vec<String> = draw_tab_box(&options, &tab_box, &view)
        .lines
        .iter()
        .map(Text::text)
        .collect();
    let row = lines
        .iter()
        .find(|line| line.contains(joined_label))
        .expect("the joined column's field");
    // The tab box's two sides, and two sides for each of the two boxes.
    let (outer_sides, box_sides) = (2, 4);
    assert_eq!(
        row.matches(Box::BAR).count(),
        outer_sides + box_sides,
        "{row}"
    );
    let after_second = row.split(second).nth(1).expect("the second block's field");
    let between = after_second.split(joined_label).next().unwrap_or_default();
    assert!(!between.contains(Box::BAR), "{row}");
}

/// A heading may stand after a column's first fields, as an effect's first column's heading stands under its choice of
/// effect: the joined column lowered by a line puts its own heading beside it, the fields under the two headings stand
/// side by side, and the cursor, drawn or moved by line, lands on the field it is on.
#[test]
fn a_heading_under_a_columns_first_field_stands_beside_a_lowered_columns_heading() {
    let (choice, low, high, low_field, high_field, wide) =
        ("FX 1", "LOW", "HIGH", "Low A", "High A", 160);
    let off = false;
    let mut first = TabColumn::new(
        Some(low),
        vec![Field::toggle(choice, off), Field::toggle(low_field, off)],
    );
    first.boxed = true;
    first.fields_above_heading = 1;
    let mut joined = TabColumn::new(Some(high), vec![Field::toggle(high_field, off)]);
    joined.boxed = true;
    joined.joined = true;
    joined.blank_lines_above = 1;
    let tab = Tab::new("FX", vec![first, joined]);
    let tab_box = TabBox {
        label: tab.label.clone(),
        tabs: vec![tab.clone()],
    };
    let options = DrawOptions {
        cell: 0,
        open: &|_| false,
    };
    let low_field_index = 1;
    let view = BoxView {
        chosen: 0,
        cursor: Some(BoxCursor::Field(low_field_index)),
        width: wide,
        window: None,
    };
    let drawn = draw_tab_box(&options, &tab_box, &view);
    let lines: Vec<String> = drawn.lines.iter().map(Text::text).collect();
    let line_of = |text: &str| lines.iter().position(|line| line.contains(text));
    let heading_line = line_of(low).expect("LOW");
    assert!(lines[heading_line].contains(high), "{lines:#?}");
    assert_eq!(line_of(choice), Some(heading_line - 1), "{lines:#?}");
    assert!(lines[heading_line + 1].contains(high_field), "{lines:#?}");
    assert_eq!(drawn.cursor_line, line_of(low_field));
    let positions = field_positions(&options, &tab, wide);
    let (low_place, high_place) = (positions[low_field_index], positions[low_field_index + 1]);
    assert_eq!(low_place.line, high_place.line);
}

#[test]
fn a_box_with_room_is_drawn_whole() {
    let (fields, wide) = (4, 80);
    let tab_box = tall_box(fields);
    let options = DrawOptions {
        cell: 0,
        open: &|_| false,
    };
    let whole = box_rows(&options, &tab_box, wide);
    let window = BoxWindow {
        max_rows: whole + 1,
        first_row: 0,
    };
    let view = BoxView {
        chosen: 0,
        cursor: None,
        width: wide,
        window: Some(window),
    };
    let drawn = draw_tab_box(&options, &tab_box, &view);
    assert_eq!(drawn.lines.len(), BOX_FRAME_LINES + whole);
    assert_eq!(drawn.first_row, 0);
}

#[test]
fn a_boxed_column_dims_its_edges_but_not_its_fields() {
    let label = "LFO 1";
    let mut column = TabColumn::new(None, vec![Field::toggle(label, false)]);
    column.boxed = true;
    let tab = Tab::new("LFOs", vec![column]);
    let options = DrawOptions {
        cell: 0,
        open: &|_| false,
    };
    let wide = 80;
    let drawn = draw_columns(&options, &tab, wide, None);
    let line = drawn[0]
        .0
        .iter()
        .find(|line| line.text().contains(label))
        .expect("the field's line");
    let is_dim = |segment: &Segment| segment.style.is_on(file_format::ChordSymbol::DIMINISHED);
    let segments = line.segments();
    assert!(
        segments
            .iter()
            .filter(|segment| segment.text.contains(label))
            .all(|segment| !is_dim(segment)),
        "the label is not dim"
    );
    assert!(
        segments
            .iter()
            .any(|segment| segment.text.contains(Box::BAR) && is_dim(segment)),
        "the box's bar is"
    );
}

#[test]
fn a_bottom_edge_saying_what_a_row_does_keeps_its_width_and_corners() {
    let width = 40;
    let remark = "Mod 1 to Osc / Pitch";
    let hidden_at_right = 3;
    let hidden = HiddenColumns {
        left: 0,
        right: hidden_at_right,
    };
    for (words, hidden) in [
        (Some(remark), HiddenColumns::default()),
        (None, hidden),
        (Some(remark), hidden),
    ] {
        let text = BottomEdge {
            remark: words,
            columns: hidden,
            rows: HiddenRows::default(),
        };
        let edge = draw_bottom_edge(&text, width).text();
        assert_eq!(cell_width(&edge), width, "{edge}");
        assert!(
            edge.starts_with(Box::BOTTOM_LEFT) && edge.ends_with(Box::BOTTOM_RIGHT),
            "{edge}"
        );
        if let Some(words) = words {
            assert!(edge.contains(words), "{edge}");
        }
    }
}
