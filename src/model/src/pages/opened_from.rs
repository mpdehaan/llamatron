// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The clip or the track that a pattern's page was opened from.

use crate::objects::ids::{ClipId, TrackId};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OpenedFrom {
    #[default]
    Elsewhere,
    Track(TrackId),
    Clip(ClipId),
}

impl OpenedFrom {
    pub fn clip(self) -> Option<ClipId> {
        match self {
            OpenedFrom::Clip(clip) => Some(clip),
            OpenedFrom::Elsewhere | OpenedFrom::Track(_) => None,
        }
    }

    /// The track, or the track of the clip.
    pub fn track(self) -> Option<TrackId> {
        match self {
            OpenedFrom::Clip(clip) => Some(clip.track),
            OpenedFrom::Track(track) => Some(track),
            OpenedFrom::Elsewhere => None,
        }
    }
}
