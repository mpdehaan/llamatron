// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the tests' reader finds on Arrange by the names a person reads there: the tracks, the scenes, the clips, the
//! song's square, each `+`, their play buttons and their lights.

use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::labels::{PageName, MSG_SETTINGS_TAB};

use super::finding::expect_shown;
use super::UiDescriptionReader;
use crate::description::arrange::{UiArrangeDescription, UiClipSummary, UiSceneRow, UiTrackHeader};
use crate::description::page::UiPageDescription;
use crate::lights::{UiLightId, UiLightReading};
use crate::window::input::UiClickCount;
use crate::window::targets::UiTargetId;

impl UiDescriptionReader {
    /// Whether the page shown is Arrange.
    pub fn is_on_arrange(&self) -> bool {
        self.arrange().is_some()
    }

    fn arrange(&self) -> Option<&UiArrangeDescription> {
        match self.page()? {
            UiPageDescription::Arrange(arrange) => Some(arrange),
            _ => None,
        }
    }

    /// The names of the tracks Arrange shows, in its order; none on another page.
    pub fn track_names(&self) -> Vec<String> {
        let tracks = self.arrange().into_iter().flat_map(|arrange| arrange.tracks());
        tracks.map(|track| track.name.clone()).collect()
    }

    /// The names of the scenes Arrange shows, in its order; none on another page.
    pub fn scene_names(&self) -> Vec<String> {
        self.scene_rows().map(|row| row.header.name.clone()).collect()
    }

    fn scene_rows(&self) -> impl Iterator<Item = &UiSceneRow> {
        self.arrange().into_iter().flat_map(|arrange| &arrange.scenes)
    }

    /// The name of the track or the scene of a place of Arrange; none for another place, and on another page.
    pub(super) fn header_name(&self, place: &Focus) -> Option<&str> {
        match place {
            Focus::TrackHeader(id) => self.header_of(*id).map(|header| header.name.as_str()),
            Focus::SceneHeader(id) => self.row_of(*id).map(|row| row.header.name.as_str()),
            _ => None,
        }
    }

    fn header_of(&self, id: TrackId) -> Option<&UiTrackHeader> {
        self.arrange()?.tracks().find(|header| header.id == id)
    }

    fn row_of(&self, id: SceneId) -> Option<&UiSceneRow> {
        self.scene_rows().find(|row| row.header.id == id)
    }

    #[track_caller]
    fn track_named(&self, name: &str) -> TrackId {
        let mut tracks = self.arrange().into_iter().flat_map(|arrange| arrange.tracks());
        let track = tracks.find(|header| header.name == name);
        expect_shown(track, "track of Arrange", name, || self.track_names()).id
    }

    #[track_caller]
    fn scene_named(&self, name: &str) -> SceneId {
        let row = self.scene_rows().find(|row| row.header.name == name);
        expect_shown(row, "scene of Arrange", name, || self.scene_names()).header.id
    }

    #[track_caller]
    pub fn track_header(&self, name: &str) -> Focus {
        Focus::TrackHeader(self.track_named(name))
    }

    #[track_caller]
    pub fn scene_header(&self, name: &str) -> Focus {
        Focus::SceneHeader(self.scene_named(name))
    }

    #[track_caller]
    pub fn cell(&self, track: &str, scene: &str) -> Focus {
        Focus::Clip { track: self.track_named(track), scene: self.scene_named(scene) }
    }

    /// The song's square, over the scenes' names.
    #[track_caller]
    pub fn corner(&self) -> Focus {
        self.shown_place_of_arrange(Focus::Corner)
    }

    /// The `+` after the melodic tracks, beside their names or on a scene's row.
    #[track_caller]
    pub fn add_melodic_track_place(&self, scene: Option<&str>) -> Focus {
        let scene = scene.map(|name| self.scene_named(name));
        self.shown_place_of_arrange(Focus::AddTrack { is_drums: false, scene })
    }

    /// The `+` after the drum tracks, beside their names or on a scene's row.
    #[track_caller]
    pub fn add_drum_track_place(&self, scene: Option<&str>) -> Focus {
        let scene = scene.map(|name| self.scene_named(name));
        self.shown_place_of_arrange(Focus::AddTrack { is_drums: true, scene })
    }

    /// The `+` under the scenes.
    #[track_caller]
    pub fn add_scene_place(&self) -> Focus {
        self.shown_place_of_arrange(Focus::AddScene)
    }

    #[track_caller]
    fn shown_place_of_arrange(&self, place: Focus) -> Focus {
        self.place_target(&place);
        place
    }

    #[track_caller]
    pub fn click_track(&mut self, name: &str, clicks: UiClickCount) {
        self.click_place(&self.track_header(name), clicks);
    }

    #[track_caller]
    pub fn click_scene(&mut self, name: &str, clicks: UiClickCount) {
        self.click_place(&self.scene_header(name), clicks);
    }

    #[track_caller]
    pub fn click_cell(&mut self, track: &str, scene: &str, clicks: UiClickCount) {
        self.click_place(&self.cell(track, scene), clicks);
    }

    /// Open a track's Instrument page from Arrange, by a double click on its header and a click on its instrument on the
    /// line over the page.
    #[track_caller]
    pub fn open_instrument(&mut self, track: &str) {
        self.click_track(track, UiClickCount::Double);
        self.click_context(PageName::INSTRUMENT);
    }

    /// Open a clip's page from Arrange by a double click, then its tab Settings.
    #[track_caller]
    pub fn open_clip_settings(&mut self, track: &str, scene: &str) {
        self.click_cell(track, scene, UiClickCount::Double);
        self.click(MSG_SETTINGS_TAB, UiClickCount::Single);
    }

    /// The clip in a track's column on a scene's row of Arrange; none where the cell is empty.
    #[track_caller]
    pub fn clip(&self, track: &str, scene: &str) -> Option<&UiClipSummary> {
        let (track, scene) = (self.track_named(track), self.scene_named(scene));
        self.arrange()?.clip_at(track, scene)
    }

    /// Click the play button of the song's square, of a scene or of a clip.
    #[track_caller]
    pub fn click_play_button(&mut self, place: &Focus) {
        let names = || self.place_names();
        let button =
            expect_shown(self.play_button(place), "play button of", &format!("{place:?}"), names);
        self.click_target(button, UiClickCount::Single);
    }

    fn play_button(&self, place: &Focus) -> Option<UiTargetId> {
        match place {
            Focus::Corner => self.arrange().map(|arrange| arrange.corner.play),
            Focus::SceneHeader(id) => self.row_of(*id).map(|row| row.header.play),
            Focus::Clip { track, scene } => {
                self.arrange()?.clip_at(*track, *scene).map(|clip| clip.play)
            }
            _ => None,
        }
    }

    /// What the light of a box of Arrange says now: the song's square's, a track's, a scene's or a clip's.
    #[track_caller]
    pub fn light(&self, place: &Focus) -> UiLightReading {
        let light = self.light_id(place);
        let reading = self.lights().lights.into_iter().find(|reading| Some(reading.light) == light);
        expect_shown(reading, "light of", &format!("{place:?}"), || self.place_names())
    }

    fn light_id(&self, place: &Focus) -> Option<UiLightId> {
        match place {
            Focus::Corner => self.arrange().map(|arrange| arrange.corner.light),
            Focus::TrackHeader(id) => self.header_of(*id).map(|header| header.light),
            Focus::SceneHeader(id) => self.row_of(*id).map(|row| row.header.light),
            Focus::Clip { track, scene } => {
                self.arrange()?.clip_at(*track, *scene).map(|clip| clip.light)
            }
            _ => None,
        }
    }
}
