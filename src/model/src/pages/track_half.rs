// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The two halves of a track's header, each standing for one of the track's two pages: the upper its Track page, the
//! lower its Instrument page.

use llamatron_core::editing::icon::Icon;

use crate::addresses::{GeneratorOwner, TrackRef};
use crate::objects::track_type::TrackType;
use crate::pages::page_object::PageObject;

/// A half of a track's header: the upper, which opens the Track page, or the lower, which opens the Instrument page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TrackHalf {
    #[default]
    Track,
    Instrument,
}

impl TrackHalf {
    /// The halves, top to bottom.
    pub const ALL: [TrackHalf; 2] = [TrackHalf::Track, TrackHalf::Instrument];

    /// The object of the page the half opens for a track.
    pub fn object(self, track: TrackRef) -> PageObject {
        match self {
            TrackHalf::Track => PageObject::Holder(GeneratorOwner::Track(track)),
            TrackHalf::Instrument => PageObject::Instrument(track),
        }
    }

    /// The symbol the half shows at the header's right: music on the upper, the track's kind's own on the lower.
    pub fn icon(self, kind: TrackType) -> Icon {
        match self {
            TrackHalf::Track => Icon::Music,
            TrackHalf::Instrument => kind.icon(),
        }
    }
}
