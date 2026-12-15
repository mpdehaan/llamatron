// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scale's page: its name above the settings its page shows, then its notes, what uses it, and its notes on a
//! keyboard.

use llamatron_core::editing::described::SettingsTab;
use llamatron_model::objects::scale::NamedScale;
use llamatron_session::document::addresses::ScaleRef;
use llamatron_session::document::Document;
use llamatron_session::drawing::scale_keyboard::scale_remarks;
use llamatron_strings::text::window::MSG_WINDOW_SCALE_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::{character_grid, UiBespokePage};
use crate::looks::details::{describe_layout_page, UiHeadFields, UiLayoutPage};
use crate::window::page_trail::UiPageVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: UiModeId::Scales, describe };

/// The label of the one tab a scale's page places its settings on, which shows no row of tabs.
const NO_TAB: &str = "";

fn describe(document: &Document, name: &str, _: &UiPageVisit) -> Option<UiDetailsDescription> {
    let setlist = document.setlist();
    setlist.named_scale(name)?;
    let caption = named(MSG_WINDOW_SCALE_CAPTION, &[(fill::NAME, name.into())]);
    let settings = SettingsTab {
        label: NO_TAB,
        top: Vec::new(),
        columns: vec![(None, NamedScale::shown_settings())],
    };
    let page = UiLayoutPage {
        address: &ScaleRef { name: name.to_string() },
        stripe: UiPageStripe { color: UiPageColor::Scales, caption },
        tabs: vec![settings],
        chosen: 0,
        head: Some(UiHeadFields::name(name)),
    };
    let mut described = describe_layout_page(&page, document);
    described.grid = Some(character_grid(&scale_remarks(setlist, name)));
    Some(described)
}
