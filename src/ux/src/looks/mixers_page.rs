// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mixers page drawn from the open set, which each of the sidebar's Mixers rows opens on its mixer's tab: a tab a
//! mixer, its settings above its effect blocks.

use llamatron_model::pages::sound_tabs::mixer_tabs;
use llamatron_session::document::Document;
use llamatron_strings::text::labels::PageName;

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};

/// The Mixers page, which each of the sidebar's Mixers rows opens on its mixer's tab.
pub const MIXERS_PAGE: UiBespokePage = UiBespokePage {
    mode: UiModeId::Mixers,
    describe: |document, name, visit| describe_mixers_page(document, name, visit.tab.as_deref()),
};

/// The Mixers page on the tab of a title, else on the mixer of a name, else on its first.
pub fn describe_mixers_page(
    document: &Document,
    name: &str,
    title: Option<&str>,
) -> Option<UiDetailsDescription> {
    let tabs = mixer_tabs(document.scope());
    let is_tab = |title: &&str| tabs.iter().any(|tab| tab.label == *title);
    let title = title.filter(is_tab).unwrap_or(name);
    let stripe =
        UiPageStripe { color: UiPageColor::Mixers, caption: PageName::MIXERS.to_uppercase() };
    let page = UiSourcedPage { stripe, sides: None, tabs, head: None };
    describe_sourced_page(page, Some(title), document)
}
