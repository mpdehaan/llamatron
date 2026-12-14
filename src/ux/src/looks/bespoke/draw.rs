// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A draw's page, AD to HD, each its own, on two tabs: Settings, the draw's settings as fields, and Values, the strip of
//! its slots.

use llamatron_core::editing::described::SettingsTab;
use llamatron_model::file::constants::file_format::DRAW_NAMES;
use llamatron_model::objects::song::Draw;
use llamatron_session::document::addresses::DrawRef;
use llamatron_session::document::Document;
use llamatron_session::drawing::slot_strip::SlotStrip;
use llamatron_strings::labels::MSG_SETTINGS_TAB;
use llamatron_strings::text::window::{MSG_WINDOW_DRAW_CAPTION, MSG_WINDOW_DRAW_VALUES_TAB};
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::description::grid::UiCharacterGrid;
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::{character_grid, UiBespokePage};
use crate::looks::details::{describe_layout_page, UiLayoutPage};
use crate::window::page_trail::UiPageVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: UiModeId::Draws, describe };

/// The place of the Values tab among the page's tabs, after Settings.
const VALUES_TAB: usize = 1;

fn describe(document: &Document, name: &str, visit: &UiPageVisit) -> Option<UiDetailsDescription> {
    if !DRAW_NAMES.contains(&name) {
        return None;
    }
    let settings = SettingsTab {
        label: MSG_SETTINGS_TAB,
        top: Vec::new(),
        columns: vec![(None, Draw::shown_settings())],
    };
    let values =
        SettingsTab { label: MSG_WINDOW_DRAW_VALUES_TAB, top: Vec::new(), columns: Vec::new() };
    let tabs = vec![settings, values];
    let chosen = tabs.iter().position(|tab| Some(tab.label) == visit.tab.as_deref());
    let caption = named(MSG_WINDOW_DRAW_CAPTION, &[(fill::NAME, name.into())]);
    let page = UiLayoutPage {
        address: &DrawRef { name: name.to_string() },
        stripe: UiPageStripe { color: UiPageColor::Draws, caption },
        tabs,
        chosen: chosen.unwrap_or_default(),
        name: None,
    };
    let mut described = describe_layout_page(&page, document);
    if page.chosen == VALUES_TAB {
        described.grid = Some(slots_grid(document, name));
    }
    Some(described)
}

/// The strip of a draw's slots, each its value or blank.
fn slots_grid(document: &Document, name: &str) -> UiCharacterGrid {
    let values: Vec<String> = document
        .song()
        .draw(name)
        .slots()
        .into_iter()
        .map(|value| value.map(|number| number.to_string()).unwrap_or_default())
        .collect();
    let strip = SlotStrip {
        values: &values,
        first: 0,
        count: values.len().max(1),
        cursor: None,
        lit: None,
        has_cursor: false,
    };
    character_grid(&strip.lines())
}
