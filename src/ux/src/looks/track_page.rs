// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's page drawn from the open set, on either of its sides: the Track side as the model declares the track's
//! page, or the Instrument side, the instrument's tabs as the model gives them, a kit's voice the cursor was last on
//! chosen.

use llamatron_document::Document;
use llamatron_model::addresses::{GeneratorOwner, TrackRef};
use llamatron_model::constants::tabs::{INSTRUMENT_SIDE, TRACK_SIDE};
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::shows_instrument_side;
use llamatron_model::pages::sound_tabs::instrument_tabs;
use llamatron_session::navigation::trail::PageVisit;

use crate::description::details::{UiDetailsDescription, UiPageStripe};
use crate::looks::details::{describe_sourced_page, UiSides, UiSourcedPage};

/// A track's page, of its object and as the model declares it, on the tab or side its visit names, else on its Track
/// side's first tab; None for another object.
pub fn describe_track_page(
    document: &Document,
    object: &PageObject,
    page: UiSourcedPage,
    visit: &PageVisit,
) -> Option<UiDetailsDescription> {
    let PageObject::Holder(GeneratorOwner::Track(TrackRef { id: track })) = *object else {
        return None;
    };
    let name = visit.tab.filter(|name| *name != TRACK_SIDE);
    let scope = document.scope();
    if !shows_instrument_side(track, visit.tab, scope) {
        return describe_sourced_page(page, name, document);
    }
    let key = InstrumentOwner { song: document.current_song_name(), track }.key();
    let stripe = UiPageStripe::of(object, Some(INSTRUMENT_SIDE), scope)?;
    let sides = page.sides.map(|sides| UiSides { chosen: INSTRUMENT_SIDE, ..sides });
    let tabs = instrument_tabs(scope, &key, visit.kit_voice)?;
    describe_sourced_page(UiSourcedPage { stripe, sides, tabs }, name, document)
}
