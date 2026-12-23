// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The arrange look: the song's grid of scenes and tracks.

use llamatron_core::editing::icon::Icon;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::song::clip_patterns::DropTrack;
use llamatron_model::pages::track_half::TrackHalf;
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
/// what it does under the pointer. `add_text` is what the places that add show, and an empty cell.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiArrangeDescription {
    pub title: Option<String>,
    pub add_text: String,
    pub play_hint: Option<String>,
    /// The mark a box shows while it loops by hand (LOOP-1.3).
    pub looping_mark: String,
    pub corner: UiArrangeCorner,
    pub track_groups: Vec<UiTrackGroup>,
    pub scenes: Vec<UiSceneRow>,
    pub add_scene: UiTargetId,
    pub add_scene_drops: UiAddSceneDrops,
    pub cursor: Option<UiTargetId>,
    pub song_settings: Option<UiBarButton>,
}

impl UiArrangeDescription {
    /// Every track's header, in order across the groups.
    pub fn tracks(&self) -> impl Iterator<Item = &UiTrackHeader> {
        self.track_groups.iter().flat_map(|group| &group.tracks)
    }

    /// The grid of places the cursor moves over, in the grid's columns: the gear over the Scenes column, the tracks'
    /// headers' upper halves and each group's `+` that adds a track; their lower halves, the gear and the `+`, two lines
    /// tall, standing on the upper row alone; then each scene's header, its cells and its cell of each `+` column; then
    /// the `+` that adds a scene.
    pub fn grid(&self) -> Vec<Vec<Option<(UiTargetId, Focus)>>> {
        let mut grid: Vec<_> =
            TrackHalf::ALL.into_iter().map(|half| self.header_row(half)).collect();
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

    /// The row of the tracks' headers' halves of one kind, the gear and each group's `+` on the upper row alone.
    fn header_row(&self, half: TrackHalf) -> Vec<Option<(UiTargetId, Focus)>> {
        let is_upper = half == TrackHalf::Track;
        let corner = is_upper.then_some((self.corner.target, Focus::Corner));
        let headers = self.track_groups.iter().flat_map(|group| {
            let tracks = group.tracks.iter().map(move |track| {
                let target = track.half(half).target;
                Some((target, Focus::TrackHeader { track: track.id, half }))
            });
            let plus = Focus::AddTrack { is_drums: group.is_drums, scene: None };
            tracks.chain([is_upper.then_some((group.add_track, plus))])
        });
        std::iter::once(corner).chain(headers).collect()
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

/// The grid's upper-left corner: its gear, which opens the song's settings, a place for the cursor, and the song's
/// tempo under the page's name; the top bar's Play plays the song.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiArrangeCorner {
    pub target: UiTargetId,
    pub tempo_text: String,
}

/// Tracks side by side, whether they are drum tracks, and the column after them that adds a track of their kind.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTrackGroup {
    pub tracks: Vec<UiTrackHeader>,
    pub is_drums: bool,
    pub add_track: UiTargetId,
}

/// A track's header at the top of its column, in two halves, upper then lower, each a place for the cursor with its
/// symbol at the right: the upper has the track's light and its name, the lower what the track plays, its instrument
/// by name; its id, never shown, says which track the cursor is on.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTrackHeader {
    pub name: String,
    pub instrument: String,
    pub light: UiLightId,
    pub upper: UiTrackHalf,
    pub lower: UiTrackHalf,
    #[serde(skip)]
    pub id: TrackId,
}

impl UiTrackHeader {
    /// One of its halves.
    pub fn half(&self, half: TrackHalf) -> &UiTrackHalf {
        match half {
            TrackHalf::Track => &self.upper,
            TrackHalf::Instrument => &self.lower,
        }
    }

    /// The target the whole header stands for, its upper half's, which a drag of the track starts from and lands on.
    pub fn target(&self) -> UiTargetId {
        self.upper.target
    }

    /// The symbol of the track's kind, on its lower half.
    pub fn kind_icon(&self) -> Icon {
        self.lower.icon
    }
}

/// A half of a track's header, the whole width of the header, with its symbol at the right: the upper opens the Track
/// page, the lower the Instrument page.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiTrackHalf {
    pub target: UiTargetId,
    pub icon: Icon,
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

/// What a clip's cell shows: its name, the count of the patterns it plays after the one it is named by, which a long
/// name leaves its room, its marks (how it repeats), the pattern whose picture it shows, how many times the clip plays
/// through (once for a clip that loops, whose light starts again each time), whether it fills a box for each as it
/// plays (not where it loops, plays once, or repeats too often to count), the button that plays it, and its light,
/// which that button shows as a scene's does.
#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiClipSummary {
    pub name: String,
    pub more_patterns: String,
    pub marks: String,
    pub picture: String,
    pub passes: u32,
    pub has_pass_boxes: bool,
    pub play: UiTargetId,
    pub light: UiLightId,
}
