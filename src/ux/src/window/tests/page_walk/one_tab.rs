// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A tab of the page asked for alone, by its name or as the page's first: the same as it is among all of the page's.

use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_tab::PageTab;

use crate::testing::UiDescriptionReader;

/// What is wrong with each tab of the page shown, asked for alone.
pub(super) fn faults(reader: &UiDescriptionReader) -> Vec<String> {
    let scope = reader.window().session.document.scope();
    let Some(object) = reader.window().page_address().page_object(scope) else {
        return Vec::new();
    };
    let page = Page::of(&object);
    let tabs = page.tabs(&object, scope);
    let is_other = |tab: &PageTab, alone: Option<PageTab>| {
        alone.is_none_or(|alone| format!("{alone:?}") != format!("{tab:?}"))
    };
    let mut faults = Vec::new();
    for tab in &tabs {
        let name = Some(tab.name);
        if page.shown_tab(&object, scope, name) != name {
            faults.push(format!("{} is not a name of the page's tabs", tab.name.label()));
        }
        if is_other(tab, page.tab(&object, scope, name)) {
            faults.push(format!("{} is another tab where it is asked for alone", tab.name.label()));
        }
    }
    if tabs.first().is_some_and(|first| is_other(first, page.tab(&object, scope, None))) {
        faults.push("the first tab is another where it is asked for alone".to_string());
    }
    faults
}
