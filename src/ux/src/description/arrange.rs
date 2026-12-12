// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The arrange look: the song's grid of scenes and tracks.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::BarButton;
use crate::lights::LightId;
use crate::window::cursor_place::CursorPlace;
use crate::window::targets::TargetId;

/// The song's grid: the corner, the tracks' headers in groups each ending with the column that adds a track, a row a
/// scene, the row that adds a scene, and the cursor's place. The headers and the scenes' column stay in place while
/// the grid scrolls. Over the glass's top right corner stands the button that opens the song's settings (1162).
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ArrangeDescription {
    pub corner: ArrangeCorner,
    pub track_groups: Vec<TrackGroup>,
    pub scenes: Vec<SceneRow>,
    pub add_scene: TargetId,
    pub cursor: Option<TargetId>,
    pub song_settings: Option<BarButton>,
}

impl ArrangeDescription {
    /// Every track's header, in order across the groups.
    pub fn tracks(&self) -> impl Iterator<Item = &TrackHeader> {
        self.track_groups.iter().flat_map(|group| &group.tracks)
    }

    /// The grid of places the cursor moves over: the corner and the tracks' headers, then each scene's header and
    /// cells.
    pub fn grid(&self) -> Vec<Vec<(TargetId, CursorPlace)>> {
        let headers =
            self.tracks().map(|track| (track.target, CursorPlace::TrackHeader(track.name.clone())));
        let mut grid = vec![std::iter::once((self.corner.target, CursorPlace::Corner))
            .chain(headers)
            .collect()];
        for scene in &self.scenes {
            let name = &scene.header.name;
            let cells = self.tracks().zip(&scene.cells).map(|(track, cell)| {
                let place = CursorPlace::Clip { track: track.name.clone(), scene: name.clone() };
                (cell.target, place)
            });
            let header = (scene.header.target, CursorPlace::SceneHeader(name.clone()));
            grid.push(std::iter::once(header).chain(cells).collect());
        }
        grid
    }

    /// The clip in a track's column on a scene's row, if the cell holds one.
    pub fn clip_at(&self, track: &str, scene: &str) -> Option<&ClipSummary> {
        let column = self.tracks().position(|header| header.name == track)?;
        let row = self.scenes.iter().find(|row| row.header.name == scene)?;
        row.cells.get(column)?.clip.as_ref()
    }

    /// Every target of the grid with the place it stands for, row by row.
    pub fn places(&self) -> Vec<(TargetId, CursorPlace)> {
        self.grid().into_iter().flatten().collect()
    }
}

/// The grid's corner, a place for the cursor; the top bar's Play plays the song.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ArrangeCorner {
    pub target: TargetId,
}

/// Tracks side by side, whether they are drum tracks, and the column after them that adds a track of their kind.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TrackGroup {
    pub tracks: Vec<TrackHeader>,
    pub is_drums: bool,
    pub add_track: TargetId,
}

/// A track's name at the top of its column, and its light.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TrackHeader {
    pub target: TargetId,
    pub name: String,
    pub light: LightId,
}

/// A scene's header and its cells, a cell a track.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SceneRow {
    pub header: SceneHeader,
    pub cells: Vec<ArrangeCell>,
}

/// A scene's number, name and length, the button that plays it, and its light.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SceneHeader {
    pub target: TargetId,
    pub play: TargetId,
    pub number: u32,
    pub name: String,
    pub length_text: String,
    pub light: LightId,
}

/// One cell of the grid: empty, or holding a clip.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ArrangeCell {
    pub target: TargetId,
    pub clip: Option<ClipSummary>,
}

/// What a clip's cell shows: its name, its marks (how it repeats), the button that plays it, and its light.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClipSummary {
    pub name: String,
    pub marks: String,
    pub play: TargetId,
    pub light: LightId,
}
