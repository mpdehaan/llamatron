// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which page is open, on which object.

use llamatron_document::history::Renames;
use llamatron_model::addresses::{ClipRef, GeneratorOwner, GrooveRef, SceneRef, TrackRef};
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::song::Song;
use llamatron_model::pages::own_editors::EditedSetting;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::sidebar_modes::SidebarMode;

use crate::navigation::focus::Focus;

/// A page, by what it shows: Arrange; a track's page by the track's id, a scene's by its id, a clip's by its track's
/// and scene's ids; the set's page; the page of a row of one of the sidebar's lists, by the list's mode and the row's
/// name; the page a setting is edited on of its own, by the setting; and, for the speed harness alone, the stress
/// table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageAddress {
    Arrange,
    Track { track: TrackId },
    Scene { scene: SceneId },
    Clip { track: TrackId, scene: SceneId },
    SetFile,
    Item { mode: SidebarMode, name: String },
    OwnEditor(EditedSetting),
    StressTable,
}

impl PageAddress {
    /// The page of a pattern, as the sidebar's Patterns mode and a clip's list of patterns open it.
    pub fn pattern(name: &str) -> PageAddress {
        PageAddress::Item { mode: SidebarMode::Patterns, name: name.to_string() }
    }

    /// What a track's, a scene's or a clip's page lists generators for; none for any other page, or where the song has
    /// no such scene.
    pub fn generator_owner(&self, song: &Song) -> Option<GeneratorOwner> {
        match *self {
            PageAddress::Track { track } => Some(GeneratorOwner::Track(TrackRef { id: track })),
            PageAddress::Scene { scene } => {
                Some(GeneratorOwner::Scene(SceneRef { index: song.scene_index(scene)? }))
            }
            PageAddress::Clip { track, scene } => {
                Some(GeneratorOwner::Clip(ClipRef { scene: song.scene_index(scene)?, track }))
            }
            _ => None,
        }
    }

    /// The page J opens from the page with its cursor on a place: from a clip's cell on Arrange,
    /// its one pattern, or the clip's page where it plays several; from a clip's page, the pattern under the cursor in its
    /// list of patterns, else its first. None from any other place.
    pub fn jump_target(&self, song: &Song, cursor: Option<&Focus>) -> Option<PageAddress> {
        let patterns =
            |track, scene| ClipRef { scene: song.scene_index(scene)?, track }.patterns(song);
        match (self, cursor) {
            (PageAddress::Arrange, Some(&Focus::Clip { track, scene })) => {
                match patterns(track, scene)?.as_slice() {
                    [only] => Some(PageAddress::pattern(only)),
                    _ => Some(PageAddress::Clip { track, scene }),
                }
            }
            (&PageAddress::Clip { track, scene }, _) => {
                let patterns = patterns(track, scene)?;
                let under = match cursor {
                    Some(Focus::Row(name)) if patterns.contains(name) => Some(name),
                    _ => patterns.first(),
                };
                under.map(|name| PageAddress::pattern(name))
            }
            _ => None,
        }
    }

    /// Whether the page has something of its own to listen to, so that Play listens to it, as Listen does:
    /// a clip's, a pattern's and a scale's.
    pub fn is_listened_to(&self) -> bool {
        let is_scale = matches!(self, PageAddress::Item { mode: SidebarMode::Scales, .. });
        matches!(self, PageAddress::Clip { .. }) || self.is_pattern() || is_scale
    }

    /// The setting edited on the page where its body is that setting's own editor: the setting a field's ENTER opened,
    /// or the one a groove's page edits; none for any other page.
    pub fn edited_setting(&self) -> Option<EditedSetting> {
        match self {
            PageAddress::OwnEditor(edited) => Some(edited.clone()),
            PageAddress::Item { mode: SidebarMode::Grooves, name } => {
                PageObject::Groove(GrooveRef { name: name.clone() }).own_editor()
            }
            _ => None,
        }
    }

    /// Whether the page is a pattern's.
    pub fn is_pattern(&self) -> bool {
        self.pattern_name().is_some()
    }

    /// The name of the pattern whose page this is; none for another page.
    pub fn pattern_name(&self) -> Option<&str> {
        match self {
            PageAddress::Item { mode: SidebarMode::Patterns, name } => Some(name),
            _ => None,
        }
    }

    /// The page on what it showed under its new name, where an edit or an undo renamed it; a track or a scene keeps its
    /// id through a rename.
    pub fn follow_renames(&mut self, renames: &Renames) {
        if let PageAddress::Item { mode, name } = self {
            if let Some(section) = mode.list().section() {
                renames.follow(name, section);
            }
        }
    }
}
