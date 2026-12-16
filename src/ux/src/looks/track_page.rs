// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's page drawn from the open set, on either of its sides: the Track side's own tabs, then the generators built
//! into it after a gap, then the generators it lists.

use std::sync::Arc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::addresses::{GeneratorOwner, TrackRef};
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::scene::generators_tab;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_session::document::Document;
use llamatron_strings::text::window::MSG_WINDOW_TRACK_CAPTION;
use llamatron_strings::{fill, labels, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::looks::details::{
    describe_sourced_page, UiHeadFields, UiSides, UiSourcedPage, UiSourcedTab,
};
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
    let title = visit.tab.as_deref();
    let held = TrackRef { id: track };
    let kind = held.track_in(document.song())?.get(&TRACK_TYPE);
    let (shown, name) = (document.song().track_name(track), document.song().track_own_name(track));
    let mut tabs: Vec<UiSourcedTab> = Track::placed()
        .into_iter()
        .map(|placed| UiSourcedTab {
            placed,
            rows: Arc::new(held),
            is_on: None,
            is_group_start: false,
        })
        .collect();
    for (place, kind) in kind.built_in_kinds().into_iter().enumerate() {
        let holder = GeneratorOwner::Track(held);
        let address = GeneratorAddress::BuiltIn { holder, kind };
        let Some(placed) = address.shown_tab(document.scope()) else { continue };
        let is_on = Some(address.is_enabled(document.scope()));
        tabs.push(UiSourcedTab {
            placed,
            rows: Arc::new(address),
            is_on,
            is_group_start: place == 0,
        });
    }
    tabs.push(UiSourcedTab {
        placed: generators_tab(),
        rows: Arc::new(held),
        is_on: None,
        is_group_start: false,
    });
    if let Some(first) = tabs.first_mut() {
        first.is_group_start = true;
    }
    let caption = named(MSG_WINDOW_TRACK_CAPTION, &[(fill::NAME, shown.into())]);
    let page = UiSourcedPage {
        stripe: UiPageStripe { color: UiPageColor::Arrange, caption },
        sides: Some(UiSides { titles: TRACK_SIDES, chosen: 0 }),
        tabs,
        head: Some(UiHeadFields::name(&name)),
    };
    let title = title.filter(|title| *title != labels::MSG_TRACK_SIDE);
    let is_on_track_side =
        title.is_none_or(|title| page.tabs.iter().any(|tab| tab.placed.label == title));
    if is_on_track_side {
        describe_sourced_page(page, title, document)
    } else {
        describe_instrument_side(document, track, title, visit.kit_voice)
    }
}
