// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The layout checks every screen passes (CLAUDE.md, "Layout without baselines"): no line wider than the
//! screen, and every box character's arms met by its neighbors', so that no line of a box is broken.

use llamatron_strings::text::fill;
use llamatron_strings::{marks, named};
use llamatron_tracker::screen::constants::styles;
use llamatron_tracker::screen::drawing::{SELECTED_MARK, SPACE};
use llamatron_tracker::screen::style::Style;
use llamatron_tracker::screen::text::cell_width;
use llamatron_tracker::widgets::boxes::{arms_of, Arms, Weight};
use llamatron_tracker::widgets::geometry::WidgetArea;

/// What is wrong at a place of a screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Problem {
    /// The line is wider than the screen.
    Overflows,
    /// A box character's arm reaches a neighbor with no arm back.
    BrokenJoint,
    /// The layer shows the cursor's mark more than once.
    ManyCursors,
    /// The area a widget reported the cursor on shows no cursor: none of its cells is reversed or the cursor's block.
    CursorNotDrawn,
}

/// The area a widget reported the cursor on, in a screen of styled pieces, where none of its cells shows the cursor,
/// drawn reversed or as the cursor's block over a note, so that a widget's report and its drawing never part.
pub(super) fn undrawn_cursor(
    screen: &[Vec<(String, String)>],
    cursor: Option<WidgetArea>,
) -> Vec<LocatedProblem> {
    let Some(area) = cursor else {
        return Vec::new();
    };
    let shown = screen.get(area.top).map(|pieces| cursor_cells(pieces));
    let shown = shown.unwrap_or_default();
    let mut cells = area.left..area.left + area.size.width;
    if cells.any(|cell| shown.get(cell) == Some(&true)) {
        return Vec::new();
    }
    vec![LocatedProblem {
        problem: Problem::CursorNotDrawn,
        line: area.top,
        cell: area.left,
    }]
}

/// Whether each cell of a line of styled pieces shows the cursor: drawn in reverse video, or the cursor's block.
fn cursor_cells(pieces: &[(String, String)]) -> Vec<bool> {
    let mut cells = Vec::new();
    for (text, style) in pieces {
        let reversed = Style::parse(style).is_on(styles::REVERSE);
        for character in text.chars() {
            let block = marks::MSG_CURSOR_BLOCK.starts_with(character);
            let width = cell_width(&character.to_string());
            cells.extend(std::iter::repeat_n(reversed || block, width));
        }
    }
    cells
}

/// Every place past the first where a layer shows the cursor's mark, the marks of what an edge hides left out.
pub(super) fn extra_cursors(lines: &[String]) -> Vec<LocatedProblem> {
    let hidden = named(
        marks::MSG_HIDDEN_RIGHT,
        &[(fill::COUNT, String::new().into())],
    );
    let mut found = Vec::new();
    for (line, text) in lines.iter().enumerate() {
        let shown = text.replace(hidden.trim(), "");
        for (cell, _) in shown.match_indices(SELECTED_MARK) {
            found.push(LocatedProblem {
                problem: Problem::ManyCursors,
                line,
                cell,
            });
        }
    }
    found.into_iter().skip(1).collect()
}

/// A problem and where it is: its line, and its cell along the line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct LocatedProblem {
    pub(super) problem: Problem,
    pub(super) line: usize,
    pub(super) cell: usize,
}

/// A screen's lines as cells: each character in the cell it starts, a wide one's second cell left empty.
fn cells_of(lines: &[String]) -> Vec<Vec<String>> {
    lines
        .iter()
        .map(|line| {
            let mut cells = Vec::new();
            for character in line.chars() {
                let shown = character.to_string();
                let wide = cell_width(&shown);
                cells.push(shown);
                cells.extend((1..wide).map(|_| String::new()));
            }
            cells
        })
        .collect()
}

/// The blocks a grid draws a note or a bar with, which run through the lines between cells on purpose, as a held note
/// covers the edges of the steps it lasts across.
const BLOCKS: [char; 4] = ['█', '▓', '▒', '░'];
/// The marks an edge shows in place of a line where more lies beyond it, as Arrange's `›` past its last shown track.
const BEYOND_MARKS: [char; 4] = ['‹', '›', '◀', '▶'];

/// What stands in a neighboring cell, as a line reaching it sees it.
#[derive(Clone, Copy)]
enum Neighbor {
    /// A box character, by its arms.
    Box(Arms),
    /// A block, which a line may run into.
    Block,
    /// Anything else, or nothing.
    Other,
}

/// What stands at a line and a cell.
fn neighbor_at(cells: &[Vec<String>], line: Option<usize>, cell: Option<usize>) -> Neighbor {
    let Some(character) = line
        .zip(cell)
        .and_then(|(line, cell)| cells.get(line)?.get(cell))
    else {
        return Neighbor::Other;
    };
    if let Some(arms) = arms_of(character) {
        return Neighbor::Box(arms);
    }
    let runs_into = |each: char| BLOCKS.contains(&each) || BEYOND_MARKS.contains(&each);
    if character.chars().any(runs_into) {
        return Neighbor::Block;
    }
    Neighbor::Other
}

/// Whether a cell's arm toward a neighbor is met: by the neighbor's arm back, by a block it runs into, or by the edge
/// of a box of other weights drawn over it, as a dialog's heavy edge cuts the light lines of the page under it.
fn meets(arm: Weight, neighbor: Neighbor, back: fn(Arms) -> Weight) -> bool {
    if arm == Weight::None {
        return true;
    }
    match neighbor {
        Neighbor::Block => true,
        Neighbor::Other => false,
        Neighbor::Box(arms) => back(arms) != Weight::None || !weighs(arms, arm),
    }
}

/// Whether any of a box character's arms is of a weight.
fn weighs(arms: Arms, weight: Weight) -> bool {
    [arms.up, arms.down, arms.left, arms.right].contains(&weight)
}

/// The arms of the cell at a line and a cell, none for any character but a box's.
fn arms_at(cells: &[Vec<String>], line: usize, cell: usize) -> Arms {
    match neighbor_at(cells, Some(line), Some(cell)) {
        Neighbor::Box(arms) => arms,
        Neighbor::Block | Neighbor::Other => Arms::default(),
    }
}

/// Whether a box character's every arm is met by its neighbor's; an arm reaching off the screen, past its first or
/// last line or its width, meets nothing to break.
fn joint_holds(cells: &[Vec<String>], line: usize, cell: usize, width: usize) -> bool {
    let here = arms_at(cells, line, cell);
    let off_top = line == 0;
    let off_bottom = line + 1 >= cells.len();
    let off_left = cell == 0;
    let off_right = cell + 1 >= width;
    let above = neighbor_at(cells, line.checked_sub(1), Some(cell));
    let below = neighbor_at(cells, Some(line + 1), Some(cell));
    let left = neighbor_at(cells, Some(line), cell.checked_sub(1));
    let right = neighbor_at(cells, Some(line), Some(cell + 1));
    let row = &cells[line];
    if is_mark_between_sides(row, cell) {
        return true;
    }
    // A rule framing a label stops one space short of it: the space next to the rule, the label past the space.
    let space_and_label = 2;
    let labeled_left = cell
        .checked_sub(space_and_label)
        .is_some_and(|beyond| frames_text(row, beyond + 1, beyond));
    let labeled_right = frames_text(row, cell + 1, cell + space_and_label);
    (off_top || meets(here.up, above, |arms| arms.down))
        && (off_bottom
            || runs_on_below(cells, line, cell)
            || meets(here.down, below, |arms| arms.up))
        && (off_left || labeled_left || meets(here.left, left, |arms| arms.right))
        && (off_right
            || labeled_right
            || runs_on_right(row, cell)
            || meets(here.right, right, |arms| arms.left))
}

/// Whether a line reaching down past a grid's last drawn row runs on to rows a scrolled grid does not show: every cell
/// under it in its column is blank to the bottom of the layer.
fn runs_on_below(cells: &[Vec<String>], line: usize, cell: usize) -> bool {
    cells
        .iter()
        .skip(line + 1)
        .all(|row| row.get(cell).is_none_or(|under| under.trim().is_empty()))
}

/// Whether a line reaching right past a grid's last drawn column runs on to columns a scrolled or zoomed grid does not
/// show: every cell after it on its line is blank.
fn runs_on_right(row: &[String], cell: usize) -> bool {
    row.iter()
        .skip(cell + 1)
        .all(|after| after.trim().is_empty())
}

/// Whether a cell is part of a run of one rule character lying wholly inside a grid's cell, a plain side at each end of
/// it, as the pattern grid draws a ghost note's line: a mark drawn with a rule's character, which no line meets.
fn is_mark_between_sides(row: &[String], cell: usize) -> bool {
    let Some(arms) = row.get(cell).and_then(|character| arms_of(character)) else {
        return false;
    };
    let along = arms.up == Weight::None && arms.down == Weight::None;
    if !along {
        return false;
    }
    let same = |place: &usize| row.get(*place) == row.get(cell);
    let first = (0..=cell).rev().take_while(same).last().unwrap_or(cell);
    let last = (cell..row.len()).take_while(same).last().unwrap_or(cell);
    let is_side = |place: Option<usize>| {
        place
            .and_then(|place| row.get(place))
            .and_then(|character| arms_of(character))
            .is_some_and(|side| side.left == Weight::None && side.right == Weight::None)
    };
    is_side(first.checked_sub(1)) && is_side(Some(last + 1))
}

/// Whether a rule stops a space short of text, as an edge does around what it says (`── 1 more ▶ ─┘`): the cell next
/// to it a space, and the one past that a character that is neither a space nor a box's.
fn frames_text(row: &[String], space: usize, beyond: usize) -> bool {
    let is_space = row.get(space).is_some_and(|cell| cell.as_str() == SPACE);
    let is_text = row
        .get(beyond)
        .is_some_and(|cell| !cell.trim().is_empty() && arms_of(cell).is_none());
    is_space && is_text
}

/// Every line of a screen wider than its width.
pub(super) fn overflows(lines: &[String], width: usize) -> Vec<LocatedProblem> {
    let wide = lines
        .iter()
        .enumerate()
        .filter(|(_, text)| cell_width(text) > width);
    wide.map(|(line, _)| LocatedProblem {
        problem: Problem::Overflows,
        line,
        cell: width,
    })
    .collect()
}

/// Every box character of a layer of a width whose arm is not met.
pub(super) fn broken_joints(lines: &[String], width: usize) -> Vec<LocatedProblem> {
    let mut found = Vec::new();
    let cells = cells_of(lines);
    for (line, row) in cells.iter().enumerate() {
        for cell in 0..row.len() {
            if arms_of(&row[cell]).is_some() && !joint_holds(&cells, line, cell, width) {
                found.push(LocatedProblem {
                    problem: Problem::BrokenJoint,
                    line,
                    cell,
                });
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use llamatron_tracker::screen::drawing::BoxCharacters as Box;
    use llamatron_tracker::widgets::geometry::Size;

    use super::*;

    fn lines(rows: &[String]) -> Vec<String> {
        rows.to_vec()
    }

    #[test]
    fn a_closed_box_passes_and_a_broken_one_or_a_wide_line_does_not() {
        let width = 4;
        let closed = lines(&[
            format!("{}{}{}", Box::TOP_LEFT, Box::RULE, Box::TOP_RIGHT),
            format!("{} {}", Box::BAR, Box::BAR),
            format!("{}{}{}", Box::BOTTOM_LEFT, Box::RULE, Box::BOTTOM_RIGHT),
        ]);
        assert!(broken_joints(&closed, width).is_empty());
        assert!(overflows(&closed, width).is_empty());
        let broken = lines(&[
            format!("{}{}{}", Box::TOP_LEFT, Box::RULE, Box::TOP_RIGHT),
            format!("{}  ", Box::BAR),
            format!("{}{}{}", Box::BOTTOM_LEFT, Box::RULE, Box::BOTTOM_RIGHT),
        ]);
        assert!(!broken_joints(&broken, width).is_empty());
        let narrow = 2;
        assert!(!overflows(&closed, narrow).is_empty());
    }

    /// A reported cursor's cell drawn reversed, or as the cursor's block, shows the cursor; one drawn plain does not,
    /// and is found where it was reported.
    #[test]
    fn a_reported_cursor_shows_where_it_is_drawn_reversed_or_as_its_block() {
        let cell = "ab";
        let (plain, reversed) = (String::new(), styles::REVERSE.to_string());
        let block = marks::MSG_CURSOR_BLOCK.to_string();
        let area = WidgetArea {
            left: 1,
            top: 0,
            size: Size {
                width: 1,
                height: 1,
            },
        };
        let drawn_plain = vec![vec![(cell.to_string(), plain.clone())], vec![]];
        assert!(!undrawn_cursor(&drawn_plain, Some(area)).is_empty());
        let marked = vec![vec![
            (SPACE.to_string(), plain.clone()),
            (SPACE.to_string(), reversed),
        ]];
        assert!(undrawn_cursor(&marked, Some(area)).is_empty());
        let as_block = vec![vec![(SPACE.to_string(), plain.clone()), (block, plain)]];
        assert!(undrawn_cursor(&as_block, Some(area)).is_empty());
        let found = undrawn_cursor(&drawn_plain, Some(area));
        assert_eq!((found[0].line, found[0].cell), (area.top, area.left));
        assert!(undrawn_cursor(&drawn_plain, None).is_empty());
    }
}
