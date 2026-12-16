// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A draw's page, AD to HD, each its own, on one screen: the draw's settings as fields, then the strip of its slots.

use llamatron_core::editing::described::SettingsTab;
use llamatron_drawing::slot_strip::SlotStrip;
use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::DrawRef;
use llamatron_model::file::constants::file_format::DRAW_NAMES;
use llamatron_model::objects::song::Draw;
use llamatron_model::pages::page_tab::PageTab;
use llamatron_session::document::Document;
use llamatron_strings::text::window::MSG_WINDOW_DRAW_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::{character_grid, UiBespokePage};
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::window::page_trail::UiPageVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: UiModeId::Draws, describe };

/// The label of the one tab a draw's page places its settings on, which shows no row of tabs.
const NO_TAB: &str = "";

fn describe(document: &Document, name: &str, _: &UiPageVisit) -> Option<UiDetailsDescription> {
    if !DRAW_NAMES.contains(&name) {
        return None;
    }
    let settings = SettingsTab {
        label: NO_TAB,
        top: Vec::new(),
        columns: vec![(None, Draw::shown_settings())],
    };
    let caption = named(MSG_WINDOW_DRAW_CAPTION, &[(fill::NAME, name.into())]);
    let page = UiSourcedPage {
        stripe: UiPageStripe { color: UiPageColor::Draws, caption },
        sides: None,
        tabs: vec![PageTab::from_placed(settings, &DrawRef { name: name.to_string() }.shared())],
        head: None,
    };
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
    let mut described = describe_sourced_page(page, None, document)?;
    described.grid = Some(character_grid(&strip.lines()));
    Some(described)
}
