// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a row of tabs on top of a box.

use llamatron_session::drawing::boxes::{ArmLine, Arms, Weight};
use llamatron_session::drawing::frame::{Frame, FrameEdge, BOX_SIDES};
use llamatron_session::drawing::text::cell_width;
use llamatron_session::drawing::{padded, Styles, SPACE};

use crate::prelude::*;

pub(crate) const NAME_LINE: usize = 1;

pub(crate) const INSET: &str = SPACE;

pub(crate) fn inner_width(width: usize) -> usize {
    width.saturating_sub(BOX_SIDES + INSET.len() * BOX_SIDES)
}

#[derive(Clone, Debug)]
pub(crate) struct TabName {
    pub(crate) name: String,
    pub(crate) dim: bool,
    /// Whether a gap stands before the tab, setting it and the tabs after it apart as a group.
    pub(crate) starts_group: bool,
}

impl TabName {
    pub(crate) fn plain(name: &str) -> TabName {
        TabName { name: name.to_string(), dim: false, starts_group: false }
    }

    fn width(&self) -> usize {
        cell_width(&padded(&self.name))
    }
}

/// Where each tab's left and right edges stand in the row, a gap of one cell before a tab that starts a group.
struct TabEdges {
    left: Vec<usize>,
    right: Vec<usize>,
}

impl TabEdges {
    fn of(names: &[TabName]) -> TabEdges {
        let mut edges = TabEdges {
            left: Vec::with_capacity(names.len()),
            right: Vec::with_capacity(names.len()),
        };
        for tab in names {
            let left = match edges.right.last() {
                None => 0,
                Some(right) if tab.starts_group => right + GAP_CELLS + 1,
                Some(right) => *right,
            };
            edges.left.push(left);
            edges.right.push(left + tab.width() + 1);
        }
        edges
    }

    /// The column just past the row's last edge, its width.
    fn row_width(&self) -> usize {
        self.right.last().map_or(1, |right| right + 1)
    }
}

/// The cells of the gap before a tab that starts a group.
const GAP_CELLS: usize = 1;

/// The tabs split where each group starts, every tab after the first that starts a group beginning a new one.
fn groups(names: &[TabName]) -> Vec<&[TabName]> {
    let mut groups = Vec::new();
    let mut from = 0;
    for (index, tab) in names.iter().enumerate().skip(1) {
        if tab.starts_group {
            groups.push(&names[from..index]);
            from = index;
        }
    }
    groups.push(&names[from..]);
    groups
}

#[derive(Clone, Copy)]
pub(crate) struct TabBar<'a> {
    pub(crate) tabs: &'a [TabName],
    pub(crate) chosen: usize,
    pub(crate) has_cursor: bool,
}

pub(crate) fn boxed_tabs(bar: TabBar<'_>, width: usize, lines: &[Text]) -> Vec<Text> {
    let inner = inner_width(width);
    let frame = Frame::new(Weight::Light);
    let mut result = tab_row(bar, width);
    for line in lines {
        let mut boxed = Text::plain(&format!("{}{INSET}", frame.bar()));
        let shown = line.slice_cells(inner);
        let length = shown.cell_len();
        boxed.append_text(&shown);
        boxed.append(
            &format!("{}{INSET}{}", SPACE.repeat(inner - length), frame.bar()),
            Styles::PLAIN,
        );
        result.push(boxed);
    }
    result.push(Text::plain(&frame.edge(FrameEdge::Bottom, width - BOX_SIDES)));
    result
}

fn tab_row(bar: TabBar<'_>, width: usize) -> Vec<Text> {
    let TabBar { tabs, chosen, has_cursor } = bar;
    let (names, chosen_index) = visible_tabs(tabs, chosen, width);
    let frame = Frame::new(Weight::Light);
    let gap = SPACE.repeat(GAP_CELLS);
    let tops: Vec<String> = groups(&names)
        .iter()
        .map(|group| {
            let widths: Vec<usize> = group.iter().map(TabName::width).collect();
            frame.rule(FrameEdge::Top, &widths)
        })
        .collect();
    let mut middle = Text::default();
    for (index, tab) in names.iter().enumerate() {
        if index == 0 || tab.starts_group {
            if index > 0 {
                middle.append(&gap, Styles::PLAIN);
            }
            middle.append(frame.bar(), Styles::PLAIN);
        }
        middle.append(&padded(&tab.name), &tab_style(tab, index == chosen_index, has_cursor));
        middle.append(frame.bar(), Styles::PLAIN);
    }
    vec![
        Text::plain(&tops.join(&gap)),
        middle,
        Text::plain(&top_edge(&TabEdges::of(&names), chosen_index, width)),
    ]
}

/// How a tab's name is drawn: reversed where the cursor is on it, bold where it is the chosen tab, dim where it is off.
fn tab_style(tab: &TabName, is_chosen: bool, has_cursor: bool) -> String {
    let style = match (is_chosen, has_cursor) {
        (true, true) => Styles::REVERSE,
        (true, false) => Styles::BOLD,
        (false, true) | (false, false) => Styles::PLAIN,
    };
    if tab.dim {
        return format!("{style} {}", Styles::DIM).trim().to_string();
    }
    style.to_string()
}

fn top_edge(edges: &TabEdges, chosen: usize, width: usize) -> String {
    let last = width.max(edges.row_width()) - 1;
    let mut line = ArmLine::new(last + 1);
    line.add_run(0, edges.left[chosen], Weight::Light);
    line.add_run(edges.right[chosen], last, Weight::Light);
    let up = Arms { up: Weight::Light, ..Arms::default() };
    for column in edges.left.iter().chain(&edges.right) {
        line.add(*column, up);
    }
    let down = Arms { down: Weight::Light, ..Arms::default() };
    line.add(0, down);
    line.add(width - 1, down);
    line.drawn()
}

fn visible_tabs(names: &[TabName], chosen: usize, width: usize) -> (Vec<TabName>, usize) {
    let row_width = |first: usize, last: usize| {
        let gaps = names[first + 1..=last].iter().filter(|tab| tab.starts_group).count();
        // A group's start takes its gap and the left edge of its own box.
        let mut total = 1
            + gaps * (GAP_CELLS + 1)
            + names[first..=last].iter().map(|tab| tab.width() + 1).sum::<usize>();
        if first > 0 {
            total += cell_width(&padded(marks::MSG_TABS_HIDDEN_BEFORE)) + 1;
        }
        if last + 1 < names.len() {
            total += cell_width(&padded(marks::MSG_TABS_HIDDEN_AFTER)) + 1;
        }
        total
    };
    let (mut first, mut last) = (chosen, chosen);
    loop {
        let mut has_grown = false;
        if last + 1 < names.len() && row_width(first, last + 1) <= width {
            last += 1;
            has_grown = true;
        }
        if first > 0 && row_width(first - 1, last) <= width {
            first -= 1;
            has_grown = true;
        }
        if !has_grown {
            break;
        }
    }
    let mut shown: Vec<TabName> = names[first..=last].to_vec();
    shown[0].starts_group = false;
    let mut chosen_index = chosen - first;
    if first > 0 {
        shown.insert(0, TabName::plain(marks::MSG_TABS_HIDDEN_BEFORE));
        chosen_index += 1;
    }
    if last + 1 < names.len() {
        shown.push(TabName::plain(marks::MSG_TABS_HIDDEN_AFTER));
    }
    (shown, chosen_index)
}

#[cfg(test)]
mod tests {
    use llamatron_session::drawing::BoxCharacters;

    use super::*;

    /// A tab that starts a group stands one cell after the group before: the tabs' top and names break there, each
    /// group closed by its own corners and sides, and the box's top edge runs on under the gap with no arm up.
    #[test]
    fn a_gap_before_a_group_breaks_the_tabs_and_leaves_the_box_edge_whole() {
        let width = 40;
        let mut later = TabName::plain("Later");
        later.starts_group = true;
        let names = [TabName::plain("First"), TabName::plain("Second"), later];
        let bar = TabBar { tabs: &names, chosen: 0, has_cursor: false };
        let lines: Vec<String> = tab_row(bar, width).iter().map(Text::text).collect();
        let cells = |line: &str| line.chars().collect::<Vec<char>>();
        let (top_line, edge_line) = (0, 2);
        let top = cells(&lines[top_line]);
        let middle = cells(&lines[NAME_LINE]);
        let edge = cells(&lines[edge_line]);
        assert_eq!(top.len(), middle.len());
        let edges = TabEdges::of(&names);
        let (second, later_place) = (1, 2);
        let before = edges.right[second];
        let gap = before + GAP_CELLS;
        let after = edges.left[later_place];
        let char_of = |text: &str| text.chars().next().unwrap_or_default();
        assert_eq!(top[before], char_of(BoxCharacters::TOP_RIGHT));
        assert_eq!(top[gap], char_of(SPACE));
        assert_eq!(top[after], char_of(BoxCharacters::TOP_LEFT));
        assert_eq!(middle[gap], char_of(SPACE));
        assert_eq!(edge[gap], char_of(BoxCharacters::RULE));
        assert_eq!(edge[before], char_of(BoxCharacters::BOTTOM_TEE));
        assert_eq!(edge[after], char_of(BoxCharacters::BOTTOM_TEE));
    }

    /// A row with gaps no wider than its room shows every tab; one cell narrower, it hides a tab rather than cutting
    /// one: each gap counted with the edge of the box it opens.
    #[test]
    fn a_row_of_tabs_with_gaps_shows_every_tab_only_where_it_fits_whole() {
        let grouped = |name: &str| TabName { starts_group: true, ..TabName::plain(name) };
        let names = [TabName::plain("First"), grouped("Second"), grouped("Third")];
        let edges = TabEdges::of(&names);
        assert_eq!(visible_tabs(&names, 0, edges.row_width()).0.len(), names.len());
        // The row's last edge stands one cell inside its width.
        let last_edge = edges.right.last().copied().unwrap_or_default();
        let narrower = visible_tabs(&names, 0, last_edge).0;
        assert!(narrower.iter().any(|tab| tab.name == marks::MSG_TABS_HIDDEN_AFTER));
    }
}
