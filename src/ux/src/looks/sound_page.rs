// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's Instrument side drawn from the open set: the instrument's tabs as the model gives them, a kit's voice the
//! cursor was last on chosen.

use llamatron_document::Document;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::instrument::owner::InstrumentOwner;
use llamatron_model::pages::sound_tabs::instrument_tabs;
use llamatron_strings::text::window::MSG_WINDOW_INSTRUMENT_CAPTION;
use llamatron_strings::{fill, named};

use crate::description::details::{UiPageColor, UiPageStripe};
use crate::looks::details::UiSourcedPage;

/// A track's Instrument side under its stripe, with no sides of its own, a kit's voice of a number from 1 chosen; None
/// where the song has no such track.
pub fn instrument_side(
    document: &Document,
    track: TrackId,
    kit_voice: usize,
) -> Option<UiSourcedPage> {
    let key = InstrumentOwner { song: document.current_song_name(), track }.key();
    let tabs = instrument_tabs(document.scope(), &key, kit_voice)?;
    let name = document.song().track_name(track);
    let caption = named(MSG_WINDOW_INSTRUMENT_CAPTION, &[(fill::NAME, name.into())]);
    let stripe = UiPageStripe { color: UiPageColor::Instruments, caption };
    Some(UiSourcedPage { stripe, sides: None, tabs })
}
