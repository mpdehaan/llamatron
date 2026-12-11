// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which page is open, on which object.

use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{
    MSG_CLIP_CRUMB, MSG_ITEM_CRUMB, MSG_PATTERN_CRUMB, MSG_SCENE_CRUMB, MSG_TRACK_CRUMB,
};
use serde::{Deserialize, Serialize};

use crate::description::sidebar::ModeId;

/// A page, by what it shows: Arrange; a track's page by the track's name, a scene's by its name, a clip's by its
/// track's and scene's names; the page of a row of one of the sidebar's lists, by the list's mode and the row's name;
/// and, for the speed harness alone, the stress table.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub enum PageAddress {
    Arrange,
    Track { track: String },
    Scene { scene: String },
    Clip { track: String, scene: String },
    Item { mode: ModeId, name: String },
    StressTable,
}

impl PageAddress {
    /// The page of a pattern, as the sidebar's Patterns mode and a clip's list of patterns open it.
    pub fn pattern(name: &str) -> PageAddress {
        PageAddress::Item { mode: ModeId::Patterns, name: name.to_string() }
    }

    /// The page's breadcrumb, as the tracker words it; none for Arrange, which the program's name stands for, nor for
    /// the stress table.
    pub fn breadcrumb(&self) -> Option<String> {
        let (text, words) = match self {
            PageAddress::Track { track } => (MSG_TRACK_CRUMB, vec![(fill::NAME, track.as_str())]),
            PageAddress::Scene { scene } => (MSG_SCENE_CRUMB, vec![(fill::NAME, scene.as_str())]),
            PageAddress::Clip { track, scene } => {
                (MSG_CLIP_CRUMB, vec![(fill::SCENE, scene.as_str()), (fill::TRACK, track.as_str())])
            }
            PageAddress::Item { name, .. } if self.is_pattern() => {
                (MSG_PATTERN_CRUMB, vec![(fill::NAME, name.as_str())])
            }
            PageAddress::Item { name, .. } => (MSG_ITEM_CRUMB, vec![(fill::NAME, name.as_str())]),
            PageAddress::Arrange | PageAddress::StressTable => return None,
        };
        let words: Vec<_> = words.into_iter().map(|(key, word)| (key, word.into())).collect();
        Some(named(text, &words))
    }

    /// Whether the page has something of its own to listen to, so that Play listens to it, as the tracker's Listen:
    /// a clip's and a pattern's.
    pub fn is_listened_to(&self) -> bool {
        matches!(self, PageAddress::Clip { .. }) || self.is_pattern()
    }

    /// Whether the page is a pattern's.
    pub fn is_pattern(&self) -> bool {
        matches!(self, PageAddress::Item { mode: ModeId::Patterns, .. })
    }
}
