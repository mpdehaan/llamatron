// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tab bar: a row of tabs, the chosen one bold, or reversed where the cursor is on the row, open into the box under it;
//! as many tabs as fit around the chosen one, marked where more lie either side.

use llamatron_strings::marks;

use crate::ui::drawing::{padded, Style, SPACE};
use crate::ui::text::{cell_width, Text};
use crate::widgets::boxes::{ArmLine, Arms, Weight};
use crate::widgets::panels::frame::{Edge, Frame, BOX_SIDES};
use crate::widgets::panels::tab_box::Tab;
use crate::widgets::panels::tab_box::{inner_width, INSET};

/// The line of the tabs' names in the tab row.
pub(crate) const NAME_LINE: usize = 1;

/// A row of tabs: the tabs, the chosen one, and whether the cursor is on the row.
#[derive(Clone, Copy)]
pub struct TabBar<'a> {
    pub tabs: &'a [Tab],
    pub chosen: usize,
    pub here: bool,
}

/// A row of tabs over a box of a width holding lines, the chosen tab open into the box.
pub fn boxed_tabs(bar: TabBar<'_>, width: usize, lines: &[Text]) -> Vec<Text> {
    let inner = inner_width(width);
    let frame = Frame::of(Weight::Light);
    let mut result = tab_row(bar, width);
    for line in lines {
        let mut boxed = Text::plain(&format!("{}{INSET}", frame.bar()));
        let shown = line.slice_cells(inner);
        let used = shown.cell_len();
        boxed.append_text(&shown);
        boxed.append(
            &format!("{}{INSET}{}", SPACE.repeat(inner - used), frame.bar()),
            Style::PLAIN,
        );
        result.push(boxed);
    }
    result.push(Text::plain(&frame.edge(Edge::Bottom, width - BOX_SIDES)));
    result
}

fn tab_row(bar: TabBar<'_>, width: usize) -> Vec<Text> {
    let TabBar { tabs, chosen, here } = bar;
    let (names, shown_chosen) = tabs_shown(tabs, chosen, width);
    let widths: Vec<usize> = names
        .iter()
        .map(|(name, _)| cell_width(&padded(name)))
        .collect();
    let frame = Frame::of(Weight::Light);
    let tops = frame.rule(Edge::Top, &widths);
    let mut middle = Text::plain(frame.bar());
    for (place, (name, dim)) in names.iter().enumerate() {
        let mut style = Style::PLAIN.to_string();
        if place == shown_chosen {
            style = if here { Style::REVERSE } else { Style::BOLD }.to_string();
        }
        if *dim {
            style = format!("{style} {}", Style::DIM).trim().to_string();
        }
        middle.append(&padded(name), &style);
        middle.append(frame.bar(), Style::PLAIN);
    }
    vec![
        Text::plain(&tops),
        middle,
        Text::plain(&top_edge(&widths, shown_chosen, width)),
    ]
}

/// The row under the tabs, which is the box's top edge: the tabs' sides reach up into it, the box's sides down, and it
/// runs from side to side but under the chosen tab, which is open into the box.
fn top_edge(widths: &[usize], chosen: usize, width: usize) -> String {
    let mut edges = vec![0];
    for each in widths {
        edges.push(edges[edges.len() - 1] + each + 1);
    }
    let right_edge = edges[edges.len() - 1];
    let last = width.max(right_edge + 1) - 1;
    let mut line = ArmLine::new(last + 1);
    line.run(0, edges[chosen], Weight::Light);
    line.run(edges[chosen + 1], last, Weight::Light);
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

fn tabs_shown(tabs: &[Tab], chosen: usize, width: usize) -> (Vec<(String, bool)>, usize) {
    let names: Vec<(String, bool)> = tabs
        .iter()
        .map(|tab| (tab.shown_name(), tab.is_dim()))
        .collect();
    let row_width = |first: usize, last: usize| {
        let mut total = 1 + names[first..=last]
            .iter()
            .map(|(name, _)| cell_width(&padded(name)) + 1)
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
        let mut grown = false;
        if last + 1 < names.len() && row_width(first, last + 1) <= width {
            last += 1;
            grown = true;
        }
        if first > 0 && row_width(first - 1, last) <= width {
            first -= 1;
            grown = true;
        }
        if !grown {
            break;
        }
    }
    let mut shown: Vec<(String, bool)> = names[first..=last].to_vec();
    let mut shown_chosen = chosen - first;
    if first > 0 {
        shown.insert(0, (marks::MSG_TABS_HIDDEN_BEFORE.to_string(), false));
        shown_chosen += 1;
    }
    if last + 1 < names.len() {
        shown.push((marks::MSG_TABS_HIDDEN_AFTER.to_string(), false));
    }
    (shown, shown_chosen)
}
