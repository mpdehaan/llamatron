// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pages the window draws from the open set itself, by their addresses: an object's page as the model declares it,
//! in its group.

use llamatron_document::Document;
use llamatron_drawing::pattern::PatternScroll;
use llamatron_model::addresses::GeneratorOwner;
use llamatron_model::commands::availability::{Availability, CommandContext, Fact};
use llamatron_model::commands::command::Command;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_session::chord_page::FlyoutRow;
use llamatron_session::navigation::open_pages::PageVisit;

use crate::description::button_bar::{grouped_buttons, UiBarButton};
use crate::description::details::UiDetailsDescription;
use crate::looks::bespoke::bespoke_page;
use crate::looks::chord::describe_chord;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::looks::own_editor::{describe_own_editor, show_cursor_step};
use crate::window::input::UiGlassRoom;

/// A page open as the window shows it: the session's visit, the room the glass has for a drawing, as the page measured
/// it, how far a pattern's drawing is scrolled, the Borrow scale fly-out open over a chord's lists, and the seed that the
/// random parts of a scene's notes are worked out with.
#[derive(Clone, PartialEq)]
pub struct UiShownVisit {
    pub visit: PageVisit,
    pub room: Option<UiGlassRoom>,
    pub scroll: PatternScroll,
    pub scale_flyout: Option<FlyoutRow>,
    pub seed: i64,
}

/// The page a visit shows as the open set shows it, of the one object its address names: the drawing of a sidebar's row
/// or of a clip's pattern where it has one, such as a draw's settings over its slots; else a setting's own editor where
/// that is the page's body; else the page on the tab it names, else the one it opens on; none on Arrange, the stress
/// table, and a page of something the set does not have.
pub fn describe_live_page(
    document: &Document,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let visit = &shown.visit;
    let scope = document.scope();
    let object = visit.address.page_object(scope)?;
    let bespoke = bespoke_page(visit, &object, scope);
    if let (None, Some(edited)) = (&bespoke, visit.address.edited_setting()) {
        return describe_own_editor(document, &object, &edited, shown);
    }
    let page = object_page(&object, document)?;
    let tab = visit.shown_tab(scope);
    match (bespoke, &object) {
        (Some(bespoke), _) => (bespoke.describe)(document, &page, shown),
        (None, PageObject::Chord(chord)) => describe_chord(document, chord, (&page, shown)),
        (None, _) => {
            let mut details = describe_sourced_page(&page, tab, document)?;
            show_cursor_step(&mut details, document, visit.editor_step);
            Some(details)
        }
    }
}

/// The page a visit shows as it is under each other choice of the setting that chooses its tab's columns, such as a mode;
/// none for a tab without one.
pub fn describe_other_choices(
    document: &Document,
    shown: &UiShownVisit,
) -> Vec<UiDetailsDescription> {
    let scope = document.scope();
    let object = shown.visit.address.page_object(scope);
    let Some(mut page) = object.and_then(|object| object_page(&object, document)) else {
        return Vec::new();
    };
    let name = shown.visit.shown_tab(scope);
    let index = page.shown_index(name);
    let Some(tab) = page.tabs.get_mut(index) else { return Vec::new() };
    let mut described = Vec::new();
    for choice in std::mem::take(&mut tab.other_choices) {
        page.tabs[index] = choice;
        described.extend(describe_sourced_page(&page, name, document));
    }
    described
}

/// An object's page as the model declares it; None for an object the set does not have.
pub fn object_page(object: &PageObject, document: &Document) -> Option<UiSourcedPage> {
    let scope = document.scope();
    let is_there = object.exists(scope);
    let page = Page::of(object);
    is_there.then(|| UiSourcedPage {
        tabs: page.tabs(object, scope),
        tab_row_buttons: tab_row_buttons(object, document),
        bars: page.bars(),
        panel_height: page.panel_height(),
    })
}

/// The buttons of an object's page that open windows and turn things on, those that the object has, enabled until the
/// window gives each its availability where the person is.
fn tab_row_buttons(object: &PageObject, document: &Document) -> Vec<UiBarButton> {
    let page = Page::of(object);
    let Some(bar) = page.tab_row_buttons() else { return Vec::new() };
    let scope = document.scope();
    let instrument = object.own_instrument(scope);
    let facts = [
        (Fact::OnTrackPage, matches!(object, PageObject::Holder(GeneratorOwner::Track(_)))),
        (Fact::HasOwnSound, instrument.is_some()),
        (Fact::SaysWords, instrument.is_some_and(Instrument::says_words)),
    ];
    let context = CommandContext::of(facts).with_tab_windows(page.tab_windows(object, scope));
    let is_offered = |id: &Command| id.availability(&context) != Availability::Hidden;
    let button =
        |id| Some(id).filter(is_offered).map(|id| UiBarButton::of(id, Availability::Enabled));
    grouped_buttons(*bar, button)
}
