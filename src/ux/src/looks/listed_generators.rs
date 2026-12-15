// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The More Generators tab of a track's, a scene's and a clip's page: the generators it lists, each by its
//! kind and name, and the row that adds one last, where the text UI shows a field that opens its list page.

use llamatron_model::addresses::GeneratorOwner;
use llamatron_model::objects::generators::registry::listed_generator;
use llamatron_session::document::Document;
use llamatron_strings::labels;

use crate::description::details::UiDetailsDescription;
use crate::description::list::UiListDescription;

/// The page's More Generators tab, where it shows it, as the list of what its holder lists in place of its field.
pub fn list_generators(
    page: &mut UiDetailsDescription,
    document: &Document,
    holder: &GeneratorOwner,
) {
    if page.chosen_tab().is_none_or(|tab| tab.title != labels::MSG_USER_TAB) {
        return;
    }
    page.groups.clear();
    let setlist = document.setlist();
    let names = holder
        .listed(document.scope())
        .iter()
        .map(|name| listed_generator(setlist, name))
        .collect();
    let first = u32::try_from(page.places().len() + 1).unwrap_or(u32::MAX);
    page.list = Some(UiListDescription::adding(labels::MSG_GENERATORS_FIELD_LABEL, names, first));
}
