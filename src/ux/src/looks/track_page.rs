// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's page drawn from the open set, on either of its sides: the Track side as the model declares the track's
//! page, or the Instrument side, the instrument's tabs as the model gives them, a kit's voice the cursor was last on
//! chosen.

use llamatron_document::Document;
use llamatron_model::addresses::{GeneratorOwner, TrackRef};
use llamatron_model::constants::tabs::{INSTRUMENT_SIDE, TRACK_SIDE};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::pages::page::Page;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::sound_tabs::instrument_tabs;
use llamatron_session::navigation::trail::PageVisit;

use crate::description::details::UiDetailsDescription;
use crate::looks::details::{describe_sourced_page, UiSides, UiSourcedPage};
use crate::looks::page_colors::stripe_of;
use crate::looks::pages::object_page;

/// A track's page on the tab or side its visit names, else on its Track side's first tab; None where the song has no
/// such track.
pub fn describe_track_page(
    document: &Document,
    track: TrackId,
    visit: &PageVisit,
) -> Option<UiDetailsDescription> {
    let object = PageObject::Holder(GeneratorOwner::Track(TrackRef { id: track }));
    let page = object_page(&object, document)?;
    let name = visit.tab.filter(|name| *name != TRACK_SIDE);
    let is_on_track_side = name.is_none_or(|name| page.tabs.iter().any(|tab| tab.name == name));
    if is_on_track_side {
        return describe_sourced_page(page, name, document);
    }
    let scope = document.scope();
    let key = InstrumentOwner { song: document.current_song_name(), track }.key();
    let stripe = stripe_of(Page::of(&object).stripe(Some(INSTRUMENT_SIDE)), &object, scope)?;
    let sides = page.sides.map(|sides| UiSides { chosen: INSTRUMENT_SIDE, ..sides });
    let tabs = instrument_tabs(scope, &key, visit.kit_voice)?;
    describe_sourced_page(UiSourcedPage { stripe, sides, tabs }, name, document)
}
