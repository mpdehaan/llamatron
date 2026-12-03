// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Inserts, copies and deletes tracks on Arrange.

use llamatron_model::file::data::Data;
use llamatron_model::objects::edits::NewTrack;
use llamatron_model::objects::track_kind::TrackKind;
use llamatron_names::file_format::{ClipSlotSetting, Section};
use llamatron_names::fill;
use llamatron_strings::{errors, messages, named, names};

use super::grid_cursor::{GridColumn, GridCursor, GridRow};
use super::ArrangePage;
use crate::dialogs::{ChoiceDialog, MessageDialog, Pick};
use crate::fields::setting_specs::track::{fluidsynth_full, kind_name};
use crate::page_core::app::App;
use crate::pages::arrange::arrange_page::edits::{ask_how_patterns_copy, confirm_delete};

/// Switch off the instrument of a track just copied, and say so, if FluidSynth has no channel for it.
fn silence_past_fluidsynth(app: &mut App, track: &str) {
    if app.document.silence_past_fluidsynth(track) {
        app.refuse(&fluidsynth_full(errors::ERR_NO_FLUIDSYNTH_CHANNEL));
    }
}

impl ArrangePage {
    fn new_track_name(app: &App, drum: bool) -> String {
        let word = if drum {
            names::MSG_NEW_DRUM_TRACK_WORD
        } else {
            names::MSG_NEW_MAIN_TRACK_WORD
        };
        llamatron_model::objects::naming::new_track_name(word, &Self::tracks(app))
    }

    pub(super) fn insert_track(&self, app: &mut App) {
        let (drum, place) = match (self.plus_under_cursor(app), self.cursor_track(app)) {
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
        if drum {
            Self::ask_drum_kind(app, place);
        } else {
            Self::insert_track_of_kind(app, TrackKind::Normal, place);
        }
    }

    fn ask_drum_kind(app: &mut App, place: Option<usize>) {
        let kinds = [TrackKind::Drum, TrackKind::Kit];
        let picks = kinds.map(|kind| Pick::of(kind_name(kind), kind)).to_vec();
        let first = 0;
        let dialog = ChoiceDialog::running(
            messages::MSG_NEW_DRUM_TRACK_TITLE,
            picks,
            first,
            move |app: &mut App, kind: &TrackKind| Self::insert_track_of_kind(app, *kind, place),
        );
        app.show_dialog(Box::new(dialog));
    }

    fn insert_track_of_kind(app: &mut App, kind: TrackKind, place: Option<usize>) {
        let name = Self::new_track_name(app, kind.is_drum());
        let track = NewTrack {
            name: &name,
            place,
            kind,
        };
        if let Err(problem) = app.document.add_track(&track) {
            app.refuse(&problem);
            return;
        }
        if let Some(place) = Self::place_of(app, &name) {
            let header = GridCursor {
                row: GridRow::Header,
                column: GridColumn::Place(place),
            };
            app.cursor_to(&header.to_text());
        }
    }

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
                silence_past_fluidsynth(app, &copy);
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

    pub(super) fn delete_track(&self, app: &mut App) {
        let Some(name) = self.cursor_track(app) else {
            return;
        };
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
