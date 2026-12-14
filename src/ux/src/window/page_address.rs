// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which page is open, on which object.

use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_session::document::history::Renames;
use serde::{Deserialize, Serialize};

use crate::description::sidebar::UiModeId;

/// A page, by what it shows: Arrange; a track's page by the track's name, a scene's by its name, a clip's by its
/// track's and scene's names; a song's settings page by the song's name; the set's File/Global page; the page of a row
/// of one of the sidebar's lists, by the list's mode and the row's name; and, for the speed harness alone, the stress
/// table.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub enum UiPageAddress {
    Arrange,
    Track { track: String },
    Scene { scene: String },
    Clip { track: String, scene: String },
    Song { name: String },
    SetFile,
    Item { mode: UiModeId, name: String },
    StressTable,
}

impl UiPageAddress {
    /// The page of a pattern, as the sidebar's Patterns mode and a clip's list of patterns open it.
    pub fn pattern(name: &str) -> UiPageAddress {
        UiPageAddress::Item { mode: UiModeId::Patterns, name: name.to_string() }
    }

    /// Whether the page has something of its own to listen to, so that Play listens to it, as the tracker's Listen:
    /// a clip's, a pattern's and a scale's.
    pub fn is_listened_to(&self) -> bool {
        let is_scale = matches!(self, UiPageAddress::Item { mode: UiModeId::Scales, .. });
        matches!(self, UiPageAddress::Clip { .. }) || self.is_pattern() || is_scale
    }

    /// Whether the page is a pattern's.
    pub fn is_pattern(&self) -> bool {
        matches!(self, UiPageAddress::Item { mode: UiModeId::Patterns, .. })
    }

    /// The page on what it showed under its new name, where an edit or an undo renamed it.
    pub fn follow_renames(&mut self, renames: &Renames) {
        match self {
            UiPageAddress::Track { track } | UiPageAddress::Clip { track, .. } => {
                renames.follow(track, SetSectionWords::TRACKS);
            }
            UiPageAddress::Song { name } => renames.follow(name, SetSectionWords::SONGS),
            UiPageAddress::Item { mode, name } => {
                let section = match mode {
                    UiModeId::Scales => SetSectionWords::SCALES,
                    UiModeId::Patterns => SetSectionWords::PATTERNS,
                    UiModeId::Grooves => SetSectionWords::GROOVES,
                    UiModeId::Mixers | UiModeId::Generators | UiModeId::Draws => return,
                };
                renames.follow(name, section);
            }
            UiPageAddress::Arrange
            | UiPageAddress::Scene { .. }
            | UiPageAddress::SetFile
            | UiPageAddress::StressTable => {}
        }
    }
}
