// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the window draws from the open set itself, by their addresses: an object's page as the model declares it,
//! under its stripe.

use llamatron_document::Document;
use llamatron_drawing::pattern::PatternScroll;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::trail::PageVisit;

use crate::description::details::{UiDetailsDescription, UiPageStripe};
use crate::looks::bespoke::bespoke_page;
use crate::looks::details::{describe_sourced_page, UiSides, UiSourcedPage};
use crate::looks::own_editor::describe_own_editor;
use crate::looks::track_page::describe_track_page;
use crate::window::input::UiGlassRoom;

/// A page open as the window shows it: the session's visit, the room the glass has for a drawing, as the page measured
/// it, the step of the pattern shown that sounds, and how far a pattern's drawing is scrolled.
#[derive(Clone, PartialEq)]
pub struct UiShownVisit {
    pub visit: PageVisit,
    pub room: Option<UiGlassRoom>,
    pub sounding: Option<usize>,
    pub scroll: PatternScroll,
}

/// The page a visit shows as the open set shows it, of the one object its address names: a setting's own editor where
/// that is the page's body, else a track's page, else the drawing of a sidebar's row where it has one, else the page on
/// the tab it names, else its first; None on Arrange, the stress table, and a page of something the set does not hold.
pub fn describe_live_page(
    document: &Document,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let visit = &shown.visit;
    let object = visit.address.page_object(document.scope())?;
    if let Some(edited) = visit.address.edited_setting() {
        return describe_own_editor(document, &object, &edited, shown);
    }
    let page = object_page(&object, document)?;
    if matches!(visit.address, PageAddress::Track { .. }) {
        return describe_track_page(document, &object, page, visit);
    }
    match bespoke_page(&visit.address) {
        Some((bespoke, name)) => (bespoke.describe)(document, name, page, shown),
        None => describe_sourced_page(page, visit.tab, document),
    }
}

/// An object's page as the model declares it, under its stripe, on its first side where it has sides; None for an
/// object the set does not hold.
pub fn object_page(object: &PageObject, document: &Document) -> Option<UiSourcedPage> {
    let scope = document.scope();
    if !object.exists(scope) {
        return None;
    }
    let page = Page::of(object);
    let first = page.sides().first().map(|side| side.name);
    let sides = first.map(|chosen| UiSides { sides: page.sides(), chosen });
    let stripe = UiPageStripe::of(object, first, scope)?;
    Some(UiSourcedPage { stripe, sides, tabs: page.tabs(object, scope) })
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
            assert_eq!(page.stripe.color, PageGroup::Generators);
        }
        let missing =
            PageAddress::Item { mode: SidebarMode::Generators, name: generators::ARPS.into() };
        assert!(describe_live_page(&document, &shown(missing)).is_none());
    }

    /// A page's visit shown before the page has measured its glass, nothing sounding, nothing scrolled.
    fn shown(address: PageAddress) -> UiShownVisit {
        let visit = PageVisit::from_address(address);
        UiShownVisit { visit, room: None, sounding: None, scroll: PatternScroll::default() }
    }
}
