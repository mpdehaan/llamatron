// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which page is open, on which object.

use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::song::Song;
use llamatron_session::document::addresses::{ClipRef, GeneratorOwner, SceneRef, TrackRef};
use llamatron_session::document::history::Renames;
use serde::{Deserialize, Serialize};

use crate::description::sidebar::UiModeId;

/// A page, by what it shows: Arrange; a track's page by the track's name, a scene's by its name, a clip's by its
/// track's and scene's names; the set's page; the page of a row
/// of one of the sidebar's lists, by the list's mode and the row's name; and, for the speed harness alone, the stress
/// table.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub enum UiPageAddress {
    Arrange,
    Track { track: String },
    Scene { scene: String },
    Clip { track: String, scene: String },
    SetFile,
    Item { mode: UiModeId, name: String },
    StressTable,
}

impl UiPageAddress {
    /// The page of a pattern, as the sidebar's Patterns mode and a clip's list of patterns open it.
    pub fn pattern(name: &str) -> UiPageAddress {
        UiPageAddress::Item { mode: UiModeId::Patterns, name: name.to_string() }
    }

    /// What a track's, a scene's or a clip's page lists generators for; none for any other page, or where the song has
    /// no such scene.
    pub fn generator_owner(&self, song: &Song) -> Option<GeneratorOwner> {
        let scene_index =
            |scene: &str| (0..song.scenes().len()).find(|index| song.scene_name(*index) == scene);
        match self {
            UiPageAddress::Track { track } => Some(GeneratorOwner::Track(TrackRef::named(track))),
            UiPageAddress::Scene { scene } => {
                Some(GeneratorOwner::Scene(SceneRef { index: scene_index(scene)? }))
            }
            UiPageAddress::Clip { track, scene } => Some(GeneratorOwner::Clip(ClipRef {
                scene: scene_index(scene)?,
                track: track.clone(),
            })),
            _ => None,
        }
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
