// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws a row of tabs on top of a box.

use llamatron_strings::marks;

use crate::screen::drawing::{padded, Style, SPACE};
use crate::screen::text::{cell_width, Text};
use crate::widgets::boxes::{ArmLine, Arms, Weight};
use crate::widgets::panels::frame::{Edge, Frame, BOX_SIDES};

pub(crate) const NAME_LINE: usize = 1;

pub(crate) const INSET: &str = SPACE;

pub fn inner_width(width: usize) -> usize {
    width.saturating_sub(BOX_SIDES + INSET.len() * BOX_SIDES)
}

#[derive(Clone, Debug)]
pub struct TabName {
    pub name: String,
    pub dim: bool,
}

impl TabName {
    pub fn plain(name: &str) -> TabName {
        TabName {
            name: name.to_string(),
            dim: false,
        }
    }
}

#[derive(Clone, Copy)]
pub struct TabBar<'a> {
    pub tabs: &'a [TabName],
    pub chosen: usize,
    pub has_cursor: bool,
}

pub fn boxed_tabs(bar: TabBar<'_>, width: usize, lines: &[Text]) -> Vec<Text> {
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
            Style::PLAIN,
        );
        result.push(boxed);
    }
    result.push(Text::plain(&frame.edge(Edge::Bottom, width - BOX_SIDES)));
    result
}

fn tab_row(bar: TabBar<'_>, width: usize) -> Vec<Text> {
    let TabBar {
        tabs,
        chosen,
        has_cursor,
    } = bar;
    let (names, chosen_index) = visible_tabs(tabs, chosen, width);
    let widths: Vec<usize> = names
        .iter()
        .map(|tab| cell_width(&padded(&tab.name)))
        .collect();
    let frame = Frame::new(Weight::Light);
    let tops = frame.rule(Edge::Top, &widths);
    let mut middle = Text::plain(frame.bar());
    for (index, tab) in names.iter().enumerate() {
        let mut style = Style::PLAIN.to_string();
        if index == chosen_index {
            style = if has_cursor {
                Style::REVERSE
            } else {
                Style::BOLD
            }
            .to_string();
        }
        if tab.dim {
            style = format!("{style} {}", Style::DIM).trim().to_string();
        }
        middle.append(&padded(&tab.name), &style);
        middle.append(frame.bar(), Style::PLAIN);
    }
    vec![
        Text::plain(&tops),
        middle,
        Text::plain(&top_edge(&widths, chosen_index, width)),
    ]
}

fn top_edge(widths: &[usize], chosen: usize, width: usize) -> String {
    let mut edges = vec![0];
    for each in widths {
        edges.push(edges[edges.len() - 1] + each + 1);
    }
    let right_edge = edges[edges.len() - 1];
    let last = width.max(right_edge + 1) - 1;
    let mut line = ArmLine::new(last + 1);
    line.add_run(0, edges[chosen], Weight::Light);
    line.add_run(edges[chosen + 1], last, Weight::Light);
    let up = Arms {
        up: Weight::Light,
        ..Arms::default()
    };
    for column in &edges {
        line.add(*column, up);
    }
    let down = Arms {
        down: Weight::Light,
        ..Arms::default()
    };
    line.add(0, down);
    line.add(width - 1, down);
    line.drawn()
}

fn visible_tabs(names: &[TabName], chosen: usize, width: usize) -> (Vec<TabName>, usize) {
    let row_width = |first: usize, last: usize| {
        let mut total = 1 + names[first..=last]
            .iter()
            .map(|tab| cell_width(&padded(&tab.name)) + 1)
            .sum::<usize>();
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
