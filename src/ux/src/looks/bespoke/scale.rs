// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A scale's page: the scale's page as the model declares it, then its notes, what uses it, and its notes on a keyboard.

use llamatron_document::Document;
use llamatron_drawing::scale_keyboard::scale_remarks;
use llamatron_model::addresses::ScaleRef;
use llamatron_model::pages::page_object::PageObject;

use crate::description::details::UiDetailsDescription;
use crate::description::sidebar::UiModeId;
use crate::looks::bespoke::{character_grid, UiBespokePage};
use crate::looks::details::describe_sourced_page;
use crate::looks::pages::object_page;
use crate::window::page_trail::UiPageVisit;

pub(super) const PAGE: UiBespokePage = UiBespokePage { mode: UiModeId::Scales, describe };

fn describe(document: &Document, name: &str, _: &UiPageVisit) -> Option<UiDetailsDescription> {
    let page = object_page(&PageObject::Scale(ScaleRef { name: name.to_string() }), document)?;
    let mut described = describe_sourced_page(page, None, document)?;
    described.grid = Some(character_grid(&scale_remarks(document.setlist(), name)));
    Some(described)
}
