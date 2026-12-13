// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages that are drawings, under their fields where they have any, each worked out from the open set by the drawing
//! code the text UI shares, a module each, registered by one line: a groove's cells, a scale's keyboard and a draw's
//! slots.

mod draw;
mod groove;
mod scale;

use llamatron_session::document::Document;
use llamatron_session::drawing::text::Text;

use crate::description::details::{UiDetailsDescription, UiPageStripe, UiTabBoxMeasure};
use crate::description::grid::UiCharacterGrid;
use crate::description::sidebar::UiModeId;
use crate::window::page_address::UiPageAddress;

/// A page drawn as the terminal draws it: the sidebar's mode whose rows open it, and its description from the open set
/// by the row's name; none where the set has nothing by that name.
pub struct UiBespokePage {
    pub mode: UiModeId,
    pub describe: fn(&Document, &str) -> Option<UiDetailsDescription>,
}

/// Every bespoke page, a line each.
pub const BESPOKE_PAGES: [UiBespokePage; 3] = [groove::PAGE, scale::PAGE, draw::PAGE];

/// The bespoke page at an address, from the open set; none for an address no bespoke page draws.
pub fn describe_bespoke(
    document: &Document,
    address: &UiPageAddress,
) -> Option<UiDetailsDescription> {
    let UiPageAddress::Item { mode, name } = address else {
        return None;
    };
    let page = BESPOKE_PAGES.iter().find(|page| page.mode == *mode)?;
    (page.describe)(document, name)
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
        view_switch: None,
        buttons: Vec::new(),
    }
}

#[cfg(test)]
mod tests;
