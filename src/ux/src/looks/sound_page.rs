// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's Instrument side drawn from the open set: the instrument's tabs as the model gives them, a kit's voice the
//! cursor was last on chosen, under the track's sides.

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::Document;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::pages::sound_tabs::instrument_tabs;
use llamatron_strings::text::window::MSG_WINDOW_INSTRUMENT_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiDetailsDescription, UiPageColor, UiPageStripe};
use crate::looks::details::{describe_sourced_page, UiSides, UiSourcedPage};
use crate::looks::track_page::TRACK_SIDES;

/// A track's Instrument side on the tab of a name, else on its first, a kit's voice of a number from 1 chosen; None
/// where the song has no such track.
pub fn describe_instrument_side(
    document: &Document,
    track: TrackId,
    tab: Option<TabName>,
    kit_voice: usize,
) -> Option<UiDetailsDescription> {
    let key = InstrumentOwner { song: document.current_song_name(), track }.key();
    let tabs = instrument_tabs(document.scope(), &key, kit_voice)?;
    let name = document.song().track_name(track);
    let caption = named(MSG_WINDOW_INSTRUMENT_CAPTION, &[(fill::NAME, name.into())]);
    let page = UiSourcedPage {
        stripe: UiPageStripe { color: UiPageColor::Instruments, caption },
        sides: Some(UiSides { names: TRACK_SIDES, chosen: 1 }),
        tabs,
    };
    describe_sourced_page(page, tab, document)
}
