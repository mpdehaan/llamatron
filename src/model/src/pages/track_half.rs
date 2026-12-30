// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's two pages, its Track page and its Instrument page, and the object each edits.

use crate::addresses::{GeneratorOwner, TrackRef};
use crate::pages::page_object::PageObject;

/// Which of a track's two pages: its Track page, or its Instrument page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrackHalf {
    #[default]
    Track,
    Instrument,
}

impl TrackHalf {
    /// Both pages, in the order the line over the page shows them.
    pub const ALL: [TrackHalf; 2] = [TrackHalf::Track, TrackHalf::Instrument];

    /// The object of the page the half opens for a track.
    pub fn object(self, track: TrackRef) -> PageObject {
        match self {
            TrackHalf::Track => PageObject::Holder(GeneratorOwner::Track(track)),
            TrackHalf::Instrument => PageObject::Instrument(track),
        }
    }
}
