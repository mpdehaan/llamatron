// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the window draws from the open set itself, by their addresses: an object's page as the model declares it,
//! in its group.

use llamatron_document::Document;
use llamatron_drawing::pattern::PatternScroll;
use llamatron_model::commands::pending_items::PendingItem;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::page_tab::{PageListKind, PageTab, TabItem};
use llamatron_session::carried_row::CarriedRow;
use llamatron_session::navigation::trail::PageVisit;

use crate::description::details::{page_color, UiDetailsDescription};
use crate::looks::bespoke::bespoke_page;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::looks::own_editor::describe_own_editor;
use crate::window::input::UiGlassRoom;

/// A page open as the window shows it: the session's visit, the room the glass has for a drawing, as the page measured
/// it, and how far a pattern's drawing is scrolled.
#[derive(Clone, PartialEq)]
pub struct UiShownVisit {
    pub visit: PageVisit,
    pub room: Option<UiGlassRoom>,
    pub scroll: PatternScroll,
}

/// The page a visit shows as the open set shows it, of the one object its address names: the drawing of a sidebar's row
/// where it has one, such as a draw's settings over its slots; else a setting's own editor where that is the page's
/// body; else the page on the tab it names, else its first, a row of its list picked up drawn where the keys took it;
/// none on Arrange, the stress table, and a page of something the set does not have.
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
    let mut page = object_page(&object, document, visit)?;
    if let Some(carried) = visit.carried_row {
        place_carried_row(&mut page.tabs, carried, visit.movable_items(document.scope()).first());
    }
    match bespoke {
        Some((bespoke, name)) => (bespoke.describe)(document, name, &page, shown),
        None => describe_sourced_page(&page, visit.tab, document),
    }
}

/// A row picked up put where it is carried, among a clip's patterns or, from the first that moves, a tab's items.
fn place_carried_row(tabs: &mut [PageTab], carried: CarriedRow, first: Option<&PendingItem>) {
    for tab in tabs {
        if let Some(list) = tab.list.as_mut().filter(|list| list.kind == PageListKind::ClipPatterns)
        {
            carried.move_in(&mut list.rows);
        }
        let Some(items) = &mut tab.items else { continue };
        let is_first = |item: &TabItem| first.is_some_and(|first| first.item == item.id);
        if let Some(at) = items.items.iter().position(is_first) {
            carried.move_in(&mut items.items[at..]);
        }
    }
}

/// An object's page as the model declares it, in its group, an instrument's as its page's choices stand; None for an
/// object the set does not hold.
pub fn object_page(
    object: &PageObject,
    document: &Document,
    visit: &PageVisit,
) -> Option<UiSourcedPage> {
    let scope = document.scope();
    if !object.exists(scope) {
        return None;
    }
    let tabs = Page::of(object).tabs(object, scope, &visit.preset_choice());
    let chosen_items = visit.chosen_items().to_vec();
    Some(UiSourcedPage { color: page_color(object), tabs, chosen_items })
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::addresses::addressed::SettingRows as _;
    use llamatron_model::addresses::generator_address::GeneratorAddress;
    use llamatron_model::fields::shown_rows::shown_row;
    use llamatron_model::objects::generators::constants::generators;
    use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
    use llamatron_model::objects::generators::ENABLED;
    use llamatron_model::pages::page::PageGroup;
    use llamatron_model::pages::sidebar_modes::SidebarMode;
    use llamatron_session::navigation::page_address::PageAddress;
    use llamatron_strings::labels;

    use super::*;

    /// Every kind of named generator opens from its sidebar row on a page of its own: its name above its kind's tab,
    /// each field as the generator's own rows show it, its tab marked on or off as it plays.
    #[test]
    fn a_named_generator_of_every_kind_shows_its_name_above_its_rows() {
        let mut document = empty_set();
        for entry in GENERATOR_REGISTRY {
            let name = format!("{} one", entry.name);
            let added =
                document.change_whole_set(|scope, _| scope.setlist.add_generator(entry, &name));
            added.expect("a generator is added");
            let address = PageAddress::Item { mode: SidebarMode::Generators, name: name.clone() };
            let page = describe_live_page(&document, &shown(address))
                .unwrap_or_else(|| panic!("{} opens", entry.name));
            let fields: Vec<_> = page.fields().collect();
            assert_eq!(fields[0].label, labels::MSG_NAME_LABEL, "{}", entry.name);
            assert_eq!(fields[0].value_text, name);
            let generator = GeneratorAddress::Named { section: entry.section, name: name.clone() };
            let enabled = generator.row(document.scope(), ENABLED.id()).expect("an Enabled row");
            let shown = shown_row(&enabled, document.setlist());
            assert_eq!(fields[1].value_text, shown.text, "{}", entry.name);
            let tab = page.chosen_tab().expect("a tab");
            assert_eq!(tab.is_on, Some(generator.is_enabled(document.scope())), "{}", entry.name);
            assert_eq!(page.color, PageGroup::Generators);
        }
        let missing =
            PageAddress::Item { mode: SidebarMode::Generators, name: generators::ARPS.into() };
        assert!(describe_live_page(&document, &shown(missing)).is_none());
    }

    /// A page's visit shown before the page has measured its glass, nothing scrolled.
    fn shown(address: PageAddress) -> UiShownVisit {
        let visit = PageVisit::from_address(address);
        UiShownVisit { visit, room: None, scroll: PatternScroll::default() }
    }
}
