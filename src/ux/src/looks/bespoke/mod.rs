// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the sidebar's rows open. Those that are drawings, under their fields where they have any, each worked out
//! from the open set by the drawing code the text UI shares, a module each, registered by one line: a scale's keyboard,
//! a draw's slots and a pattern's views; and those that are fields alone, the Mixers page, registered beside them.

mod draw;
pub mod pattern;
mod scale;

use llamatron_document::Document;
use llamatron_drawing::style::Style;
use llamatron_drawing::text::Text;
use llamatron_drawing::{Styles, SPACE};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::text::marks::MSG_BLOCKED_CELL;

use crate::description::details::{UiDetailsDescription, UiPageStripe};
use crate::description::grid::{UiCharacterGrid, UiGridMark, UiGridSpan};
use crate::looks::details::UiSourcedPage;
use crate::looks::mixers_page::MIXERS_PAGE;
use crate::looks::pages::UiShownVisit;

/// A page drawn as the terminal draws it: the sidebar's mode whose rows open it, and its description from the open set
/// by the row's name and the page of the row's object as the model declares it, as its visit shows it; none where the
/// set has nothing by that name.
pub struct UiBespokePage {
    pub mode: SidebarMode,
    pub describe: fn(&Document, &str, UiSourcedPage, &UiShownVisit) -> Option<UiDetailsDescription>,
}

/// Every bespoke page, a line each.
static BESPOKE_PAGES: [UiBespokePage; 3] = [scale::PAGE, draw::PAGE, pattern::PAGE];

/// The pages of the sidebar's rows that are fields alone, with no drawing, a line each: the Mixers page.
static FIELD_PAGES: [UiBespokePage; 1] = [MIXERS_PAGE];

/// The bespoke page an address of a sidebar's row opens, with the row's name; none for an address no such page draws.
pub fn bespoke_page(address: &PageAddress) -> Option<(&'static UiBespokePage, &str)> {
    let PageAddress::Item { mode, name } = address else {
        return None;
    };
    let page = BESPOKE_PAGES.iter().chain(&FIELD_PAGES).find(|page| page.mode == *mode)?;
    Some((page, name))
}

/// Drawn lines as the glass shows them, a character a cell, each line's trailing blanks left out but those its cursor
/// covers or fills; the cells drawn reversed, the drawing's cursor; those drawn in the read head's color, lit; a cell
/// the drawing marks blocked, its mark left out, blocked; one drawn in the inherited style, inherited; and text drawn
/// dim, dim.
pub fn character_grid(lines: &[Text]) -> UiCharacterGrid {
    let read_head = Style::parse(Styles::READ_HEAD);
    let dim = Style::parse(Styles::DIM);
    let inherited = Style::parse(Styles::INHERITED);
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
            } else if segment.style == inherited {
                Some(UiGridMark::Inherited)
            } else if segment.style == dim && !segment.text.trim().is_empty() {
                Some(UiGridMark::Dim)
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
    UiDetailsDescription { grid: Some(grid), ..UiDetailsDescription::new(stripe) }
}

#[cfg(test)]
mod tests;
