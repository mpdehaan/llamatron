// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The arrange look: the song's grid of scenes and tracks.

use llamatron_core::editing::icon::Icon;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::song::clip_patterns::DropTrack;
use llamatron_session::navigation::focus::Focus;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::description::button_bar::UiBarButton;
use crate::lights::UiLightId;
use crate::window::targets::UiTargetId;

/// The song's grid: the corner, the tracks' headers in groups each ending with the column that adds a track, a row a
/// scene, the row that adds a scene, and the cursor's place. The headers and the scenes' column stay in place while
/// the grid scrolls. The corner, the upper-left cell over the scenes' column, draws the gear that opens the song's
/// settings, a place for the cursor, and then names the page, a label only. A scene's or a clip's play button says
/// what it does under the pointer. While a drag carries a scene, a track or a sidebar's item, the cursor stands where
/// it would land, drawn as a move. `add_text` is what the places that add show, and an empty cell.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiArrangeDescription {
    pub title: Option<String>,
    pub add_text: String,
    pub play_hint: Option<String>,
    pub corner: UiArrangeCorner,
    pub track_groups: Vec<UiTrackGroup>,
    pub scenes: Vec<UiSceneRow>,
    pub add_scene: UiTargetId,
    pub add_scene_drops: UiAddSceneDrops,
    pub cursor: Option<UiTargetId>,
    pub song_settings: Option<UiBarButton>,
    pub is_carrying: bool,
}

impl UiArrangeDescription {
    /// Every track's header, in order across the groups.
    pub fn tracks(&self) -> impl Iterator<Item = &UiTrackHeader> {
        self.track_groups.iter().flat_map(|group| &group.tracks)
    }

    /// The grid of places the cursor moves over, in the grid's columns: the gear over the Scenes column, the tracks'
    /// headers and each group's `+` that adds a track; then each scene's header, its cells and its cell of each `+`
    /// column; then the `+` that adds a scene.
    pub fn grid(&self) -> Vec<Vec<Option<(UiTargetId, Focus)>>> {
        let corner = Some((self.corner.target, Focus::Corner));
        let headers = self.track_groups.iter().flat_map(|group| {
            let tracks =
                group.tracks.iter().map(|track| Some((track.target, Focus::TrackHeader(track.id))));
            let plus = Focus::AddTrack { is_drums: group.is_drums, scene: None };
            tracks.chain([Some((group.add_track, plus))])
        });
        let mut grid = vec![std::iter::once(corner).chain(headers).collect()];
        for scene in &self.scenes {
            let id = scene.header.id;
            let mut cells = self.tracks().zip(&scene.cells).map(|(track, cell)| {
                let place = Focus::Clip { track: track.id, scene: id };
                Some((cell.target, place))
            });
            let groups =
                self.track_groups.iter().zip(&scene.add_tracks).flat_map(|(group, plus)| {
                    let place = Focus::AddTrack { is_drums: group.is_drums, scene: Some(id) };
                    let row: Vec<_> = cells
                        .by_ref()
                        .take(group.tracks.len())
                        .chain([Some((*plus, place))])
                        .collect();
                    row
                });
            let header = Some((scene.header.target, Focus::SceneHeader(id)));
            grid.push(std::iter::once(header).chain(groups).collect());
        }
        grid.push(vec![Some((self.add_scene, Focus::AddScene))]);
        grid
    }

    /// The clip in a track's column on a scene's row, if the cell holds one.
    pub fn clip_at(&self, track: TrackId, scene: SceneId) -> Option<&UiClipSummary> {
        let column = self.tracks().position(|header| header.id == track)?;
        let row = self.scenes.iter().find(|row| row.header.id == scene)?;
        row.cells.get(column)?.clip.as_ref()
    }

    /// Every target of the grid with the place it stands for, row by row, then the cells of the row that adds a scene,
    /// which only a drag lands on.
    pub fn places(&self) -> Vec<(UiTargetId, Focus)> {
        self.grid().into_iter().flatten().flatten().chain(self.drop_places()).collect()
    }

    /// The cells of the row that adds a scene, under each track's column and each `+` column, with the place each
    /// stands for.
    fn drop_places(&self) -> Vec<(UiTargetId, Focus)> {
        let drops = &self.add_scene_drops;
        let tracks = self
            .tracks()
            .zip(&drops.cells)
            .map(|(track, cell)| (*cell, Focus::NewSceneCell(DropTrack::Existing(track.id))));
        let pluses = self.track_groups.iter().zip(&drops.add_tracks).map(|(group, cell)| {
            (*cell, Focus::NewSceneCell(DropTrack::New { is_drums: group.is_drums }))
        });
        tracks.chain(pluses).collect()
    }
}

/// The cells of the row that adds a scene under each track's column, in Arrange's order, and under each group's `+`
/// column: places only a drag lands on, a pattern dropped there playing in a new scene.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiAddSceneDrops {
    pub cells: Vec<UiTargetId>,
    pub add_tracks: Vec<UiTargetId>,
}

/// The grid's upper-left corner's gear, which opens the song's settings, a place for the cursor; the top bar's Play
/// plays the song.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiArrangeCorner {
    pub target: UiTargetId,
}

/// Tracks side by side, whether they are drum tracks, and the column after them that adds a track of their kind.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTrackGroup {
    pub tracks: Vec<UiTrackHeader>,
    pub is_drums: bool,
    pub add_track: UiTargetId,
}

/// A track's name at the top of its column, its light, and its kind's icon at the right; its id, never shown, says
/// which track the cursor is on.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTrackHeader {
    pub target: UiTargetId,
    pub name: String,
    pub light: UiLightId,
    pub icon: Icon,
    #[serde(skip)]
    pub id: TrackId,
}

/// A scene's header, its cells, a cell a track, and its cell of each group's `+` column, which adds a track there as
/// the `+` over it does.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSceneRow {
    pub header: UiSceneHeader,
    pub cells: Vec<UiArrangeCell>,
    pub add_tracks: Vec<UiTargetId>,
}

/// A scene's number, name and length, the button that plays it, and its light, which that button shows: stopped a
/// play triangle, playing a stop square glowing green, queued to start or stop blinking orange. Its id, never shown,
/// says which scene the cursor is on.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiSceneHeader {
    pub target: UiTargetId,
    pub play: UiTargetId,
    pub number: u32,
    pub name: String,
    pub length_text: String,
    pub light: UiLightId,
    #[serde(skip)]
    pub id: SceneId,
}

/// One cell of the grid: empty, or holding a clip.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiArrangeCell {
    pub target: UiTargetId,
    pub clip: Option<UiClipSummary>,
}

/// What a clip's cell shows: its name, its marks (how it repeats), the button that plays it, and its light, which that
/// button shows as a scene's does.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiClipSummary {
    pub name: String,
    pub marks: String,
    pub play: UiTargetId,
    pub light: UiLightId,
}
