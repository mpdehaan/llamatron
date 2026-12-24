// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the sidebar's rows open. Those that are drawings, under their fields where they have any, each worked out
//! from the open set by the drawing code the text UI shares, a module each, registered by one line: a scale's keyboard,
//! a draw's slots and a pattern's views; and those that are fields alone, the Mixers page, registered beside them.

mod draw;
pub mod pattern;
mod roll_sources;
mod scale;

use llamatron_document::Document;
use llamatron_model::pages::page::PageGroup;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::details::UiDetailsDescription;
use crate::description::drawing::UiDrawing;
use crate::looks::details::UiSourcedPage;
use crate::looks::mixers_page::MIXERS_PAGE;
use crate::looks::pages::UiShownVisit;

/// A page drawn as the terminal draws it: the sidebar's mode whose rows open it, and its description from the open set
/// by the row's name and the page of the row's object as the model declares it, as its visit shows it; none where the
/// set has nothing by that name.
pub struct UiBespokePage {
    pub mode: SidebarMode,
    pub describe:
        fn(&Document, &str, &UiSourcedPage, &UiShownVisit) -> Option<UiDetailsDescription>,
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

/// A page of a group and a drawing alone.
pub fn drawn_page(color: PageGroup, grid: UiDrawing) -> UiDetailsDescription {
    UiDetailsDescription { grid: Some(grid), ..UiDetailsDescription::new(color) }
}

#[cfg(test)]
mod tests;
