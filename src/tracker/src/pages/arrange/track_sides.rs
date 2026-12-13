// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The two sides of a track's page: the track's own settings, and its instrument.

use llamatron_model::objects::instrument_owner::InstrumentOwner;

use crate::fields::field_page::{FieldPage, FieldPageContent, PageSides};
use crate::page_core::app::TrackSide;
use crate::page_core::page::Page;
use crate::pages::arrange::track_editor::TrackEditor;
use crate::pages::set::instrument::InstrumentEditor;
use crate::prelude::*;

/// Where the cursor starts on a side that opens.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SideCursor {
    OnSides,
    InSide,
}

/// The row of two with a side open, or None for a track that is gone.
pub(crate) fn track_sides(app: &App, track: &str, open: TrackSide) -> Option<PageSides> {
    app.session.document.song().track(track)?;
    let open = match open {
        TrackSide::Track => 0,
        TrackSide::Instrument => 1,
    };
    Some(PageSides { names: [labels::MSG_TRACK_SIDE, labels::MSG_INSTRUMENT_SIDE], open })
}

/// A track's page on a side.
pub(crate) fn track_page(
    app: &App,
    track: &str,
    side: TrackSide,
    cursor: SideCursor,
) -> Box<dyn Page> {
    if side == TrackSide::Instrument {
        let held = InstrumentOwner { song: app.session.document.current_song_name(), track };
        return on_side(InstrumentEditor { name: held.key() }, cursor);
    }
    on_side(TrackEditor { name: track.to_string() }, cursor)
}

fn on_side<F: FieldPageContent>(form: F, cursor: SideCursor) -> Box<dyn Page> {
    match cursor {
        SideCursor::OnSides => Box::new(FieldPage::on_its_sides(form)),
        SideCursor::InSide => Box::new(FieldPage::new(form)),
    }
}

/// Open a side of a track's page in place of the other, and remember it for the next track opened.
pub(crate) fn open_side(app: &mut App, track: &str, side: TrackSide, cursor: SideCursor) {
    app.view.track_side = side;
    let page = track_page(app, track, side, cursor);
    app.replace_page(page);
}
