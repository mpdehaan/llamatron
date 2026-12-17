// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the cursor is on, by identity: the ids of the tracks and scenes, the names of tabs and rows, the sections and
//! the fields by what they are, so that it stays put while a page is described afresh.

use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::tab_name::TabName;
use llamatron_model::addresses::rows_address::RowsAddress;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::pages::row_sections::RowSection;

/// What the cursor is on: Arrange's corner, a track's header, a scene's header, a clip's cell (each by the ids of its
/// track and scene), a cell of the `+` column that adds a track (of the drum tracks' kind or the others'), on the
/// headers' row or a scene's, as the text UI's cursor stood on it on every row, or the `+` that adds a scene;
/// a tab or a side by its name; a section of a pattern's rows view; a field; a list's row by its name; a cell of a
/// pattern's grid, which grid the tab shown says and which cell the page's own cursor (2442).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Focus {
    Corner,
    TrackHeader(TrackId),
    SceneHeader(SceneId),
    Clip { track: TrackId, scene: SceneId },
    AddTrack { is_drums: bool, scene: Option<SceneId> },
    AddScene,
    Tab(TabName),
    Section(RowSection),
    Field(FieldId),
    Row(String),
    GridCell,
}

/// A field by what it shows and changes: a setting of the rows at an address; one name's switch of a row of names; the
/// word a row of names shows where it offers none; a line the page shows under its declared label; the name the page
/// calls its object by; the current song; a pattern's count of steps, which Size changes; or the name of a kit's voice
/// by its number from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldId {
    Setting { rows: RowsAddress, setting: SettingId },
    Switch { rows: RowsAddress, setting: SettingId, name: String },
    NoSwitches { rows: RowsAddress, setting: SettingId },
    Fixed(&'static str),
    Name,
    CurrentSong,
    Size,
    KitVoice(usize),
}
