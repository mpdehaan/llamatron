// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which page is open, on which object.

use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{MSG_CLIP_CRUMB, MSG_TRACK_CRUMB};

/// A page, by what it shows: Arrange, a track's page by the track's name, a clip's by its track's and scene's names;
/// and, for the speed harness alone, the stress table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageAddress {
    Arrange,
    Track { track: String },
    Clip { track: String, scene: String },
    StressTable,
}

impl PageAddress {
    /// The page's breadcrumb, as the tracker words it; none for Arrange, which the program's name stands for, nor for
    /// the stress table.
    pub fn breadcrumb(&self) -> Option<String> {
        match self {
            PageAddress::Track { track } => {
                Some(named(MSG_TRACK_CRUMB, &[(fill::NAME, track.as_str().into())]))
            }
            PageAddress::Clip { track, scene } => {
                let words =
                    [(fill::SCENE, scene.as_str().into()), (fill::TRACK, track.as_str().into())];
                Some(named(MSG_CLIP_CRUMB, &words))
            }
            PageAddress::Arrange | PageAddress::StressTable => None,
        }
    }

    /// Whether the page has something of its own to listen to, so that Play listens to it, as the tracker's Listen.
    pub fn is_listened_to(&self) -> bool {
        matches!(self, PageAddress::Clip { .. })
    }
}
