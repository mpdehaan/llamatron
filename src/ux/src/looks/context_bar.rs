// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The places of the line over the page, described from the things that the session says belong to the page shown.

use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_kind::ContextPlace;
use llamatron_session::navigation::open_pages::{ContextCell, OpenPages};

use crate::description::context_bar::UiContextCell;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The buttons of the line that show, from the left, each with a target that goes by its place in the order of the kinds.
pub fn describe_places(open_pages: &OpenPages, scope: ReadScope<'_>) -> Vec<UiContextCell> {
    let cells = open_pages.context_cells(scope);
    let at_place = |(target, place): (u32, ContextPlace)| {
        let cell = cells.iter().find(|cell| cell.place == place)?;
        describe_cell(cell, UiTargetId(target), scope)
    };
    (UiTargetRange::ContextBar.first()..).zip(ContextPlace::ALL).filter_map(at_place).collect()
}

/// The button that names a thing; none for a thing with no name.
fn describe_cell(
    cell: &ContextCell,
    target: UiTargetId,
    scope: ReadScope<'_>,
) -> Option<UiContextCell> {
    let kind = Page::of(&cell.object).kind()?;
    Some(UiContextCell {
        target,
        icon: kind.icon,
        kind: kind.word.to_string(),
        name: cell.object.name_over_page(scope)?,
        is_shown: cell.is_shown,
    })
}

/// The thing whose cell a target is; none for another target.
pub fn cell_of(
    open_pages: &OpenPages,
    scope: ReadScope<'_>,
    target: UiTargetId,
) -> Option<ContextCell> {
    let place = *ContextPlace::ALL.get(UiTargetRange::ContextBar.place_of(target)?)?;
    open_pages.context_cells(scope).into_iter().find(|cell| cell.place == place)
}
