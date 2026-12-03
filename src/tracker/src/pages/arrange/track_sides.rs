// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The two sides of a track's page: the track's own settings, and the instrument the track holds.

use llamatron_model::objects::instrument_keys::HoldingTrack;
use llamatron_strings::labels;

use crate::fields::field_page::{FieldPage, Form, Sides};
use crate::page_core::app::{App, TrackSide};
use crate::page_core::page::Page;
use crate::pages::arrange::track_editor::TrackEditor;
use crate::pages::set::instrument::InstrumentEditor;

/// Where the cursor starts on a side that opens.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SideCursor {
    OnSides,
    InSide,
}

/// The row of two with a side open, or None for a track that holds no instrument.
pub fn track_sides(app: &App, track: &str, open: TrackSide) -> Option<Sides> {
    let held = app.document.song().track(track)?;
    held.own_instrument()?;
    let open = match open {
        TrackSide::Track => 0,
        TrackSide::Instrument => 1,
    };
    Some(Sides {
        names: [labels::MSG_TRACK_SIDE, labels::MSG_INSTRUMENT_SIDE],
        open,
    })
}

/// A track's page on a side, or on its own settings where the track holds no instrument.
pub fn track_page(app: &App, track: &str, side: TrackSide, cursor: SideCursor) -> Box<dyn Page> {
    if side == TrackSide::Instrument && track_sides(app, track, side).is_some() {
        let held = HoldingTrack {
            song: app.document.current_song_name(),
            track,
        };
        return on_side(InstrumentEditor { name: held.key() }, cursor);
    }
    on_side(
        TrackEditor {
            name: track.to_string(),
        },
        cursor,
    )
}

fn on_side<F: Form>(form: F, cursor: SideCursor) -> Box<dyn Page> {
    match cursor {
        SideCursor::OnSides => Box::new(FieldPage::on_its_sides(form)),
        SideCursor::InSide => Box::new(FieldPage::new(form)),
    }
}

/// Open a side of a track's page in place of the other, and remember it for the next track opened.
pub fn open_side(app: &mut App, track: &str, side: TrackSide, cursor: SideCursor) {
    app.session.track_side = side;
    let page = track_page(app, track, side, cursor);
    app.replace_page(page);
}
