// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's page drawn from the open set, on either of its sides: the Track side as the model declares the track's
//! page, or the Instrument side.

use llamatron_document::Document;
use llamatron_model::addresses::{GeneratorOwner, TrackRef};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::pages::page_object::PageObject;
use llamatron_strings::labels;

use crate::description::details::UiDetailsDescription;
use crate::looks::details::{describe_sourced_page, UiSides};
use crate::looks::pages::object_page;
use crate::looks::sound_page::describe_instrument_side;
use crate::window::page_trail::UiPageVisit;

/// The sides of a track's page, the Track side first.
pub const TRACK_SIDES: &[&str] = &[labels::MSG_TRACK_SIDE, labels::MSG_INSTRUMENT_SIDE];

/// A track's page on the tab or side of its visit's title, else on its Track side's first tab; None where the song has
/// no such track.
pub fn describe_track_page(
    document: &Document,
    track: TrackId,
    visit: &UiPageVisit,
) -> Option<UiDetailsDescription> {
    let held = TrackRef { id: track };
    held.track_in(document.song())?;
    let object = PageObject::Holder(GeneratorOwner::Track(held));
    let sides = UiSides { titles: TRACK_SIDES, chosen: 0 };
    let page = object_page(&object, Some(sides), document)?;
    let title = visit.tab.as_deref().filter(|title| *title != labels::MSG_TRACK_SIDE);
    let is_on_track_side = title.is_none_or(|title| page.tabs.iter().any(|tab| tab.label == title));
    if is_on_track_side {
        describe_sourced_page(page, title, document)
    } else {
        describe_instrument_side(document, track, title, visit.kit_voice)
    }
}
