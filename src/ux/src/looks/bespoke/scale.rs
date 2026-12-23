// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scale's page: the scale's page as the model declares it, then its notes, what uses it, and its notes on a keyboard.

use llamatron_document::Document;
use llamatron_drawing::scale_keyboard::scale_remarks;
use llamatron_model::pages::sidebar_modes::SidebarMode;

use crate::description::details::UiDetailsDescription;
use crate::description::drawing::UiDrawing;
use crate::looks::bespoke::pattern::drawing_room;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::looks::pages::UiShownVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: SidebarMode::Scales, describe };

fn describe(
    document: &Document,
    name: &str,
    page: &UiSourcedPage,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let mut described = describe_sourced_page(page, None, document)?;
    let width = drawing_room(shown.room).width;
    described.grid = Some(UiDrawing::from_lines(&scale_remarks(document.setlist(), name, width)));
    Some(described)
}
