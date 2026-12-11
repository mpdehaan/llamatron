// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where the cursor is on a page, by the names drawn there, so that it stays put while targets are numbered afresh.

/// What the cursor is on: Arrange's corner, a track's header, a scene's header or a clip's cell; a tab or a side by
/// its title; a field by its label; a list's row by its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CursorPlace {
    Corner,
    TrackHeader(String),
    SceneHeader(String),
    Clip { track: String, scene: String },
    Tab(String),
    Field(String),
    Row(String),
}
