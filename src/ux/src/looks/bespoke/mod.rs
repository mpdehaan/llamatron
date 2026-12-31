// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages that are drawings, under their fields where they have any, each worked out from the open set by the crate
//! that draws its picture, a module each, registered by one line.

mod clip_patterns;
mod draw;
pub mod pattern;
mod roll_sources;
mod scale;
mod scene;

use llamatron_document::Document;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_kind::{self, PageKind};
use llamatron_model::pages::page_object::PageObject;
use llamatron_session::navigation::open_pages::PageVisit;
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::details::UiDetailsDescription;
use crate::looks::details::UiSourcedPage;
use crate::looks::pages::UiShownVisit;

/// A page that is a drawing: the kind of thing it shows, and its description from the open set and the page as the model
/// declares it, as its visit shows it; none where the set does not have the thing.
pub struct UiBespokePage {
    pub kind: &'static PageKind,
    pub describe: fn(&Document, &UiSourcedPage, &UiShownVisit) -> Option<UiDetailsDescription>,
}

/// Every bespoke page, a line each.
static BESPOKE_PAGES: [UiBespokePage; 4] = [scale::PAGE, draw::PAGE, pattern::PAGE, scene::PAGE];

/// The bespoke page that a visit of an object's page shows, a pattern's on a clip's page too; none for a visit no such
/// page draws, and for a setting's own editor, which the kind of the setting draws.
pub fn bespoke_page(
    visit: &PageVisit,
    object: &PageObject,
    scope: ReadScope<'_>,
) -> Option<&'static UiBespokePage> {
    let kind = match (visit.shown_pattern(scope), &visit.address) {
        (Some(_), _) => &page_kind::PATTERN,
        (None, PageAddress::OwnEditor(_)) => return None,
        (None, _) => Page::of(object).kind()?,
    };
    BESPOKE_PAGES.iter().find(|page| page.kind == kind)
}

#[cfg(test)]
mod tests;
