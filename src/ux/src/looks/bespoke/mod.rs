// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the sidebar's rows open. Those that are drawings, under their fields where they have any, each worked out
//! from the open set by the drawing code the text UI shares, a module each, registered by one line: a groove's cells, a
//! scale's keyboard, a draw's slots and a pattern's views; and those that are fields alone, the Mixers page and a
//! generator's, registered beside them.

mod draw;
mod groove;
pub mod pattern;
mod scale;

use llamatron_session::document::Document;
use llamatron_session::drawing::style::Style;
use llamatron_session::drawing::text::Text;
use llamatron_session::drawing::{Styles, SPACE};
use llamatron_strings::text::marks::MSG_BLOCKED_CELL;

use crate::description::details::{UiDetailsDescription, UiPageStripe, UiTabBoxMeasure};
use crate::description::grid::{UiCharacterGrid, UiGridMark, UiGridSpan};
use crate::description::sidebar::UiModeId;
use crate::looks::generator_page::GENERATOR_PAGE;
use crate::looks::mixers_page::MIXERS_PAGE;
use crate::window::page_address::UiPageAddress;
use crate::window::page_trail::UiPageVisit;

/// A page drawn as the terminal draws it: the sidebar's mode whose rows open it, and its description from the open set
/// by the row's name, as its visit shows it; none where the set has nothing by that name.
pub struct UiBespokePage {
    pub mode: UiModeId,
    pub describe: fn(&Document, &str, &UiPageVisit) -> Option<UiDetailsDescription>,
}

/// Every bespoke page, a line each.
pub const BESPOKE_PAGES: [UiBespokePage; 4] =
    [groove::PAGE, scale::PAGE, draw::PAGE, pattern::PAGE];

/// The pages of the sidebar's rows that are fields alone, with no drawing, a line each: the Mixers page and a
/// generator's.
pub const FIELD_PAGES: [UiBespokePage; 2] = [MIXERS_PAGE, GENERATOR_PAGE];

/// The page a visit to a row of the sidebar shows, from the open set; none for an address no such page draws.
pub fn describe_bespoke(document: &Document, visit: &UiPageVisit) -> Option<UiDetailsDescription> {
    let UiPageAddress::Item { mode, name } = &visit.address else {
        return None;
    };
    let page = BESPOKE_PAGES.iter().chain(&FIELD_PAGES).find(|page| page.mode == *mode)?;
    (page.describe)(document, name, visit)
}

/// Drawn lines as the glass shows them, a character a cell, each line's trailing blanks left out but those its cursor
/// covers or fills; the cells drawn reversed, the drawing's cursor; those drawn in the read head's color, lit; and a
/// cell the tracker draws blocked, its mark left out, blocked.
pub fn character_grid(lines: &[Text]) -> UiCharacterGrid {
    let read_head = Style::parse(Styles::READ_HEAD);
    let dim = Style::parse(Styles::DIM);
    let mut grid = UiCharacterGrid { lines: Vec::new(), target: None, marks: Vec::new() };
    for (line, text) in (0..).zip(lines) {
        let mut column = 0;
        let mut shown = String::new();
        for segment in text.segments() {
            let width = segment.text.chars().count() as u32;
            let is_reversed = segment.style.is_on(Styles::REVERSE);
            let is_blocked =
                (is_reversed || segment.style == dim) && segment.text.trim() == MSG_BLOCKED_CELL;
            let mark = if is_reversed {
                Some(UiGridMark::Cursor)
            } else if is_blocked {
                Some(UiGridMark::Blocked)
            } else {
                (segment.style == read_head).then_some(UiGridMark::Lit)
            };
            grid.marks.extend(mark.map(|mark| UiGridSpan { line, column, width, mark }));
            let drawn = if is_blocked { SPACE.repeat(width as usize) } else { segment.text };
            shown.push_str(&drawn);
            column += width;
        }
        let filled = grid.marked(UiGridMark::Cursor).chain(grid.marked(UiGridMark::Blocked));
        let filled_end = filled
            .filter(|span| span.line == line)
            .map(|span| (span.column + span.width) as usize)
            .max()
            .unwrap_or(0);
        let kept = shown.trim_end().chars().count().max(filled_end);
        grid.lines.push(shown.chars().take(kept).collect());
    }
    grid
}

/// A page of a stripe and a drawing alone.
pub fn drawn_page(stripe: UiPageStripe, grid: UiCharacterGrid) -> UiDetailsDescription {
    UiDetailsDescription {
        stripe,
        list: None,
        grid: Some(grid),
        sections: Vec::new(),
        closing: None,
        sides: Vec::new(),
        tabs: Vec::new(),
        tab_box: UiTabBoxMeasure { rows: 0 },
        groups: Vec::new(),
        cursor: None,
        buttons: Vec::new(),
        button_cursor: None,
        table: None,
        legend: Vec::new(),
    }
}

#[cfg(test)]
mod tests;
