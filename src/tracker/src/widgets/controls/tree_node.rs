// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws one node of a tree that stands beside the panel of the node under its cursor: the cursor's mark, the node's
//! indent under the node that holds it, its open or closed mark, its name, and the figures it sums up, such as a
//! section's bars and Energy, always in the tree's one width.

use llamatron_strings::marks;

use crate::screen::drawing::{fit, fit_aligned, Align, INDENT, PICKED_MARK, SELECTED_MARK, SPACE};
use crate::screen::text::{cell_width, padded, Text};
use crate::widgets::controls::label::Label;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

/// The cells every node of a tree takes, its cursor's mark included.
pub const TREE_WIDTH: usize = 25;
/// The cells a node's name takes beside its figures, its count's cells, and the cells of its Energy bar.
const NAME_CELLS: usize = 11;
const COUNT_CELLS: usize = 3;
const ENERGY_CELLS: i64 = 5;
/// The steps of Energy each cell of the bar stands for.
const STEPS_A_CELL: i64 = 2;

/// Whether a node holds nodes, and whether they show under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    Leaf,
    Open,
    Closed,
}

/// Where a node stands to the cursor: under it, the node whose panel shows while the cursor is elsewhere, or neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    Cursor,
    Chosen,
    Neither,
}

impl Focus {
    /// The focus of a row that may be under the cursor and may be the chosen one; the cursor wins.
    pub fn of(has_cursor: bool, is_chosen: bool) -> Focus {
        if has_cursor {
            return Focus::Cursor;
        }
        if is_chosen {
            Focus::Chosen
        } else {
            Focus::Neither
        }
    }
}

/// Whether the node is being carried in Move mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carried {
    Yes,
    No,
}

/// What a node sums up beside its name: a count, such as a section's bars, and a level from 1 to 10, such as its
/// Energy, drawn as a bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeFigures {
    pub count: usize,
    pub level: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub name: String,
    pub depth: usize,
    pub branch: Branch,
    pub figures: Option<NodeFigures>,
    pub focus: Focus,
    pub carried: Carried,
}

/// The mark before a row of a list whose chosen row's settings stand beside it: the cursor's, the chosen row's while
/// the cursor is elsewhere, or none.
pub fn chosen_mark(focus: Focus) -> Text {
    match focus {
        Focus::Cursor => Text::styled(SELECTED_MARK, style_of(Role::Cursor)),
        Focus::Chosen => Text::styled(PICKED_MARK, style_of(Role::Cursor)),
        Focus::Neither => Text::plain(INDENT),
    }
}

/// The style of a chosen row's name: the cursor's color for the chosen row, bold under the cursor.
pub fn chosen_name_style(focus: Focus) -> &'static str {
    match focus {
        Focus::Cursor => style_of(Role::Chosen),
        Focus::Chosen => style_of(Role::Cursor),
        Focus::Neither => style_of(Role::Plain),
    }
}

/// A level drawn in a bar of five cells, each two steps, an odd level ending in a half cell, so that every level from
/// 1 to 10 is drawn exactly.
pub fn energy_bar(level: i64) -> String {
    let level = level.clamp(0, ENERGY_CELLS * STEPS_A_CELL);
    let full = level / STEPS_A_CELL;
    let half = level % STEPS_A_CELL;
    let empty = ENERGY_CELLS - full - half;
    let mut bar = marks::MSG_ENERGY_FULL.repeat(full as usize);
    bar.push_str(&marks::MSG_ENERGY_HALF.repeat(half as usize));
    bar.push_str(&marks::MSG_ENERGY_EMPTY.repeat(empty as usize));
    bar
}

impl TreeNode {
    fn branch_mark(&self) -> &'static str {
        match self.branch {
            Branch::Leaf => "",
            Branch::Open => marks::MSG_TREE_OPEN_MARK,
            Branch::Closed => marks::MSG_TREE_CLOSED_MARK,
        }
    }

    /// The cells the name has: its fixed cells beside figures, else what the line leaves after the marks.
    fn name_room(&self, before: usize) -> usize {
        match self.figures {
            Some(_) => NAME_CELLS,
            None => TREE_WIDTH.saturating_sub(before),
        }
    }

    /// The name in its room, between a carried row's brackets, which stand in place of the spaces around it.
    fn shown_name(&self, room: usize) -> String {
        let fitted = fit(&self.name, room);
        match self.carried {
            Carried::No => fitted,
            Carried::Yes => carried_name(&fitted, room),
        }
    }

    fn figures_text(&self) -> String {
        let Some(figures) = self.figures else {
            return String::new();
        };
        let count = fit_aligned(&figures.count.to_string(), COUNT_CELLS, Align::Right);
        format!("{SPACE}{count}{SPACE}{}", energy_bar(figures.level))
    }

    /// The node's line, exactly the tree's width.
    pub fn line(&self) -> Text {
        let mut line = match self.carried {
            Carried::No => chosen_mark(self.focus),
            Carried::Yes => carried_mark(),
        };
        line.append(&INDENT.repeat(self.depth), style_of(Role::Plain));
        line.append(self.branch_mark(), style_of(Role::Heading));
        let room = self.name_room(line.cell_len());
        line.append(&self.shown_name(room), chosen_name_style(self.focus));
        line.append(&self.figures_text(), style_of(Role::Value));
        line.truncate(TREE_WIDTH);
        let short = TREE_WIDTH.saturating_sub(line.cell_len());
        line.append(&SPACE.repeat(short), style_of(Role::Plain));
        line
    }
}

/// A carried row's mark: the cursor's, its space given to the opening bracket.
fn carried_mark() -> Text {
    let mut mark = Text::styled(SELECTED_MARK.trim_end(), style_of(Role::Cursor));
    mark.append(marks::MSG_MOVING_OPEN, style_of(Role::Plain));
    mark
}

/// A name fitted to its room with the closing bracket after it, in the first space after the name, or after the room
/// where the name fills it.
fn carried_name(fitted: &str, room: usize) -> String {
    let name = fitted.trim_end();
    let closed = format!("{name}{}", marks::MSG_MOVING_CLOSE);
    padded(&closed, room.max(cell_width(&closed)))
}

impl Widget for TreeNode {
    fn measure(&self, width: usize) -> Size {
        Label::value(&self.line().text()).measure(width)
    }

    fn draw(&self, _width: usize, _map: &mut Map) -> Vec<Text> {
        vec![self.line()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A node that holds nodes, and a short name of a section.
    const HOLDER: &str = "a holder";
    const SHORT_NAME: &str = "a short one";

    fn node(name: &str, depth: usize) -> TreeNode {
        TreeNode {
            name: name.to_string(),
            depth,
            branch: Branch::Leaf,
            figures: None,
            focus: Focus::Neither,
            carried: Carried::No,
        }
    }

    fn section(name: &str, count: usize, level: i64) -> TreeNode {
        TreeNode {
            figures: Some(NodeFigures { count, level }),
            ..node(name, 0)
        }
    }

    fn column_of(line: &str, text: &str) -> usize {
        let at = line.find(text).unwrap_or(line.len());
        cell_width(&line[..at])
    }

    #[test]
    fn every_node_is_the_trees_width_whatever_it_holds() {
        let long_name = "a name far longer than the tree is wide";
        let (count, level, deep) = (16, 7, 3);
        let mut open = node(HOLDER, 1);
        open.branch = Branch::Open;
        let mut carried = section("verse-1", count, level);
        carried.carried = Carried::Yes;
        let nodes = [
            node("Song", 0),
            node(long_name, 0),
            node(long_name, deep),
            section("chorus-1", count, level),
            section(long_name, count, level),
            open,
            carried,
        ];
        for each in nodes {
            assert_eq!(
                each.line().cell_len(),
                TREE_WIDTH,
                "{:?}",
                each.line().text()
            );
            assert_eq!(each.measure(TREE_WIDTH).width, TREE_WIDTH);
        }
    }

    #[test]
    fn a_node_held_by_another_stands_indented_under_it() {
        let name = "kick";
        let (top, child, grandchild) = (0, 1, 2);
        let at_top = column_of(&node(name, top).line().text(), name);
        let under = column_of(&node(name, child).line().text(), name);
        let further = column_of(&node(name, grandchild).line().text(), name);
        assert_eq!(under - at_top, cell_width(INDENT));
        assert_eq!(further - under, cell_width(INDENT));
    }

    #[test]
    fn a_node_that_holds_nodes_shows_whether_they_are_open() {
        let mut drums = node(HOLDER, 0);
        drums.branch = Branch::Closed;
        assert!(drums
            .line()
            .text()
            .contains(marks::MSG_TREE_CLOSED_MARK.trim()));
        drums.branch = Branch::Open;
        assert!(drums
            .line()
            .text()
            .contains(marks::MSG_TREE_OPEN_MARK.trim()));
        let leaf = node(HOLDER, 0).line().text();
        assert!(!leaf.contains(marks::MSG_TREE_OPEN_MARK.trim()));
    }

    #[test]
    fn every_level_has_a_bar_of_its_own_five_cells_wide() {
        let (least, most) = (1, 10);
        let bars: Vec<String> = (least..=most).map(energy_bar).collect();
        for (place, bar) in bars.iter().enumerate() {
            let cells = usize::try_from(ENERGY_CELLS).unwrap_or(0);
            assert_eq!(cell_width(bar), cells);
            assert!(!bars[place + 1..].contains(bar), "{bar}");
        }
        let odd = 7;
        assert!(energy_bar(odd).contains(marks::MSG_ENERGY_HALF));
        let even = 6;
        assert!(!energy_bar(even).contains(marks::MSG_ENERGY_HALF));
    }

    #[test]
    fn figures_line_up_whatever_the_name_and_cut_a_long_name() {
        let (count, level) = (8, 4);
        let short = section(SHORT_NAME, count, level).line().text();
        let long = section("pre-chorus-12", count, level).line().text();
        let bar = energy_bar(level);
        assert_eq!(column_of(&short, &bar), column_of(&long, &bar));
        assert!(long.contains(llamatron_names::characters::ELLIPSIS));
    }

    #[test]
    fn the_cursor_and_the_chosen_node_are_marked_apart() {
        let name = "guitar";
        let mut under_cursor = node(name, 0);
        under_cursor.focus = Focus::Cursor;
        let mut chosen = node(name, 0);
        chosen.focus = Focus::Chosen;
        assert!(under_cursor.line().text().starts_with(SELECTED_MARK));
        assert!(chosen.line().text().starts_with(PICKED_MARK));
        let plain = node(name, 0).line().text();
        assert!(!plain.starts_with(SELECTED_MARK) && !plain.starts_with(PICKED_MARK));
    }

    #[test]
    fn a_carried_node_is_drawn_between_brackets_and_keeps_its_figures_in_place() {
        let (count, level) = (16, 5);
        let mut carried = section("verse-1", count, level);
        carried.carried = Carried::Yes;
        let line = carried.line().text();
        assert!(line.contains(&format!(
            "{}verse-1{}",
            marks::MSG_MOVING_OPEN,
            marks::MSG_MOVING_CLOSE
        )));
        let resting = section("verse-1", count, level).line().text();
        let bar = energy_bar(level);
        assert_eq!(column_of(&line, &bar), column_of(&resting, &bar));
    }
}
