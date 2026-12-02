// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Arrange page's edits of a track: a new one, a copy and a removal.

use llamatron_model::file::data::Data;
use llamatron_model::objects::edits::NewTrack;
use llamatron_names::file_format::{ClipSlotSetting, Section};
use llamatron_names::fill;
use llamatron_strings::{errors, messages, named, names};

use super::grid_cursor::{GridColumn, GridCursor, GridRow};
use super::ArrangePage;
use crate::dialogs::MessageDialog;
use crate::page_core::app::App;
use crate::pages::arrange::arrange_page::edits::{ask_how_patterns_copy, confirm_delete};
use crate::preferences::track_instrument::for_new_track;

impl ArrangePage {
    /// The name for a new track of a kind, main1 or drum1 and counting up, which its settings page renames.
    fn new_track_name(app: &App, drum: bool) -> String {
        let word = if drum {
            names::MSG_NEW_DRUM_TRACK_WORD
        } else {
            names::MSG_NEW_MAIN_TRACK_WORD
        };
        llamatron_model::objects::naming::new_track_name(word, &Self::tracks(app))
    }

    /// Insert a track of the cursor's track's kind after it, or a group's first track from its +, with an instrument of its
    /// own, and move onto its name.
    pub(super) fn insert_track(&mut self, app: &mut App) {
        let (drum, place) = match (self.plus_here(app), self.cursor_track(app)) {
            (Some(drum), _) => (drum, None),
            (None, Some(track)) => {
                let after = app
                    .document
                    .song()
                    .tracks()
                    .iter()
                    .position(|(name, _)| *name == track)
                    .map(|at| at + 1);
                (Self::is_drum_track(app, &track), after)
            }
            (None, None) => return,
        };
        let name = Self::new_track_name(app, drum);
        let instrument = for_new_track(&app.preferences, app.fluidsynth_installed, drum);
        let track = NewTrack {
            name: &name,
            place,
            drum,
        };
        let added = app.document.add_track_with_instrument(&track, instrument);
        if let Err(problem) = added {
            app.refuse(&problem);
            return;
        }
        self.cursor.row = GridRow::Header;
        if let Some(place) = Self::place_of(app, &name) {
            self.cursor.column = GridColumn::Place(place);
        }
    }

    /// Ask whether a copy of the cursor's track shares its patterns or gets copies of them, then put the copy to its right
    /// with its clips and move onto it.
    pub(super) fn copy_track(&self, app: &mut App) {
        let Some(name) = self.cursor_track(app) else {
            return;
        };
        let title = named(
            messages::MSG_COPY_TRACK_TITLE,
            &[(fill::NAME, name.as_str().into())],
        );
        let copy_at = GridCursor {
            row: self.cursor.row,
            column: self.cursor.column.right(),
        };
        ask_how_patterns_copy(
            app,
            &title,
            Box::new(move |app: &mut App, own: bool| {
                let copy = match app.document.copy_named(Section::TRACKS, &name) {
                    Ok(copy) => copy,
                    Err(problem) => return app.refuse(&problem),
                };
                // The copy plays a copy of the instrument, so that the two can be changed apart.
                if let Err(problem) = app.document.give_track_own_instrument(&copy) {
                    return app.refuse(&problem);
                }
                if own {
                    let clips: Vec<(usize, String)> = app
                        .document
                        .song()
                        .scenes()
                        .iter()
                        .enumerate()
                        .filter(|(_, scene)| scene.clip_slot(&copy).is_some())
                        .map(|(index, _)| (index, copy.clone()))
                        .collect();
                    ArrangePage::edited(app, |document| document.give_own_patterns(&clips));
                }
                app.cursor_to(&copy_at.to_text());
            }),
        );
    }

    /// Delete the cursor's track after asking, saying how many clips go with it and how many clips grabbing from it stop;
    /// never the last main track or the last drum track.
    pub(super) fn delete_track(&self, app: &mut App) {
        let Some(name) = self.cursor_track(app) else {
            return;
        };
        // A song keeps a main track and a drum track, so that each kind always has a track to insert after.
        let drum = Self::is_drum_track(app, &name);
        if Self::tracks(app)
            .iter()
            .filter(|track| Self::is_drum_track(app, track) == drum)
            .count()
            <= 1
        {
            let lines = vec![errors::ERR_LAST_TRACK_OF_KIND_SHOWN.to_string()];
            app.show_dialog(Box::new(MessageDialog::new(
                errors::ERR_CANT_DELETE_TITLE,
                lines,
            )));
            return;
        }
        let song = app.document.song();
        let clips = song
            .scenes()
            .iter()
            .filter(|scene| scene.clip_slot(&name).is_some())
            .count();
        // A track with clips is never deleted from under the song playing it.
        if clips > 0 && app.transport.is_playing() {
            let lines = vec![errors::ERR_TRACK_PLAYING_SHOWN.to_string()];
            app.show_dialog(Box::new(MessageDialog::new(
                errors::ERR_CANT_DELETE_TITLE,
                lines,
            )));
            return;
        }
        let grabbing = song
            .scenes()
            .iter()
            .flat_map(|scene| scene.clip_slots())
            .filter(|(_, clip)| {
                clip.stored_value(ClipSlotSetting::GRAB_TRACK)
                    .and_then(Data::as_str)
                    == Some(name.as_str())
            })
            .count();
        let question = named(
            messages::MSG_DELETE_TRACK_QUESTION,
            &[(fill::NAME, name.as_str().into())],
        );
        let mut lines = Vec::new();
        if clips > 0 {
            lines.push(named(
                messages::MSG_ALSO_DELETES_CLIPS,
                &[(fill::COUNT, clips.into())],
            ));
        }
        if grabbing > 0 {
            lines.push(named(
                messages::MSG_GRABBERS_STOP,
                &[(fill::COUNT, grabbing.into())],
            ));
        }
        confirm_delete(
            app,
            &question,
            lines,
            Box::new(move |app: &mut App| {
                ArrangePage::edited(app, |document| {
                    document.delete_named(Section::TRACKS, &name)
                })
            }),
        );
    }
}
