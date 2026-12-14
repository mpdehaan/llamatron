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
use llamatron_session::drawing::text::Text;

use crate::description::details::{UiDetailsDescription, UiPageStripe, UiTabBoxMeasure};
use crate::description::grid::UiCharacterGrid;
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

/// Drawn lines as the glass shows them, a character a cell, each line's trailing blanks left out.
pub fn character_grid(lines: &[Text]) -> UiCharacterGrid {
    UiCharacterGrid { lines: lines.iter().map(|line| line.text().trim_end().to_string()).collect() }
}

/// A page of a stripe and a drawing alone.
pub fn drawn_page(stripe: UiPageStripe, grid: UiCharacterGrid) -> UiDetailsDescription {
    UiDetailsDescription {
        stripe,
        list: None,
        grid: Some(grid),
        sections: Vec::new(),
        sides: Vec::new(),
        tabs: Vec::new(),
        tab_box: UiTabBoxMeasure { rows: 0 },
        groups: Vec::new(),
        cursor: None,
        buttons: Vec::new(),
        button_cursor: None,
        table: None,
    }
}

#[cfg(test)]
mod tests;
