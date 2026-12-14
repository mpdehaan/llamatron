// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mixers page drawn from the open set, which each of the sidebar's Mixers rows opens on its mixer's tab: a tab a
//! mixer, its settings above its effect blocks, as plain fields until the effect blocks are drawn as boxes.

use llamatron_session::document::sound_tabs::mixer_pages;
use llamatron_session::document::Document;
use llamatron_strings::text::labels::PageName;

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{describe_shown_page, UiShownPage, UiShownTab};
use crate::looks::sound_page::{shown_columns, shown_rows, tallest_lines};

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
    let pages = mixer_pages(document);
    let mut tabs: Vec<_> = pages.iter().map(|page| page.mixer_tab(document)).collect();
    let place = |label: &str| tabs.iter().position(|tab| tab.label == label);
    let chosen = title.and_then(place).or_else(|| place(name)).unwrap_or(0);
    let titles =
        tabs.iter().map(|tab| UiShownTab { title: tab.label.clone(), is_group_start: false });
    let titles = titles.collect();
    let page = pages.get(chosen)?;
    let tab_lines = tallest_lines(&tabs);
    let tab = tabs.swap_remove(chosen);
    let shown = UiShownPage {
        stripe: UiPageStripe {
            color: UiPageColor::Mixers,
            caption: PageName::MIXERS.to_uppercase(),
        },
        sides: None,
        tabs: titles,
        chosen,
        top: shown_rows(document, page, &tab.top, None),
        columns: shown_columns(document, page, &tab.columns, None),
        table: None,
        tab_lines,
    };
    Some(describe_shown_page(shown, document))
}
