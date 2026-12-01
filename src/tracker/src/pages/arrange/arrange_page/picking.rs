// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Picking in Arrange's details view: a cell's chains and generators opened, added and removed, and the grab circles.

use super::{
    details_layout, App, ArrangePage, CellPlace, ClipSlotSetting, Data, DetailLine, DetailsLayout,
    SceneSetting, Target, ROOMS,
};
use crate::pages::arrange::arrange_tabs::chain_names;
use crate::pages::field_page::FieldPage;
use crate::pages::generators::chain_editor::ChainEditor;
use crate::pages::list_page::ListPage;
use crate::pages::one_row_editor::OneRowEditor;
use crate::pages::set::groove_editor::GrooveEditor;
use crate::pages::set::instrument::InstrumentEditor;
use crate::pages::set::scale_page::ScalePage;

impl ArrangePage {
    /// Whether a clip on a track of a scene grabbing from another track would go round in a circle: the other's clip there
    /// grabbing, on and on, from the track itself.
    pub fn grab_circles(app: &App, index: usize, track: &str, other: &str) -> bool {
        Self::grab_circle(app, index, track, other).is_some()
    }

    /// The circle a clip on a track of a scene grabbing from another track would make, the tracks in order from the track
    /// itself back to it, or None where the grabs end without coming back.
    pub fn grab_circle(app: &App, index: usize, track: &str, other: &str) -> Option<Vec<String>> {
        let mut circle = vec![track.to_string(), other.to_string()];
        let mut current = other.to_string();
        while let Some(next) = Self::clip(app, index, &current)
            .and_then(|clip| clip.get_written(ClipSlotSetting::GRAB_TRACK))
            .and_then(Data::as_str)
        {
            if next == track {
                circle.push(track.to_string());
                return Some(circle);
            }
            if circle.iter().any(|each| each == next) {
                return None;
            }
            circle.push(next.to_string());
            current = next.to_string();
        }
        None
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

    /// Open the page of what a picked line names: a chain's, a scale's, a groove's or an instrument's.
    pub(super) fn open_target(&self, app: &mut App, target: Target) {
        use llamatron_model::schema::tables::file_format::Section;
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
            Section::INSTRUMENTS => {
                app.show_page(Box::new(FieldPage::new(InstrumentEditor {
                    name: target.name,
                })));
            }
            // The Add chain line is answered by its own key, so no other kind of line comes here.
            _ => {}
        }
    }

    /// Ask for one of the set's generators and add it to the cursor's cell alone, after the ones it runs.
    pub(super) fn add_cell_chain(&self, app: &mut App) {
        use crate::pages::arrange::holder::Holder;
        use crate::pages::generators::generator_list_page::ask_to_add;
        let Some(cell) = self.cursor_cell(app) else {
            return;
        };
        let holder = match cell {
            CellPlace::Track(name) => Holder::Track(name),
            CellPlace::Scene(index) => Holder::Scene(index),
            CellPlace::Clip(index, track) => Holder::Clip(index, track),
        };
        // Arrange's details stay where they are: the cursor is not put on the generator added.
        let puts_cursor = false;
        ask_to_add(app, holder, puts_cursor);
    }

    /// Take a chain out of the cursor's cell alone, the chain staying in the set.
    pub(super) fn remove_cell_chain(&self, app: &mut App, place: usize) {
        use llamatron_model::schema::tables::file_format::TrackSetting;
        let Some(cell) = self.cursor_cell(app) else {
            return;
        };
        let setting = match cell {
            CellPlace::Track(_) => TrackSetting::CHAINS,
            CellPlace::Scene(_) => SceneSetting::CHAINS,
            CellPlace::Clip(..) => ClipSlotSetting::CHAINS,
        };
        let song_name = app.document.get_current_song_name().to_string();
        let song = app.document.song();
        let written = match &cell {
            CellPlace::Track(name) => song
                .get_track(name)
                .and_then(|track| track.get_written(setting)),
            CellPlace::Scene(index) => song
                .scenes()
                .get(*index)
                .and_then(|scene| scene.get_written(setting)),
            CellPlace::Clip(index, track) => {
                Self::clip(app, *index, track).and_then(|clip| clip.get_written(setting))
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
            if let Some(song) = setlist.get_song_mut(&song_name) {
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

    /// The details of the cell the cursor is on, whether or not they show.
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

    /// The places among the cursor's cell's lines of the lines that name something.
    pub(super) fn pickable(&self, app: &App) -> Vec<usize> {
        let layout = details_layout(app, &ROOMS);
        self.details_at_cursor(app, &layout)
            .iter()
            .enumerate()
            .filter(|(_, line)| line.target.is_some())
            .map(|(place, _)| place)
            .collect()
    }

    /// Whether Tab has locked into the cursor's cell, which a cell gone away ends.
    pub(super) fn picking(&self, app: &App) -> bool {
        self.locked && self.cursor_cell(app).is_some()
    }

    /// The place among the cursor's cell's lines of the one picked, which is drawn in brackets.
    pub(super) fn picked_line(&self, app: &App) -> Option<usize> {
        if !self.picking(app) {
            return None;
        }
        let pickable = self.pickable(app);
        let picked = self.picked?.min(pickable.len().checked_sub(1)?);
        pickable.get(picked).copied()
    }

    pub(super) fn picked_target(&self, app: &App) -> Option<Target> {
        let place = self.picked_line(app)?;
        let layout = details_layout(app, &ROOMS);
        self.details_at_cursor(app, &layout)
            .get(place)
            .and_then(|line| line.target.clone())
    }
}
