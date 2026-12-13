// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of drawing a tab box.

use llamatron_model::file::constants::file_format;

use super::*;
use crate::constants::characters;
use crate::fields::field::{ChoiceField, Field};
use crate::keys::shown::KeyItem;
use crate::screen::drawing::{BoxCharacters as Box, INDENT};
use crate::screen::text::Segment;

fn tall_box(fields: usize) -> TabBox {
    let off = false;
    let toggles = (0..fields).map(|place| Field::toggle(&format!("Field {place}"), off)).collect();
    let label = "Many";
    TabBox {
        label: label.to_string(),
        tabs: vec![FieldTab::new(label, vec![TabColumn::new(None, toggles)])],
    }
}

fn count_text(template: &str, count: usize) -> String {
    named(template, &[(fill::COUNT, count.into())])
}

#[test]
fn a_box_cut_to_fit_keeps_its_bottom_edge_and_the_cursor_in_sight() {
    let (fields, max_rows, wide) = (20, 5, 80);
    let tab_box = tall_box(fields);
    let options = DrawOptions { cell: 0, open: &|_| false };
    let row_count = box_rows(&options, &tab_box, wide) - BLANK_LINES_UNDER;
    let mut first_row = 0;
    for field in 0..fields {
        let window = VisibleRows { max_rows, first_row };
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
    let options = DrawOptions { cell: 0, open: &|_| false };
    let mut first_row = 0;
    for field in 0..fields {
        let window = VisibleRows { max_rows, first_row };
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
    let tab = FieldTab::new("FX", vec![boxed_column(first), boxed_column(second), joined]);
    let tab_box = TabBox { label: tab.label.clone(), tabs: vec![tab] };
    let options = DrawOptions { cell: 0, open: &|_| false };
    let view = BoxView { chosen: 0, cursor: None, width: wide, window: None };
    let lines: Vec<String> =
        draw_tab_box(&options, &tab_box, &view).lines.iter().map(Text::text).collect();
    let row =
        lines.iter().find(|line| line.contains(joined_label)).expect("the joined column's field");
    // The tab box's two sides, and two sides for each of the two boxes.
    let (outer_sides, box_sides) = (2, 4);
    assert_eq!(row.matches(Box::BAR).count(), outer_sides + box_sides, "{row}");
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
    let mut first =
        TabColumn::new(Some(low), vec![Field::toggle(choice, off), Field::toggle(low_field, off)]);
    first.boxed = true;
    first.fields_above_heading = 1;
    let mut joined = TabColumn::new(Some(high), vec![Field::toggle(high_field, off)]);
    joined.boxed = true;
    joined.joined = true;
    joined.blank_lines_above = 1;
    let tab = FieldTab::new("FX", vec![first, joined]);
    let tab_box = TabBox { label: tab.label.clone(), tabs: vec![tab.clone()] };
    let options = DrawOptions { cell: 0, open: &|_| false };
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

/// A tab of two columns: a choice of names, showing one of them, and a field of text beside it.
fn choice_beside_a_field(current: &str, names: &[&str]) -> TabBox {
    let names: Vec<String> = names.iter().map(|name| name.to_string()).collect();
    let choice = Field::choice(ChoiceField {
        label: "Restart",
        title: None,
        choices: names.clone(),
        unavailable: Vec::new(),
        names: Some(names),
        current,
        shown: None,
        leaves_out: None,
    });
    let beside = Field::text("Beside", "", "");
    let columns = vec![TabColumn::new(None, vec![choice]), TabColumn::new(None, vec![beside])];
    TabBox { label: "Two".to_string(), tabs: vec![FieldTab::new("Two", columns)] }
}

/// Where the column beside a column of choices starts, the choice showing one of its names, in a box of a width.
fn beside_at(current: &str, names: &[&str], wide: usize) -> Option<usize> {
    let options = DrawOptions { cell: 0, open: &|_| false };
    let view = BoxView { chosen: 0, cursor: None, width: wide, window: None };
    let tab_box = choice_beside_a_field(current, names);
    let lines: Vec<String> =
        draw_tab_box(&options, &tab_box, &view).lines.iter().map(Text::text).collect();
    lines.iter().find_map(|line| line.find("Beside"))
}

#[test]
fn a_column_of_choices_keeps_the_width_of_its_longest_so_the_column_beside_it_stays() {
    let (short, long, wide) = ("every clip", "on every new scene", 80);
    assert!(beside_at(short, &[short, long], wide).is_some());
    assert_eq!(beside_at(short, &[short, long], wide), beside_at(long, &[short, long], wide));
}

#[test]
fn a_column_whose_longest_choice_would_not_fit_the_smallest_screen_takes_the_width_it_shows() {
    let (short, wide) = ("every clip", 120);
    let long = "a choice so long that this column and the next no longer fit in 80";
    let fixed = beside_at(long, &[short, long], wide);
    assert!(beside_at(short, &[short, long], wide) < fixed, "{fixed:?}");
}

#[test]
fn a_box_with_room_is_drawn_whole() {
    let (fields, wide) = (4, 80);
    let tab_box = tall_box(fields);
    let options = DrawOptions { cell: 0, open: &|_| false };
    let whole = box_rows(&options, &tab_box, wide);
    let window = VisibleRows { max_rows: whole + 1, first_row: 0 };
    let view = BoxView { chosen: 0, cursor: None, width: wide, window: Some(window) };
    let drawn = draw_tab_box(&options, &tab_box, &view);
    assert_eq!(drawn.lines.len(), BOX_FRAME_LINES + whole);
    assert_eq!(drawn.first_row, 0);
}

#[test]
fn a_boxed_column_dims_its_edges_but_not_its_fields() {
    let label = "LFO 1";
    let mut column = TabColumn::new(None, vec![Field::toggle(label, false)]);
    column.boxed = true;
    let tab = FieldTab::new("LFOs", vec![column]);
    let options = DrawOptions { cell: 0, open: &|_| false };
    let wide = 80;
    let drawn = draw_columns(&options, &tab, wide, None);
    let line =
        drawn[0].0.iter().find(|line| line.text().contains(label)).expect("the field's line");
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
        segments.iter().any(|segment| segment.text.contains(Box::BAR) && is_dim(segment)),
        "the box's bar is"
    );
}

/// A tab of a tree of nodes beside a panel of settings, the tree's chosen node first.
fn tree_box(nodes: usize, panel_fields: usize) -> TabBox {
    use crate::fields::controls::tree_node::{NodeKind, TreeNodeControl};
    use crate::widgets::controls::tree_node::Carried;
    let tree = (0..nodes)
        .map(|place| {
            Field::tree_node(
                &format!("node {place}"),
                TreeNodeControl {
                    kind: NodeKind::Leaf,
                    depth: place % DEPTHS,
                    figures: None,
                    is_chosen: place == 0,
                    carried: Carried::No,
                    place: None,
                },
            )
        })
        .collect();
    let settings = (0..panel_fields)
        .map(|place| Field::fixed(&format!("Setting {place}"), &place.to_string()))
        .collect();
    let label = "Tree";
    let foot = vec![KeyItem::of(
        &crate::keybindings::WizardPage::CLASS,
        &crate::keybindings::WizardPage::TAB_PAGES,
    )];
    let tab =
        FieldTab::new(label, vec![TabColumn::tree(tree), TabColumn::panel("PANEL", settings)])
            .with_foot(foot);
    TabBox { label: label.to_string(), tabs: vec![tab] }
}

fn draw_tree_box(tab_box: &TabBox, cursor: usize, window: Option<VisibleRows>) -> BoxImage {
    let options = DrawOptions { cell: 0, open: &|_| false };
    let view = BoxView {
        chosen: 0,
        cursor: Some(BoxCursor::Field(cursor)),
        width: TREE_BOX_WIDTH,
        window,
    };
    draw_tab_box(&options, tab_box, &view)
}

const TREE_BOX_WIDTH: usize = 80;
/// The depths the test tree's nodes take in turn: a node, then one under it.
const DEPTHS: usize = 2;
/// The foot's line counted from the box's end, above the bottom edge.
const FOOT_FROM_END: usize = 2;

/// The column of the rule between a tree and its panel, on a line that has it.
fn rule_cell(line: &str) -> Option<usize> {
    let characters: Vec<char> = line.chars().collect();
    let inside = 1..characters.len().saturating_sub(1);
    inside.into_iter().find(|column| characters[*column].to_string() == Box::BAR)
}

#[test]
fn a_trees_rule_runs_in_one_column_from_the_top_edge_to_the_bottom_edge_joining_both() {
    let (nodes, settings) = (6, 3);
    let drawn = draw_tree_box(&tree_box(nodes, settings), 0, None);
    let lines: Vec<String> = drawn.lines.iter().map(Text::text).collect();
    let inside = &lines[TAB_ROW_LINES..lines.len() - 1];
    let columns: Vec<Option<usize>> = inside.iter().map(|line| rule_cell(line)).collect();
    let first = columns[0].expect("a rule beside the tree");
    assert!(columns.iter().all(|column| *column == Some(first)), "{lines:#?}");
    for line in &lines[TAB_ROW_LINES - 1..] {
        assert_eq!(cell_width(line), TREE_BOX_WIDTH, "{line}");
    }
    let edge: Vec<char> = lines[TAB_ROW_LINES - 1].chars().collect();
    assert_eq!(edge[first].to_string(), Box::TOP_TEE, "{lines:#?}");
    let bottom: Vec<char> = lines.last().expect("a bottom edge").chars().collect();
    assert_eq!(bottom[first].to_string(), Box::BOTTOM_TEE, "{lines:#?}");
}

#[test]
fn a_scrolled_tree_keeps_its_cursor_in_sight_and_its_rule_joins_the_top_edge() {
    let (nodes, settings, max_rows) = (20, 2, 6);
    let tab_box = tree_box(nodes, settings);
    let last = nodes - 1;
    let window = VisibleRows { max_rows, first_row: 0 };
    let drawn = draw_tree_box(&tab_box, last, Some(window));
    let lines: Vec<String> = drawn.lines.iter().map(Text::text).collect();
    let cursor = drawn.cursor_line.expect("the cursor's line");
    assert!(lines[cursor].contains(&format!("node {last}")), "{lines:#?}");
    let first_row = &lines[TAB_ROW_LINES];
    let column = rule_cell(first_row).expect("a rule on the first row");
    let edge: Vec<char> = lines[TAB_ROW_LINES - 1].chars().collect();
    assert_eq!(edge[column].to_string(), Box::TOP_TEE, "{lines:#?}");
}

#[test]
fn a_rule_under_an_open_tab_ends_short_of_the_tabs_opening() {
    let (nodes, settings) = (4, 2);
    let mut tab_box = tree_box(nodes, settings);
    let tree_tab = tab_box.tabs.remove(0);
    let before =
        [labels::MSG_WIZARD_GENRE_TAB, labels::MSG_WIZARD_FORM_TAB, labels::MSG_WIZARD_BAND_TAB]
            .map(|label| FieldTab::new(label, Vec::new()));
    let wide =
        FieldTab { label: "A tab wide enough to stand over the rule".to_string(), ..tree_tab };
    tab_box.tabs = before.into_iter().chain([wide]).collect();
    let options = DrawOptions { cell: 0, open: &|_| false };
    let view = BoxView {
        chosen: tab_box.tabs.len() - 1,
        cursor: Some(BoxCursor::Field(0)),
        width: TREE_BOX_WIDTH,
        window: None,
    };
    let drawn = draw_tab_box(&options, &tab_box, &view);
    let lines: Vec<String> = drawn.lines.iter().map(Text::text).collect();
    let first_row: Vec<char> = lines[TAB_ROW_LINES].chars().collect();
    let end = first_row.iter().position(|cell| cell.to_string() == Box::BAR_TOP_END);
    let column = end.expect("the rule's end under the open tab");
    let edge: Vec<char> = lines[TAB_ROW_LINES - 1].chars().collect();
    assert_eq!(edge[column], ' ', "{lines:#?}");
}

#[test]
fn a_child_node_stands_indented_under_the_node_before_it() {
    let (nodes, settings) = (2, 1);
    let drawn = draw_tree_box(&tree_box(nodes, settings), 0, None);
    let lines: Vec<String> = drawn.lines.iter().map(Text::text).collect();
    let column_of = |name: &str| {
        let line = lines.iter().find(|line| line.contains(name)).expect("the node's line");
        line.find(name).map(|at| cell_width(&line[..at]))
    };
    let (top, child) = (column_of("node 0"), column_of("node 1"));
    assert_eq!(child.zip(top).map(|(child, top)| child - top), Some(INDENT.len()));
}

#[test]
fn the_foot_says_its_keys_on_the_last_line_even_when_the_box_is_cut() {
    let (nodes, settings, max_rows) = (20, 2, 6);
    let tab_box = tree_box(nodes, settings);
    let window = VisibleRows { max_rows, first_row: 0 };
    for window in [None, Some(window)] {
        let drawn = draw_tree_box(&tab_box, 0, window);
        let lines: Vec<String> = drawn.lines.iter().map(Text::text).collect();
        let foot = &lines[lines.len() - FOOT_FROM_END];
        let key = crate::keybindings::WizardPage::TAB_PAGES.name;
        assert!(foot.contains(key), "{lines:#?}");
    }
}

#[test]
fn a_panel_wider_than_its_room_is_cut_at_the_side_and_its_remarks_wrap() {
    let (nodes, settings) = (3, 1);
    let mut tab_box = tree_box(nodes, settings);
    let long = "a remark far too long to stand beside a tree on one line of an eighty column box";
    tab_box.tabs[0].columns[1].remarks = vec![long.to_string()];
    let wide_label = "a label wide enough to push its value past the box's right side";
    tab_box.tabs[0].columns[1].fields = vec![Field::fixed(wide_label, wide_label)];
    let drawn = draw_tree_box(&tab_box, 0, None);
    let lines: Vec<String> = drawn.lines.iter().map(Text::text).collect();
    for line in &lines[TAB_ROW_LINES - 1..] {
        assert_eq!(cell_width(line), TREE_BOX_WIDTH, "{line}");
    }
    assert!(lines.iter().any(|line| line.contains("node 0")));
    let cut = lines.iter().find(|line| line.contains("a label wide"));
    assert!(cut.is_some_and(|line| line.contains(characters::ELLIPSIS)));
    let first_words = lines.iter().any(|line| line.contains("a remark far"));
    let last_words = lines.iter().any(|line| line.contains("eighty column box"));
    assert!(first_words && last_words, "{lines:#?}");
}

#[test]
fn a_bottom_edge_saying_what_a_row_does_keeps_its_width_and_corners() {
    let width = 40;
    let remark = "Mod 1 to Osc / Pitch";
    let hidden_at_right = 3;
    let hidden = HiddenColumns { left: 0, right: hidden_at_right };
    for (words, hidden) in
        [(Some(remark), HiddenColumns::default()), (None, hidden), (Some(remark), hidden)]
    {
        let text = BottomEdge { remark: words, columns: hidden, rows: HiddenRows::default() };
        let edge = draw_bottom_edge(&text, width).text();
        assert_eq!(cell_width(&edge), width, "{edge}");
        assert!(edge.starts_with(Box::BOTTOM_LEFT) && edge.ends_with(Box::BOTTOM_RIGHT), "{edge}");
        if let Some(words) = words {
            assert!(edge.contains(words), "{edge}");
        }
    }
}
