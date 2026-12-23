// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Which page is open, on which object.

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::history::{History, Renames};
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::addresses::{
    ClipRef, DrawRef, GeneratorOwner, GrooveRef, PatternRef, ScaleRef, SceneRef, TrackRef,
};
use llamatron_model::commands::pending_object::SharedPending;
use llamatron_model::constants::tabs;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::instrument::pending_preset::PendingPreset;
use llamatron_model::objects::instrument::preset_choice::PresetChoice;
use llamatron_model::objects::song::Song;
use llamatron_model::pages::own_editors::EditedSetting;
use llamatron_model::pages::page_object::PageObject;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;

use crate::navigation::focus::Focus;

/// A page, by what it shows: Arrange; a track's Track or Instrument page by the track's id and the half of its header
/// that opens it, a scene's by its id, a clip's by its track's
/// and scene's ids; the set's page; the page of a row of one of the sidebar's lists, by the list's mode and the row's
/// name; the page a setting is edited on of its own, by the setting; the page of an object a person fills in before it
/// changes the set, by the object as it stands and the steps of filling it in; and, for the speed harness alone, the
/// stress table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PageAddress {
    Arrange,
    Track { track: TrackId, half: TrackHalf },
    Scene { scene: SceneId },
    Clip { track: TrackId, scene: SceneId },
    SetFile,
    Item { mode: SidebarMode, name: String },
    OwnEditor(EditedSetting),
    Pending(History<SharedPending>),
    StressTable,
}

impl PageAddress {
    /// The page of a pattern, as the sidebar's Patterns mode and a clip's list of patterns open it.
    pub fn pattern(name: &str) -> PageAddress {
        PageAddress::Item { mode: SidebarMode::Patterns, name: name.to_string() }
    }

    /// What a track's Track page, a scene's or a clip's page lists generators for; none for any other page, or where
    /// the song has no such scene.
    pub fn generator_owner(&self, song: &Song) -> Option<GeneratorOwner> {
        match *self {
            PageAddress::Track { track, half: TrackHalf::Track } => {
                Some(GeneratorOwner::Track(TrackRef { id: track }))
            }
            PageAddress::Scene { scene } => {
                Some(GeneratorOwner::Scene(SceneRef { index: song.scene_index(scene)? }))
            }
            PageAddress::Clip { track, scene } => {
                Some(GeneratorOwner::Clip(ClipRef { scene: song.scene_index(scene)?, track }))
            }
            _ => None,
        }
    }

    /// The object the page shows; none for Arrange and the stress table, which show no one object, and where the set
    /// holds no generator of the page's name or the song no such scene.
    pub fn page_object(&self, scope: ReadScope<'_>) -> Option<PageObject> {
        let item = |mode: &SidebarMode, name: &str| {
            let name = name.to_string();
            Some(match mode {
                SidebarMode::Patterns => PageObject::Pattern(PatternRef { name }),
                SidebarMode::Scales => PageObject::Scale(ScaleRef { name }),
                SidebarMode::Draws => PageObject::Draw(DrawRef { name }),
                SidebarMode::Grooves => PageObject::Groove(GrooveRef { name }),
                SidebarMode::Mixers => PageObject::Mixers,
                SidebarMode::Generators => return PageObject::generator(scope, &name),
            })
        };
        match self {
            PageAddress::Arrange | PageAddress::StressTable => None,
            PageAddress::SetFile => Some(PageObject::Set),
            PageAddress::Item { mode, name } => item(mode, name),
            PageAddress::OwnEditor(edited) => PageObject::showing(scope, &edited.rows.address()),
            PageAddress::Pending(steps) => Some(PageObject::Pending(steps.current().clone())),
            &PageAddress::Track { track, half } => Some(half.object(TrackRef { id: track })),
            PageAddress::Scene { .. } | PageAddress::Clip { .. } => {
                self.generator_owner(scope.song()).map(PageObject::Holder)
            }
        }
    }

    /// Whether the set as it now stands holds what the page shows, so that its page can stand; never on Arrange or the
    /// stress table.
    pub fn is_live(&self, scope: ReadScope<'_>) -> bool {
        self.page_object(scope).is_some_and(|object| object.exists(scope))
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
                    Some(Focus::Row(row)) if patterns.iter().any(|each| each == row.name()) => {
                        Some(row.name())
                    }
                    _ => patterns.first().map(String::as_str),
                };
                under.map(PageAddress::pattern)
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

    /// The object a person fills in on the page before it changes the set; none for any other page.
    pub fn pending(&self) -> Option<&SharedPending> {
        match self {
            PageAddress::Pending(steps) => Some(steps.current()),
            _ => None,
        }
    }

    /// The object a person fills in on a tab of the page before it changes the set, as the tab opens: a preset to load,
    /// on an instrument's Presets tab; none on any other.
    pub(super) fn tab_object(&self, tab: Option<TabName>) -> Option<SharedPending> {
        match *self {
            PageAddress::Track { track, half: TrackHalf::Instrument }
                if tab == Some(tabs::PRESETS) =>
            {
                let preset = PendingPreset::new(track, PresetChoice::default());
                Some(SharedPending::new(preset))
            }
            _ => None,
        }
    }

    /// The setting whose own editor is on the page: the setting a field's ENTER opened, a groove's cells, or a draw's
    /// slots, under the draw's settings; none for any other page.
    pub fn edited_setting(&self) -> Option<EditedSetting> {
        let object = match self {
            PageAddress::OwnEditor(edited) => return Some(edited.clone()),
            PageAddress::Item { mode: SidebarMode::Grooves, name } => {
                PageObject::Groove(GrooveRef { name: name.clone() })
            }
            PageAddress::Item { mode: SidebarMode::Draws, name } => {
                PageObject::Draw(DrawRef { name: name.clone() })
            }
            _ => return None,
        };
        object.own_editor()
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
