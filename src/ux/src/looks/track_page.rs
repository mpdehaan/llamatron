// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's page drawn from the open set, on either of its sides: the Track side's own tabs, then the generators built
//! into it after a gap, then the generators it lists.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::scene::chains_tab;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TRACK_TYPE;
use llamatron_session::document::addresses::{GeneratorOwner, TrackRef};
use llamatron_session::document::generator_address::GeneratorAddress;
use llamatron_session::document::Document;
use llamatron_strings::text::window::MSG_WINDOW_TRACK_CAPTION;
use llamatron_strings::{fill, labels, named};

use crate::captured_pages::page_capture::UiPageFile;
use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::looks::details::{describe_sourced_page, UiSides, UiSourcedPage, UiSourcedTab};
use crate::window::page_address::UiPageAddress;

/// The sides of a track's page, the Track side first.
const SIDES: &[&str] = &[labels::MSG_TRACK_SIDE, labels::MSG_INSTRUMENT_SIDE];

/// A track's page on the tab or side of a title, else on its Track side's first tab; None where the song has no such
/// track.
pub fn describe_track_page(
    document: &Document,
    track: &str,
    title: Option<&str>,
) -> Option<UiDetailsDescription> {
    let held = TrackRef::named(track);
    let kind = held.track_in(document.song())?.get(&TRACK_TYPE);
    let mut tabs: Vec<UiSourcedTab<'_>> = Track::placed()
        .into_iter()
        .map(|placed| UiSourcedTab {
            placed,
            rows: Box::new(held.clone()),
            is_on: None,
            is_group_start: false,
        })
        .collect();
    for (place, kind) in kind.built_in_kinds().into_iter().enumerate() {
        let holder = GeneratorOwner::Track(held.clone());
        let address = GeneratorAddress::BuiltIn { holder, kind };
        let Some(placed) = address.shown_tab(document) else { continue };
        let is_on = Some(address.is_enabled(document));
        tabs.push(UiSourcedTab {
            placed,
            rows: Box::new(address),
            is_on,
            is_group_start: place == 0,
        });
    }
    tabs.push(UiSourcedTab {
        placed: chains_tab(),
        rows: Box::new(held),
        is_on: None,
        is_group_start: false,
    });
    if let Some(first) = tabs.first_mut() {
        first.is_group_start = true;
    }
    let caption = named(MSG_WINDOW_TRACK_CAPTION, &[(fill::NAME, track.into())]);
    let page = UiSourcedPage {
        stripe: UiPageStripe { color: UiPageColor::Arrange, caption },
        sides: Some(UiSides { titles: SIDES, chosen: 0 }),
        tabs,
        name: Some(track.to_string()),
    };
    let title = title.filter(|title| *title != labels::MSG_TRACK_SIDE);
    let is_on_track_side =
        title.is_none_or(|title| page.tabs.iter().any(|tab| tab.placed.label == title));
    if is_on_track_side {
        describe_sourced_page(page, title, document)
    } else {
        captured_instrument_side(track, title)
    }
}

/// The Instrument side as the text UI's capture shows it, on the tab of a title, else on its first: a stand-in until
/// the side is drawn from the set.
fn captured_instrument_side(track: &str, title: Option<&str>) -> Option<UiDetailsDescription> {
    let file = UiPageFile::of(&UiPageAddress::Track { track: track.to_string() })?;
    let is_on_side = |tab: &&UiDetailsDescription| {
        tab.sides.iter().any(|side| side.is_chosen && side.title == labels::MSG_INSTRUMENT_SIDE)
    };
    let mut on_side = file.tabs.iter().filter(is_on_side);
    let first = on_side.clone().next();
    let titled = on_side.find(|tab| tab.chosen_tab().map(|tab| tab.title.as_str()) == title);
    titled.or(first).cloned()
}
