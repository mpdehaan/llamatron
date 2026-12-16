// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A draw's page, AD to HD, each its own, on one screen: the draw's page as the model declares it, then the strip of its
//! slots.

use llamatron_document::Document;
use llamatron_drawing::slot_strip::SlotStrip;
use llamatron_model::addresses::DrawRef;
use llamatron_model::pages::page_object::PageObject;

use crate::description::details::UiDetailsDescription;
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::{character_grid, UiBespokePage};
use crate::looks::details::describe_sourced_page;
use crate::looks::pages::object_page;
use crate::window::page_trail::UiPageVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: UiModeId::Draws, describe };

fn describe(document: &Document, name: &str, _: &UiPageVisit) -> Option<UiDetailsDescription> {
    let page = object_page(&PageObject::Draw(DrawRef { name: name.to_string() }), document)?;
    let values: Vec<String> = document
        .song()
        .draw(name)
        .slots()
        .into_iter()
        .map(|value| value.map(|number| number.to_string()).unwrap_or_default())
        .collect();
    let strip = SlotStrip {
        values: &values,
        first: 0,
        count: values.len().max(1),
        cursor: None,
        lit: None,
        has_cursor: false,
    };
    let mut described = describe_sourced_page(page, None, document)?;
    described.grid = Some(character_grid(&strip.lines()));
    Some(described)
}
