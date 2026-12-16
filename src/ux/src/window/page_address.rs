// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which page is open, on which object.

use llamatron_document::history::Renames;
use llamatron_model::addresses::{ClipRef, GeneratorOwner, SceneRef, TrackRef};
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::song::Song;

use crate::description::sidebar::UiModeId;
use crate::window::cursor_place::UiCursorPlace;

/// A page, by what it shows: Arrange; a track's page by the track's id, a scene's by its id, a clip's by its track's
/// and scene's ids; the set's page; the page of a row of one of the sidebar's lists, by the list's mode and the row's
/// name; and, for the speed harness alone, the stress table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiPageAddress {
    Arrange,
    Track { track: TrackId },
    Scene { scene: SceneId },
    Clip { track: TrackId, scene: SceneId },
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
        match *self {
            UiPageAddress::Track { track } => Some(GeneratorOwner::Track(TrackRef { id: track })),
            UiPageAddress::Scene { scene } => {
                Some(GeneratorOwner::Scene(SceneRef { index: song.scene_index(scene)? }))
            }
            UiPageAddress::Clip { track, scene } => {
                Some(GeneratorOwner::Clip(ClipRef { scene: song.scene_index(scene)?, track }))
            }
            _ => None,
        }
    }

    /// The page J opens from the page with its cursor on a place, as the tracker's J does: from a clip's cell on Arrange,
    /// its one pattern, or the clip's page where it plays several; from a clip's page, the pattern under the cursor in its
    /// list of patterns, else its first. None from any other place.
    pub fn jump_target(
        &self,
        song: &Song,
        cursor: Option<&UiCursorPlace>,
    ) -> Option<UiPageAddress> {
        let patterns =
            |track, scene| ClipRef { scene: song.scene_index(scene)?, track }.patterns(song);
        match (self, cursor) {
            (UiPageAddress::Arrange, Some(&UiCursorPlace::Clip { track, scene })) => {
                match patterns(track, scene)?.as_slice() {
                    [only] => Some(UiPageAddress::pattern(only)),
                    _ => Some(UiPageAddress::Clip { track, scene }),
                }
            }
            (&UiPageAddress::Clip { track, scene }, _) => {
                let patterns = patterns(track, scene)?;
                let under = match cursor {
                    Some(UiCursorPlace::Row(name)) if patterns.contains(name) => Some(name),
                    _ => patterns.first(),
                };
                under.map(|name| UiPageAddress::pattern(name))
            }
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
        self.pattern_name().is_some()
    }

    /// The name of the pattern whose page this is; none for another page.
    pub fn pattern_name(&self) -> Option<&str> {
        match self {
            UiPageAddress::Item { mode: UiModeId::Patterns, name } => Some(name),
            _ => None,
        }
    }

    /// The page on what it showed under its new name, where an edit or an undo renamed it; a track or a scene keeps its
    /// id through a rename.
    pub fn follow_renames(&mut self, renames: &Renames) {
        if let UiPageAddress::Item { mode, name } = self {
            if let Some(section) = mode.list().section() {
                renames.follow(name, section);
            }
        }
    }
}
