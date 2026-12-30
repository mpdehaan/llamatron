// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the window draws from the open set itself, by their addresses: an object's page as the model declares it,
//! in its group.

use llamatron_document::Document;
use llamatron_drawing::pattern::PatternScroll;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::page_tab::PageTab;
use llamatron_session::carried_row::CarriedRow;
use llamatron_session::chord_page::FlyoutRow;
use llamatron_session::navigation::open_pages::PageVisit;

use crate::description::details::UiDetailsDescription;
use crate::looks::bespoke::bespoke_page;
use crate::looks::chord::describe_chord;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::looks::own_editor::describe_own_editor;
use crate::window::input::UiGlassRoom;

/// A page open as the window shows it: the session's visit, the room the glass has for a drawing, as the page measured
/// it, how far a pattern's drawing is scrolled, and the Borrow scale fly-out open over a chord's lists.
#[derive(Clone, PartialEq)]
pub struct UiShownVisit {
    pub visit: PageVisit,
    pub room: Option<UiGlassRoom>,
    pub scroll: PatternScroll,
    pub scale_flyout: Option<FlyoutRow>,
}

/// The page a visit shows as the open set shows it, of the one object its address names: the drawing of a sidebar's row
/// where it has one, such as a draw's settings over its slots; else a setting's own editor where that is the page's
/// body; else the page on the tab it names, else the one it opens on, a row of its list picked up drawn where the keys
/// took it; none on Arrange, the stress table, and a page of something the set does not have.
pub fn describe_live_page(
    document: &Document,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let visit = &shown.visit;
    let object = visit.address.page_object(document.scope())?;
    let bespoke = bespoke_page(&visit.address);
    if let (None, Some(edited)) = (&bespoke, visit.address.edited_setting()) {
        return describe_own_editor(document, &object, &edited, shown);
    }
    let mut page = object_page(&object, document)?;
    if let Some(carried) = visit.carried_row {
        place_carried_row(&mut page.tabs, carried);
    }
    let tab = visit.shown_tab(document.scope());
    match (bespoke, &object) {
        (Some((bespoke, name)), _) => (bespoke.describe)(document, name, &page, shown),
        (None, PageObject::Chord(chord)) => describe_chord(document, chord, (&page, shown)),
        (None, _) => describe_sourced_page(&page, tab, document),
    }
}

/// A row picked up put where it is carried, among a clip's patterns.
fn place_carried_row(tabs: &mut [PageTab], carried: CarriedRow) {
    for list in tabs.iter_mut().filter_map(|tab| tab.list.as_mut()) {
        carried.move_in(&mut list.rows);
    }
}

/// An object's page as the model declares it; None for an object the set does not have.
pub fn object_page(object: &PageObject, document: &Document) -> Option<UiSourcedPage> {
    let scope = document.scope();
    let is_there = object.exists(scope);
    let page = Page::of(object);
    is_there.then(|| UiSourcedPage { tabs: page.tabs(object, scope), bars: page.bars() })
}
