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
/// the grid scrolls. The corner, the upper-left cell over the scenes' column, draws the gear that opens the song's
/// settings, a place for the cursor, and then names the page, a label only. A scene's or a clip's play button says
/// what it does under the pointer.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ArrangeDescription {
    pub title: Option<String>,
    pub play_hint: Option<String>,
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

    /// The grid of places the cursor moves over, in the grid's columns: the gear over the Scenes column, the tracks'
    /// headers and each group's `+` that adds a track; then each scene's header and cells, nothing under the `+`
    /// columns; then the `+` that adds a scene.
    pub fn grid(&self) -> Vec<Vec<Option<(TargetId, CursorPlace)>>> {
        let corner = Some((self.corner.target, CursorPlace::Corner));
        let headers = self.track_groups.iter().flat_map(|group| {
            let tracks = group
                .tracks
                .iter()
                .map(|track| Some((track.target, CursorPlace::TrackHeader(track.name.clone()))));
            tracks.chain([Some((
                group.add_track,
                CursorPlace::AddTrack { is_drums: group.is_drums },
            ))])
        });
        let mut grid = vec![std::iter::once(corner).chain(headers).collect()];
        for scene in &self.scenes {
            let name = &scene.header.name;
            let mut cells = self.tracks().zip(&scene.cells).map(|(track, cell)| {
                let place = CursorPlace::Clip { track: track.name.clone(), scene: name.clone() };
                Some((cell.target, place))
            });
            let groups = self.track_groups.iter().flat_map(|group| {
                let row: Vec<_> = cells.by_ref().take(group.tracks.len()).chain([None]).collect();
                row
            });
            let header = Some((scene.header.target, CursorPlace::SceneHeader(name.clone())));
            grid.push(std::iter::once(header).chain(groups).collect());
        }
        grid.push(vec![Some((self.add_scene, CursorPlace::AddScene))]);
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
        self.grid().into_iter().flatten().flatten().collect()
    }
}

/// The grid's upper-left corner's gear, which opens the song's settings, a place for the cursor; the top bar's Play
/// plays the song.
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

/// A scene's number, name and length, the button that plays it, and its light, which that button shows: stopped a
/// play triangle, playing a stop square glowing green, queued to start or stop blinking orange.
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

/// What a clip's cell shows: its name, its marks (how it repeats), the button that plays it, and its light, which that
/// button shows as a scene's does.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ClipSummary {
    pub name: String,
    pub marks: String,
    pub play: TargetId,
    pub light: LightId,
}
