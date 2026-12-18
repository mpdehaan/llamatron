// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A draw's page, AD to HD, each its own, on one screen: the draw's page as the model declares it, then the strip of its
//! slots.

use llamatron_document::Document;
use llamatron_drawing::slot_strip::slot_strip;
use llamatron_model::pages::sidebar_modes::SidebarMode;

use crate::description::details::UiDetailsDescription;
use crate::description::drawing::UiDrawing;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::looks::pages::UiShownVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: SidebarMode::Draws, describe };

fn describe(
    document: &Document,
    name: &str,
    page: &UiSourcedPage,
    _: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let values: Vec<String> = document
        .song()
        .draw(name)
        .slots()
        .into_iter()
        .map(|value| value.map(|number| number.to_string()).unwrap_or_default())
        .collect();
    let mut described = describe_sourced_page(page, None, document)?;
    described.grid = Some(UiDrawing { target: None, drawing: slot_strip(&values) });
    Some(described)
}
