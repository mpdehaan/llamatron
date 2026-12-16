// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the cursor is on, by identity: the ids of the tracks and scenes, the names of tabs, rows and sections, so that
//! it stays put while a page is described afresh.

use llamatron_core::editing::tab_name::TabName;
use llamatron_model::objects::ids::{SceneId, TrackId};

/// What the cursor is on: Arrange's corner, a track's header, a scene's header, a clip's cell (each by the ids of its
/// track and scene), the `+` that adds a track (of the drum tracks' kind or the others') or the `+` that adds a scene;
/// a tab or a side by its name; a section that opens and closes by its title; a field by its column's heading and its
/// label; a list's row by its name; a drawing with a cursor of its own, such as a pattern's steps, whose own cursor
/// says where in it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Focus {
    Corner,
    TrackHeader(TrackId),
    SceneHeader(SceneId),
    Clip { track: TrackId, scene: SceneId },
    AddTrack { is_drums: bool },
    AddScene,
    Tab(TabName),
    Section(String),
    Field(FieldName),
    Row(String),
    Drawing,
}

/// A field by the names drawn over and beside it: its column's heading, where the column has one, and its label. A
/// label alone can stand in more than one column, as Start does in a ramp's In and Out.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FieldName {
    pub heading: Option<String>,
    pub label: String,
}
