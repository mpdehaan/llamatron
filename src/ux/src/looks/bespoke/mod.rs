// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages of the sidebar's rows that are drawings, under their fields where they have any, each worked out from the
//! open set by the crate that draws its picture, a module each, registered by one line: a scale's keyboard, a draw's
//! slots and a pattern's views.

mod clip_patterns;
mod draw;
pub mod pattern;
mod roll_sources;
mod scale;

use llamatron_document::Document;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_session::navigation::open_pages::PageVisit;
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::details::UiDetailsDescription;
use crate::looks::details::UiSourcedPage;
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

/// The bespoke page a visit shows, with the name of the row, or of the pattern chosen on a clip's page, that it draws;
/// none for a visit no such page draws.
pub fn bespoke_page(
    visit: &PageVisit,
    scope: ReadScope<'_>,
) -> Option<(&'static UiBespokePage, String)> {
    let (mode, name) = match (visit.shown_pattern(scope), &visit.address) {
        (Some(pattern), _) => (SidebarMode::Patterns, pattern),
        (None, PageAddress::Item { mode, name }) => (*mode, name.clone()),
        _ => return None,
    };
    let page = BESPOKE_PAGES.iter().find(|page| page.mode == mode)?;
    Some((page, name))
}

#[cfg(test)]
mod tests;
