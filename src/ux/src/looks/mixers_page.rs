// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mixers page drawn from the open set, which each of the sidebar's Mixers rows opens on its mixer's tab: a tab a
//! mixer, its settings above its effect blocks.

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_model::pages::lists::mixer_tab_named;
use llamatron_model::pages::sound_tabs::mixer_tabs;

use crate::description::details::{UiDetailsDescription, UiPageStripe};
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::looks::page_colors::page_color;

/// The Mixers page, which each of the sidebar's Mixers rows opens on its mixer's tab.
pub const MIXERS_PAGE: UiBespokePage = UiBespokePage {
    mode: UiModeId::Mixers,
    describe: |document, name, visit| describe_mixers_page(document, name, visit.tab),
};

/// The Mixers page on the tab of a name, else on the mixer of the sidebar's row of a name, else on its first.
pub fn describe_mixers_page(
    document: &Document,
    row: &str,
    tab: Option<TabName>,
) -> Option<UiDetailsDescription> {
    let tabs = mixer_tabs(document.scope());
    let is_tab = |name: &TabName| tabs.iter().any(|tab| tab.name == *name);
    let shown = tab.filter(is_tab).or_else(|| mixer_tab_named(row));
    let mode = UiModeId::Mixers.mode();
    let stripe = UiPageStripe { color: page_color(mode.group), caption: mode.title.to_uppercase() };
    let page = UiSourcedPage { stripe, sides: None, tabs };
    describe_sourced_page(page, shown, document)
}
