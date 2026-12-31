// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scale's page: the scale's page as the model declares it, then its notes, what uses it, and its notes on a keyboard.

use llamatron_document::Document;
use llamatron_drawing::scale_keyboard::scale_drawing;
use llamatron_model::pages::page_kind;
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::details::UiDetailsDescription;
use crate::description::drawing::UiDrawing;
use crate::looks::bespoke::pattern::drawing_room;
use crate::looks::bespoke::UiBespokePage;
use crate::looks::details::{describe_sourced_page, UiSourcedPage};
use crate::looks::pages::UiShownVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { kind: &page_kind::SCALE, describe };

fn describe(
    document: &Document,
    page: &UiSourcedPage,
    shown: &UiShownVisit,
) -> Option<UiDetailsDescription> {
    let PageAddress::Item { name, .. } = &shown.visit.address else { return None };
    let mut described = describe_sourced_page(page, None, document)?;
    let width = drawing_room(shown.room).width;
    described.grid = Some(UiDrawing::new(None, scale_drawing(document.setlist(), name, width)));
    Some(described)
}
