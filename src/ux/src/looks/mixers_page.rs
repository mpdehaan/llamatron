// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mixers page as the model declares it, which each of the sidebar's Mixers rows opens on its mixer's tab: a tab a
//! mixer, its settings above its effect blocks.

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_model::pages::lists::mixer_tab_named;
use llamatron_model::pages::sidebar_modes::SidebarMode;

use crate::description::details::UiDetailsDescription;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::looks::pages::UiShownVisit;

/// The Mixers page, which each of the sidebar's Mixers rows opens on its mixer's tab.
pub const MIXERS_PAGE: UiBespokePage =
    UiBespokePage { mode: SidebarMode::Mixers, describe: describe_mixers_page };

/// The Mixers page on the tab its visit names, else on the mixer of the sidebar's row of a name, else on its first.
fn describe_mixers_page(
    document: &Document,
    row: &str,
    page: &UiSourcedPage,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let tab = shown.visit.tab;
    let is_tab = |name: &TabName| page.tabs.iter().any(|tab| tab.name == *name);
    let shown = tab.filter(is_tab).or_else(|| mixer_tab_named(row));
    describe_sourced_page(page, shown, document)
}
