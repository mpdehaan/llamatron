// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A draw's page, AD to HD, each its own, on one screen: the draw's settings as the model declares them, then the row
//! of its slots, edited there.

use llamatron_document::Document;
use llamatron_model::pages::sidebar_modes::SidebarMode;

use crate::description::details::UiDetailsDescription;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::looks::own_editor::edited_row;
use crate::looks::pages::UiShownVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: SidebarMode::Draws, describe };

fn describe(
    document: &Document,
    _: &str,
    page: &UiSourcedPage,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let mut described = describe_sourced_page(page, None, document)?;
    let slots = shown.visit.address.edited_setting()?;
    described.grid = Some(edited_row(document, &slots, shown, described.next_target())?);
    Some(described)
}
