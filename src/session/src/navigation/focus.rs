// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the cursor is on, by identity: the ids of the tracks and scenes, the names of tabs and rows, the sections and
//! the fields by what they are, so that it stays put while a page is described afresh.

use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::addresses::effect_moves;
use llamatron_model::addresses::rows_address::RowsAddress;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::song::clip_patterns::{DropPlace, DropTrack};
use llamatron_model::pages::lists::{ListGroupKind, ListRowId};
use llamatron_model::pages::page_tab::TabItemId;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_model::pages::track_half::TrackHalf;

use crate::pattern_page::roll_behind::RollSource;

/// What the cursor is on: Arrange's corner, a half of a track's header, a scene's header, a clip's cell (each by the ids of its
/// track and scene), a cell of the `+` column that adds a track (of the drum tracks' kind or the others'), on the
/// headers' row or a scene's, as the text UI's cursor stood on it on every row, the `+` that adds a scene, or a cell of
/// its row under a track's column or a `+` column, a place only a drag lands on; a tab or a side by its name; a section
/// of a pattern's rows view; the name of a group of a panel's settings, by the group's first field; a field; a button at
/// the foot of a tab's settings, by its command, as a plugin's Open; a list's row by its identity, its name and its place among the rows of that name; the row that adds an item to a page's list, last in
/// it; the heading of a group of a list's rows, by which group it is; a cell of a pattern's grid, which grid the tab
/// shown says and which cell the page's own cursor (2442).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Focus {
    Corner,
    TrackHeader { track: TrackId, half: TrackHalf },
    SceneHeader(SceneId),
    Clip { track: TrackId, scene: SceneId },
    AddTrack { is_drums: bool, scene: Option<SceneId> },
    AddScene,
    NewSceneCell(DropTrack),
    Tab(TabName),
    Section(RowSection),
    SettingsGroup(FieldId),
    Field(FieldId),
    Button(Command),
    Row(ListRowId),
    NewItem,
    Group(ListGroupKind),
    GridCell,
}

impl Focus {
    /// The FX field at the head of an owner's effect block, by its number from 1, which choosing its effect and dragging
    /// it start from.
    pub fn effect_block_head(owner: SoundOwner, number: usize) -> Focus {
        let (rows, setting) = effect_moves::head(owner, number);
        Focus::Field(FieldId::Setting { rows, setting })
    }

    /// The effect block a place stands in, by its owner and its number from 1: its FX field, its Bypass or a setting of
    /// its effect; none elsewhere.
    pub fn effect_block(&self) -> Option<(&SoundOwner, usize)> {
        let Focus::Field(FieldId::Setting { rows, .. }) = self else { return None };
        effect_moves::block_of(rows)
    }

    /// The effect block whose FX field the place is, by its owner and its number from 1; none elsewhere.
    pub fn effect_block_head_of(&self) -> Option<(&SoundOwner, usize)> {
        let Focus::Field(FieldId::Setting { rows, setting }) = self else { return None };
        effect_moves::head_of(rows, *setting)
    }

    /// Where a pattern dropped on this place of Arrange lands: a cell's scene and track, a `+` cell's scene and new
    /// track, or the new scene's row under a column; none for any other place.
    pub fn drop_place(&self) -> Option<DropPlace> {
        let (scene, track) = match *self {
            Focus::Clip { track, scene } => (Some(scene), DropTrack::Existing(track)),
            Focus::AddTrack { is_drums, scene: Some(scene) } => {
                (Some(scene), DropTrack::New { is_drums })
            }
            Focus::NewSceneCell(track) => (None, track),
            _ => return None,
        };
        Some(DropPlace { scene, track })
    }

    /// The scene of the row this place of Arrange stands in: a scene's header or a cell of its row; none elsewhere.
    pub fn row_scene(&self) -> Option<SceneId> {
        match *self {
            Focus::SceneHeader(scene) | Focus::Clip { scene, .. } => Some(scene),
            _ => None,
        }
    }

    /// The track of the column this place of Arrange stands in: a track's header or a cell of its column; none
    /// elsewhere.
    pub fn column_track(&self) -> Option<TrackId> {
        match *self {
            Focus::TrackHeader { track, .. } | Focus::Clip { track, .. } => Some(track),
            _ => None,
        }
    }

    /// Whether only a drag lands on this place, a cell of the row that adds a scene, which neither a click nor a key
    /// reaches.
    pub fn is_drop_only(&self) -> bool {
        matches!(self, Focus::NewSceneCell(_))
    }

    /// The place the cursor stands on for this one: for a place only a drag lands on, the `+` of the row it stands in;
    /// any other place itself.
    pub fn cursor_place(&self) -> Focus {
        if self.is_drop_only() {
            Focus::AddScene
        } else {
            self.clone()
        }
    }
}

/// A field by what it shows and changes: a setting of the rows at an address; one name's switch of a row of names; the
/// word a row of names shows where it offers none; a line the page shows under its declared label; the name the page
/// calls its object by; the current song; a pattern's count of steps, which Size changes; where what is behind a piano
/// roll's notes is from; the name of an item of a tab's list of items; the row that adds an item to such a list; or a
/// button among a column's rows, by its command and the rows of the object it acts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldId {
    Button { rows: RowsAddress, command: Command },
    Setting { rows: RowsAddress, setting: SettingId },
    Switch { rows: RowsAddress, setting: SettingId, name: String },
    NoSwitches { rows: RowsAddress, setting: SettingId },
    Fixed(&'static str),
    Name,
    CurrentSong,
    Size,
    RollSource(RollSource),
    Item(TabItemId),
    NewItem,
}
