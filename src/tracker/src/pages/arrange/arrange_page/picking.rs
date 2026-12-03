// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Picks a line of a cell's details on Arrange, and opens, adds or removes what it names.

use llamatron_model::file::data::Data;
use llamatron_names::file_format::{ClipSlotSetting, SceneSetting};

use super::{ArrangePage, CELL_PADDING};
use crate::fields::field_page::FieldPage;
use crate::fields::settings_target::ClipRef;
use crate::page_core::app::{App, TrackSide};
use crate::pages::arrange::arrange_tabs::chain_names;
use crate::pages::arrange::details::{
    details_layout, CellPlace, DetailLine, DetailsLayout, Target,
};
use crate::pages::arrange::track_sides::{track_page, track_sides, SideCursor};
use crate::pages::generators::chain_editor::ChainEditor;
use crate::pages::list_page::ListPage;
use crate::pages::one_row_editor::OneRowEditor;
use crate::pages::set::groove_editor::GrooveEditor;
use crate::pages::set::instrument::InstrumentEditor;
use crate::pages::set::scale_page::ScalePage;

impl ArrangePage {
    pub fn grab_circles(app: &App, index: usize, track: &str, other: &str) -> bool {
        let circle = app.document.grab_circle(index, track, other);
        circle.is_some()
    }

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
        use llamatron_names::file_format::Section;
        let instrument_side = TrackSide::Instrument;
        match target.kind {
            Section::CHAINS => {
                app.show_page(Box::new(ListPage::new(ChainEditor { name: target.name })));
            }
            Section::SCALES => {
                app.show_page(Box::new(FieldPage::new(ScalePage { name: target.name })));
            }
            Section::GROOVES => {
                app.show_page(Box::new(OneRowEditor::new(GrooveEditor {
                    name: target.name,
                })));
            }
            Section::INSTRUMENTS if track_sides(app, &target.name, instrument_side).is_some() => {
                let page = track_page(app, &target.name, instrument_side, SideCursor::InSide);
                app.show_page(page);
            }
            Section::INSTRUMENTS => {
                app.show_page(Box::new(FieldPage::new(InstrumentEditor {
                    name: target.name,
                })));
            }
            // Only the line that adds a chain is left, and a different key acts on it.
            _ => {}
        }
    }

    pub(super) fn add_cell_chain(&self, app: &mut App) {
        use crate::fields::settings_target::{GeneratorHolder, SceneRef, TrackRef};
        use crate::pages::generators::generator_list_page::ask_to_add;
        let Some(cell) = self.cursor_cell(app) else {
            return;
        };
        let holder = match cell {
            CellPlace::Track(name) => GeneratorHolder::Track(TrackRef { name }),
            CellPlace::Scene(index) => GeneratorHolder::Scene(SceneRef { index }),
            CellPlace::Clip(scene, track) => GeneratorHolder::Clip(ClipRef { scene, track }),
        };
        let moves_cursor = false;
        ask_to_add(app, holder, moves_cursor);
    }

    pub(super) fn remove_cell_chain(&self, app: &mut App, place: usize) {
        use llamatron_names::file_format::TrackSetting;
        let Some(cell) = self.cursor_cell(app) else {
            return;
        };
        let setting = match cell {
            CellPlace::Track(_) => TrackSetting::CHAINS,
            CellPlace::Scene(_) => SceneSetting::CHAINS,
            CellPlace::Clip(..) => ClipSlotSetting::CHAINS,
        };
        let song_name = app.document.current_song_name().to_string();
        let song = app.document.song();
        let written = match &cell {
            CellPlace::Track(name) => song
                .track(name)
                .and_then(|track| track.stored_value(setting)),
            CellPlace::Scene(index) => song
                .scenes()
                .get(*index)
                .and_then(|scene| scene.stored_value(setting)),
            CellPlace::Clip(index, track) => {
                Self::clip(app, *index, track).and_then(|clip| clip.stored_value(setting))
            }
        };
        let mut names = chain_names(written);
        if place >= names.len() {
            return;
        }
        names.remove(place);
        let value =
            (!names.is_empty()).then(|| Data::List(names.into_iter().map(Data::Text).collect()));
        app.document.change_set(|setlist| {
            if let Some(song) = setlist.song_mut(&song_name) {
                match &cell {
                    CellPlace::Track(name) => song.set_track_written(name, setting, value),
                    CellPlace::Scene(index) => song.set_scene_written(*index, setting, value),
                    CellPlace::Clip(index, track) => {
                        song.set_clip_written(*index, track, setting, value);
                    }
                }
            }
        });
    }

    pub(super) fn details_at_cursor(&self, app: &App, layout: &DetailsLayout) -> Vec<DetailLine> {
        match self.cursor_cell(app) {
            Some(CellPlace::Track(name)) => Self::tracks(app)
                .iter()
                .position(|track| *track == name)
                .map_or(Vec::new(), |place| layout.track_details[place].clone()),
            Some(CellPlace::Scene(index)) => layout.scene_details[index].clone(),
            Some(CellPlace::Clip(index, track)) => layout
                .clip_details
                .get(&(index, track))
                .cloned()
                .unwrap_or_default(),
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
        self.details_at_cursor(app, &layout)
            .get(place)
            .and_then(|line| line.target.clone())
    }
}
