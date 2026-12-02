// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `drawing`.

use llamatron_names::{file_format, fill};
use llamatron_strings::{marks, named};

use super::*;
use crate::fields::field::Field;
use crate::screen::drawing::BoxCharacters as Box;
use crate::screen::text::Segment;

/// A tab box of many fields, each a toggle named by its number.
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

/// A count of hidden things as a bottom edge says it.
fn count_text(template: &str, count: usize) -> String {
    named(template, &[(fill::COUNT, count.into())])
}

/// A tab box cut to fit its page keeps its bottom edge, shows only as many rows as it is given, scrolls to keep the
/// cursor's field in sight, whichever field the cursor is on, and says in its bottom edge how many rows are hidden
/// above and below, and neither where none is.
#[test]
fn a_box_cut_to_fit_keeps_its_bottom_edge_and_the_cursor_in_sight() {
    let (fields, most_rows, wide) = (20, 5, 80);
    let tab_box = tall_box(fields);
    let looks = DrawOptions {
        cell: 0,
        open: &|_| false,
    };
    // The rows the tab holds: the box's, less the blank row it keeps under them, which is never counted as hidden.
    let held = box_rows(&looks, &tab_box, wide) - SPACE_UNDER;
    let mut first_row = 0;
    for field in 0..fields {
        let window = BoxWindow {
            most_rows,
            first_row,
        };
        let view = BoxView {
            chosen: 0,
            cursor: Some(BoxCursor::Field(field)),
            width: wide,
            window: Some(window),
        };
        let drawn = drawn_tab_box(&looks, &tab_box, &view);
        let lines = drawn.lines;
        assert_eq!(lines.len(), BOX_FRAME_LINES + most_rows, "field {field}");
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
        let below = held.saturating_sub(first_row + most_rows);
        let above_said = count_text(marks::MSG_HIDDEN_ABOVE, first_row);
        let below_said = count_text(marks::MSG_HIDDEN_BELOW, below);
        assert_eq!(bottom.contains(&above_said), first_row > 0, "{bottom}");
        assert_eq!(bottom.contains(&below_said), below > 0, "{bottom}");
    }
}

/// A box with room for all its rows is drawn whole.
#[test]
fn a_box_with_room_is_drawn_whole() {
    let (fields, wide) = (4, 80);
    let tab_box = tall_box(fields);
    let looks = DrawOptions {
        cell: 0,
        open: &|_| false,
    };
    let whole = box_rows(&looks, &tab_box, wide);
    let window = BoxWindow {
        most_rows: whole + 1,
        first_row: 0,
    };
    let view = BoxView {
        chosen: 0,
        cursor: None,
        width: wide,
        window: Some(window),
    };
    let drawn = drawn_tab_box(&looks, &tab_box, &view);
    assert_eq!(drawn.lines.len(), BOX_FRAME_LINES + whole);
    assert_eq!(drawn.first_row, 0);
}

/// A boxed column dims its box alone: the fields inside are drawn as any field is, never greyed out with the edges.
#[test]
fn a_boxed_column_dims_its_edges_but_not_its_fields() {
    let label = "LFO 1";
    let mut column = TabColumn::new(None, vec![Field::toggle(label, false)]);
    column.boxed = true;
    let tab = Tab::new("LFOs", vec![column]);
    let looks = DrawOptions {
        cell: 0,
        open: &|_| false,
    };
    let wide = 80;
    let drawn = drawn_columns(&looks, &tab, wide, None);
    let line = drawn[0]
        .0
        .iter()
        .find(|line| line.text().contains(label))
        .expect("the field's line");
    let dimmed = |segment: &Segment| segment.style.is_on(file_format::ChordSymbol::DIMINISHED);
    let segments = line.segments();
    assert!(
        segments
            .iter()
            .filter(|segment| segment.text.contains(label))
            .all(|segment| !dimmed(segment)),
        "the label is not dim"
    );
    assert!(
        segments
            .iter()
            .any(|segment| segment.text.contains(Box::BAR) && dimmed(segment)),
        "the box's bar is"
    );
}

/// The bottom edge saying what a row does keeps the box's width and corners, with the words along its rule, and
/// with nothing to say or count it is the plain edge's width too.
#[test]
fn a_bottom_edge_saying_what_a_row_does_keeps_its_width_and_corners() {
    let width = 40;
    let said = "Mod 1 to Osc / Pitch";
    let hidden_at_right = 3;
    let hidden = Hidden {
        left: 0,
        right: hidden_at_right,
    };
    for (words, hidden) in [
        (Some(said), Hidden::default()),
        (None, hidden),
        (Some(said), hidden),
    ] {
        let says = EdgeSays {
            said: words,
            columns: hidden,
            rows: HiddenRows::default(),
        };
        let edge = bottom_edge_saying(&says, width).text();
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
