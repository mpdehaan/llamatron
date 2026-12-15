// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Picks a line of a cell's details on Arrange, and opens, adds or removes what it names.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::{clip, scene, track};
use llamatron_session::document::addresses::{ClipRef, SceneRef, TrackRef};

use super::{ArrangePage, CELL_PADDING};
use crate::fields::field_page::FieldPage;
use crate::fields::settings_target::LayoutObjectTarget as _;
use crate::page_core::app::TrackSide;
use crate::pages::arrange::details::{
    details_layout, CellPlace, DetailLine, DetailsLayout, Target, LISTED_GENERATOR,
};
use crate::pages::arrange::track_sides::{track_page, SideCursor};
use crate::pages::generators::generators_page::editor_of;
use crate::pages::one_row_editor::OneRowEditor;
use crate::pages::set::groove_editor::GrooveEditor;
use crate::pages::set::scale_page::ScalePage;
use crate::prelude::*;

impl ArrangePage {
    pub(super) fn start_picking(&mut self, app: &App) {
        self.locked = true;
        self.picked = (!self.pickable(app).is_empty()).then_some(0);
        if !Self::shows_details(app) {
            self.opened = self.cursor_cell(app);
        }
    }

    pub(super) fn stop_picking(&mut self) {
        self.locked = false;
        self.picked = None;
        self.opened = None;
    }

    pub(super) fn open_target(&self, app: &mut App, target: Target) {
        use llamatron_model::file::constants::file_format::{SetSectionWords, TrackWords};
        match target.kind {
            LISTED_GENERATOR => {
                let kind = app.session.document.generator_kind_of(&target.name);
                if let Some(editor) = kind.and_then(|kind| editor_of(kind.kind, &target.name)) {
                    app.show_page(editor);
                }
            }
            SetSectionWords::SCALES => {
                app.show_page(Box::new(FieldPage::new(ScalePage { name: target.name })));
            }
            SetSectionWords::GROOVES => {
                app.show_page(Box::new(OneRowEditor::new(GrooveEditor { name: target.name })));
            }
            TrackWords::INSTRUMENT => {
                let side = TrackSide::Instrument;
                app.show_page(track_page(app, &target.name, side, SideCursor::InSide));
            }
            // Only the line that adds a generator is left, and a different key acts on it.
            _ => {}
        }
    }

    pub(super) fn add_cell_generator(&self, app: &mut App) {
        use llamatron_session::document::addresses::GeneratorOwner;

        use crate::pages::generators::generator_list_page::{ask_to_add, AfterAdding};
        let Some(cell) = self.cursor_cell(app) else {
            return;
        };
        let holder = match cell {
            CellPlace::Track(name) => GeneratorOwner::Track(TrackRef { name }),
            CellPlace::Scene(index) => GeneratorOwner::Scene(SceneRef { index }),
            CellPlace::Clip(scene, track) => GeneratorOwner::Clip(ClipRef { scene, track }),
        };
        ask_to_add(app, holder, AfterAdding::CursorStays);
    }

    /// Takes a generator out of a track's list, by its place, through the track's own setter.
    fn remove_track_generator(&self, app: &mut App, track: &str, place: usize) {
        let held =
            app.session.document.song().track(track).map(|held| held.get(&track::GENERATORS));
        let mut names = held.unwrap_or_default();
        if place >= names.len() {
            return;
        }
        names.remove(place);
        let kept = Some(names).filter(|names| !names.is_empty());
        TrackRef::named(track).change(app, |held| held.set(&track::GENERATORS, kept));
    }

    /// Takes a generator out of a scene's list, by its place, through the scene's own setter.
    fn remove_scene_generator(&self, app: &mut App, index: usize, place: usize) {
        let Some(mut names) = app
            .session
            .document
            .song()
            .scenes()
            .get(index)
            .map(|scene| scene.get(&scene::GENERATORS))
        else {
            return;
        };
        if place >= names.len() {
            return;
        }
        names.remove(place);
        SceneRef { index }.change(app, |scene| scene.set(&scene::GENERATORS, Some(names)));
    }

    pub(super) fn remove_cell_generator(&self, app: &mut App, place: usize) {
        let Some(cell) = self.cursor_cell(app) else {
            return;
        };
        match cell {
            CellPlace::Track(name) => self.remove_track_generator(app, &name, place),
            CellPlace::Scene(index) => self.remove_scene_generator(app, index, place),
            CellPlace::Clip(scene, track) => {
                self.remove_clip_generator(app, &ClipRef { scene, track }, place);
            }
        }
    }

    /// Takes a generator out of a clip's list, by its place, through the clip's own setter.
    fn remove_clip_generator(&self, app: &mut App, clip: &ClipRef, place: usize) {
        let held = Self::clip(app, clip.scene, &clip.track);
        let mut names = held.map(|held| held.get(&clip::GENERATORS)).unwrap_or_default();
        if place >= names.len() {
            return;
        }
        names.remove(place);
        let kept = Some(names).filter(|names| !names.is_empty());
        clip.change(app, |held| held.set(&clip::GENERATORS, kept));
    }

    pub(super) fn details_at_cursor(&self, app: &App, layout: &DetailsLayout) -> Vec<DetailLine> {
        match self.cursor_cell(app) {
            Some(CellPlace::Track(name)) => Self::tracks(app)
                .iter()
                .position(|track| *track == name)
                .map_or(Vec::new(), |place| layout.track_details[place].clone()),
            Some(CellPlace::Scene(index)) => layout.scene_details[index].clone(),
            Some(CellPlace::Clip(index, track)) => {
                layout.clip_details.get(&(index, track)).cloned().unwrap_or_default()
            }
            None => Vec::new(),
        }
    }

    pub(super) fn pickable(&self, app: &App) -> Vec<usize> {
        let layout = details_layout(app, &CELL_PADDING);
        self.details_at_cursor(app, &layout)
            .iter()
            .enumerate()
            .filter(|(_, line)| line.target.is_some())
            .map(|(place, _)| place)
            .collect()
    }

    pub(super) fn is_picking(&self, app: &App) -> bool {
        self.locked && self.cursor_cell(app).is_some()
    }

    pub(super) fn picked_line(&self, app: &App) -> Option<usize> {
        if !self.is_picking(app) {
            return None;
        }
        let pickable = self.pickable(app);
        let picked = self.picked?.min(pickable.len().checked_sub(1)?);
        pickable.get(picked).copied()
    }

    pub(super) fn picked_target(&self, app: &App) -> Option<Target> {
        let place = self.picked_line(app)?;
        let layout = details_layout(app, &CELL_PADDING);
        self.details_at_cursor(app, &layout).get(place).and_then(|line| line.target.clone())
    }
}
