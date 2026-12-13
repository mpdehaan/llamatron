// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tracker's screen read as a page of the details look: its caption, its sides, its row of tabs with the chosen one,
//! and its tab box, as columns of fields where they are plain ones and else as the terminal's characters; a page with
//! no tab box, its lines between the caption and the legend as the terminal's characters; and a list page's names.

use llamatron_ux::description::details::{
    UiColumnDescription, UiDetailsDescription, UiPageColor, UiPageStripe, UiTabBoxMeasure,
    UiTabLabel,
};
use llamatron_ux::description::grid::UiCharacterGrid;
use llamatron_ux::looks::tab_ids::tab_id;

use crate::columns::{cells, column_groups};
use crate::constants::{
    BLANK, BLANK_TEXT, BODY_LINE, BOXES, BOX_BOTTOM, BOX_LEFT_EDGES, BOX_TOP, CAPTION_LINE,
    CAPTION_PARTS, CHOSEN_EDGE, CURSOR, EDGES, LIGHT_RULE, LIST_COLUMN_GAP, RULE_LENGTH,
    SIDES_LINES, TAB_EDGE, TAB_ROW_LINES, TOGGLES_ON, TOGGLE_OFF,
};
use crate::targets::UiTargets;

/// A boxed label of a row of tabs or sides: its title, its toggle where it has one, whether it is chosen, and whether
/// it begins a group.
struct UiBoxedLabel {
    title: String,
    is_on: Option<bool>,
    is_chosen: bool,
    is_group_start: bool,
}

/// The caption a screen's third line gives, in the words a person reads: "Editing Track: chords".
fn caption(lines: &[String]) -> String {
    let text = lines.get(CAPTION_LINE).map_or("", |line| line.trim());
    let (head, name) = text.split_once(CAPTION_PARTS).unwrap_or((text, ""));
    let head = title_case(head);
    if name.is_empty() {
        head
    } else {
        format!("{head}{CAPTION_PARTS}{name}")
    }
}

/// Words with each run of letters begun in capitals and the rest in small letters: "FILE/GLOBAL" is "File/Global".
fn title_case(words: &str) -> String {
    let mut is_after_letter = false;
    let mut cased = String::new();
    for cell in words.chars() {
        if is_after_letter {
            cased.extend(cell.to_lowercase());
        } else {
            cased.extend(cell.to_uppercase());
        }
        is_after_letter = cell.is_alphabetic();
    }
    cased
}

/// The labels of a row of tabs or sides, each boxed between edges; one is chosen where its edge is doubled, or where
/// the line under the row, where given, is open under it. A blank between two edges begins a group.
fn labels(row: &[char], under: Option<&[char]>) -> Vec<UiBoxedLabel> {
    let edges: Vec<usize> =
        (0..row.len()).filter(|at| row[*at] == TAB_EDGE || row[*at] == CHOSEN_EDGE).collect();
    let mut found = Vec::new();
    let mut is_group_start = true;
    for pair in edges.windows(EDGES) {
        let (start, end) = (pair[0], pair[1]);
        let text: String = row[start + 1..end].iter().collect();
        let text = text.trim();
        if text.is_empty() {
            is_group_start = true;
            continue;
        }
        let toggle =
            text.chars().last().filter(|mark| *mark == TOGGLE_OFF || TOGGLES_ON.contains(mark));
        let title = toggle.map_or(text, |mark| text.trim_end_matches(mark).trim_end());
        let edge = under.map(|under| &under[(start + 1).min(under.len())..end.min(under.len())]);
        let is_open =
            edge.is_some_and(|edge| !edge.is_empty() && edge.iter().all(|cell| *cell == BLANK));
        let is_chosen = row[start] == CHOSEN_EDGE || is_open;
        found.push(UiBoxedLabel {
            title: title.to_string(),
            is_on: toggle.map(|mark| TOGGLES_ON.contains(&mark)),
            is_chosen,
            is_group_start,
        });
        is_group_start = false;
    }
    found
}

/// A tab or a side, by its kind, its target the next; none for a title of no kind known.
fn label(targets: &mut UiTargets, boxed: UiBoxedLabel, color: UiPageColor) -> Option<UiTabLabel> {
    let UiBoxedLabel { title, is_on, is_chosen, is_group_start } = boxed;
    let id = tab_id(&title, color)?;
    Some(UiTabLabel { target: targets.next_target(), id, title, is_chosen, is_group_start, is_on })
}

/// The titles of the row of tabs a screen shows, where it has one.
pub fn tab_titles(lines: &[String]) -> Vec<String> {
    let Some(row) = tab_row(lines) else {
        return Vec::new();
    };
    labels(&cells_of(&lines[row]), None).into_iter().map(|boxed| boxed.title).collect()
}

fn cells_of(line: &str) -> Vec<char> {
    line.chars().collect()
}

/// The line a screen's row of tabs stands on: the line under a box's top, over a box's edge.
pub fn tab_row(lines: &[String]) -> Option<usize> {
    (BODY_LINE..lines.len().saturating_sub(1)).find(|at| {
        lines[at - 1].starts_with(BOX_TOP)
            && lines[*at].starts_with(TAB_EDGE)
            && lines[at + 1].chars().next().is_some_and(|edge| BOX_LEFT_EDGES.contains(&edge))
    })
}

/// A screen's sides: the boxed row over its tabs, the chosen side's box doubled.
fn sides(lines: &[String], targets: &mut UiTargets, color: UiPageColor) -> Option<Vec<UiTabLabel>> {
    let row = SIDES_LINES.filter_map(|at| lines.get(at)).find(|line| {
        line.contains(CHOSEN_EDGE) && line.trim_start().starts_with([CHOSEN_EDGE, TAB_EDGE, CURSOR])
    });
    let Some(row) = row else {
        return Some(Vec::new());
    };
    let found = labels(&cells_of(&row.replace(CURSOR, BLANK_TEXT)), None);
    let firsts = found
        .into_iter()
        .enumerate()
        .map(|(at, boxed)| UiBoxedLabel { is_group_start: at == 0, ..boxed });
    firsts.map(|boxed| label(targets, boxed, color)).collect()
}

/// A tab box's lines inside its edges, from under its row of tabs to its bottom, the blank ones at either end left out.
fn box_lines(lines: &[String], row: usize) -> Vec<String> {
    let inside =
        lines.iter().skip(row + TAB_ROW_LINES).take_while(|line| !line.starts_with(BOX_BOTTOM));
    let cut = inside.map(|line| {
        let after_edge: String = line.chars().skip(1).collect();
        after_edge.trim_end().trim_end_matches(TAB_EDGE).trim_end().to_string()
    });
    trimmed(cut.collect())
}

/// Lines with the blank ones at either end left out.
fn trimmed(mut lines: Vec<String>) -> Vec<String> {
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    let first = lines.iter().position(|line| !line.trim().is_empty()).unwrap_or(lines.len());
    lines.split_off(first)
}

/// Lines as the terminal's characters, the cursor's mark left out.
fn grid(lines: Vec<String>) -> UiCharacterGrid {
    UiCharacterGrid {
        lines: trimmed(lines).into_iter().map(|line| line.replace(CURSOR, BLANK_TEXT)).collect(),
    }
}

/// A page as one tab's capture, read from a screen with a tab box; none where a tab or side is of no kind known.
pub fn tab_capture(lines: &[String], color: UiPageColor) -> Option<UiDetailsDescription> {
    let mut targets = UiTargets::default();
    let sides = sides(lines, &mut targets, color)?;
    let row = tab_row(lines)?;
    let under = lines.get(row + 1).map(|under| cells_of(under));
    let boxed = labels(&cells_of(&lines[row]), under.as_deref());
    let tabs: Vec<UiTabLabel> =
        boxed.into_iter().map(|boxed| label(&mut targets, boxed, color)).collect::<Option<_>>()?;
    let inner = box_lines(lines, row);
    let chosen = tabs.iter().find(|tab| tab.is_chosen).map(|tab| tab.target);
    let mut page = empty_page(lines, color);
    match column_groups(&inner, &mut targets) {
        Some((groups, cursor)) => {
            page.groups = groups;
            page.cursor = cursor.or(chosen);
        }
        None => {
            page.grid = Some(grid(inner));
            page.cursor = chosen;
        }
    }
    page.sides = sides;
    page.tabs = tabs;
    Some(page)
}

/// A page with no tab box, its lines between its caption and its legend's rule as the terminal's characters.
pub fn drawn_page(lines: &[String], color: UiPageColor) -> UiDetailsDescription {
    let mut page = empty_page(lines, color);
    page.grid = Some(grid(body_lines(lines).to_vec()));
    page
}

fn empty_page(lines: &[String], color: UiPageColor) -> UiDetailsDescription {
    UiDetailsDescription {
        stripe: UiPageStripe { color, caption: caption(lines) },
        list: None,
        grid: None,
        sections: Vec::new(),
        sides: Vec::new(),
        tabs: Vec::new(),
        tab_box: UiTabBoxMeasure { rows: 0 },
        groups: Vec::new(),
        cursor: None,
        view_switch: None,
        buttons: Vec::new(),
    }
}

/// A page's lines between its caption and its legend's rule.
pub fn body_lines(lines: &[String]) -> &[String] {
    let rule = LIGHT_RULE.to_string().repeat(RULE_LENGTH);
    let end = (BODY_LINE..lines.len())
        .rev()
        .find(|at| lines[*at].starts_with(&rule))
        .unwrap_or(lines.len());
    lines.get(BODY_LINE..end).unwrap_or_default()
}

/// The names in a list page's first column, under its heading where it has one, the row that adds one left out.
pub fn list_names(lines: &[String], heading: Option<&str>, new_row: &str) -> Vec<String> {
    list_lines(lines, heading, new_row).iter().map(|row| first_column(row)).collect()
}

/// The text of a list's row's first column.
pub fn first_column(row: &str) -> String {
    row.split(LIST_COLUMN_GAP).next().unwrap_or(row).trim().to_string()
}

/// The lines of a list's rows under its heading, each from its first cell to its last, the row that adds left out.
pub fn list_lines(lines: &[String], heading: Option<&str>, new_row: &str) -> Vec<String> {
    let mut is_under = heading.is_none();
    let mut rows = Vec::new();
    for line in body_lines(lines) {
        let text = line.replace(CURSOR, BLANK_TEXT);
        let text = text.trim_matches([BLANK, TAB_EDGE]);
        if heading.is_some_and(|heading| text.starts_with(heading)) {
            is_under = true;
        } else if is_under
            && !text.is_empty()
            && !text.starts_with(|cell| BOXES.contains(cell) || cell == LIGHT_RULE)
            && !text.starts_with(new_row)
        {
            rows.push(text.trim().to_string());
        }
    }
    rows
}

/// The rows of a capture: its drawing's lines, its list's rows and heading, or its groups' tallest columns.
pub fn rows_of(page: &UiDetailsDescription) -> u32 {
    if let Some(grid) = &page.grid {
        return cells(grid.lines.len());
    }
    if let Some(list) = &page.list {
        return cells(list.rows.len() + 1);
    }
    let group_rows = page.groups.iter().map(|group| {
        1 + group.columns.iter().map(UiColumnDescription::lines).max().unwrap_or_default()
    });
    group_rows.sum()
}

/// The lines of a dialog the tracker draws over a screen, such as its About, found by its title: the text between its
/// edges under the title, down to its bottom, each line's inner margin and trailing blanks left out, as are its blank
/// lines at the top and the foot and the line of its keys, last, which the window's own keys replace.
pub fn dialog_lines(lines: &[String], title: &str) -> Vec<String> {
    let Some(top) = lines.iter().position(|line| line.contains(title)) else {
        return Vec::new();
    };
    let edge_of = |line: &str| line.trim().chars().next();
    let edge = edge_of(&lines[top]);
    let inside = lines.iter().skip(top + 1).take_while(|line| edge_of(line) == edge);
    let texts: Vec<String> = inside
        .map(|line| {
            let text = line.trim().trim_matches(|cell| Some(cell) == edge);
            text.strip_prefix(BLANK).unwrap_or(text).trim_end().to_string()
        })
        .collect();
    let keys = texts.iter().rposition(|text| !text.is_empty()).unwrap_or_default();
    let shown = texts.get(..keys).unwrap_or_default();
    let first = shown.iter().position(|text| !text.is_empty()).unwrap_or(shown.len());
    let last = shown.iter().rposition(|text| !text.is_empty()).map_or(first, |at| at + 1);
    shown.get(first..last).unwrap_or_default().to_vec()
}
