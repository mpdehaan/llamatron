// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's edits by keys, as the tracker's Arrange makes them, each through the session and one undo step: scenes,
//! tracks and clips added, inserted, copied, deleted and renamed, a clip's pattern chosen or made, and
//! tracks muted and soloed. A question the tracker asks in a dialog is a subwindow over the glass; a refusal shows in
//! the status, or in a subwindow where the tracker's is a dialog. The Edit menu's edits are in `arrange_clipboard`.

use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::listed_item::{ListedItem, RENAME};
use llamatron_model::addresses::TrackRef;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::scene::new_scene::INSERT_SCENE;
use llamatron_model::objects::song::clipboard::ArrangePlace;
use llamatron_model::objects::song::{ADD_TRACK, FRACTURE};
use llamatron_model::objects::track;
use llamatron_model::objects::track::solo::SOLO_TRACK;

use crate::description::page::UiPageDescription;
use crate::window::arrange_clipboard::arranged;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::page_address::UiPageAddress;
use crate::window::UiWindow;

impl UiWindow {
    /// The place Arrange's cursor is on; none on any other page, which it never describes, since the actions' standing
    /// asks it on every key.
    pub(crate) fn arrange_place(&self) -> Option<UiCursorPlace> {
        if *self.page_address() != UiPageAddress::Arrange {
            return None;
        }
        let page = self.describe_page();
        matches!(*page, UiPageDescription::Arrange(_)).then(|| page.cursor_place()).flatten()
    }

    /// The scene of the row Arrange's cursor is on, by its place: its header's or a cell's.
    pub(crate) fn cursor_scene(&self) -> Option<usize> {
        match self.arrange_place()? {
            UiCursorPlace::SceneHeader(scene) | UiCursorPlace::Clip { scene, .. } => {
                self.scene_index(scene)
            }
            _ => None,
        }
    }

    /// The track of the column Arrange's cursor is on: its header's or a cell's.
    pub(crate) fn cursor_track(&self) -> Option<TrackId> {
        match self.arrange_place()? {
            UiCursorPlace::TrackHeader(track) | UiCursorPlace::Clip { track, .. } => Some(track),
            _ => None,
        }
    }

    /// The cell Arrange's cursor is on, by its scene's place and its track.
    pub(crate) fn cursor_cell(&self) -> Option<(usize, TrackId)> {
        match self.arrange_place()? {
            UiCursorPlace::Clip { track, scene } => Some((self.scene_index(scene)?, track)),
            _ => None,
        }
    }

    /// Whether the cell under Arrange's cursor holds a clip; none off a cell.
    pub(crate) fn is_on_clip(&self) -> Option<bool> {
        let (scene, track) = self.cursor_cell()?;
        Some(self.session.document.song().scenes().get(scene)?.clip_slot(track).is_some())
    }

    /// One undo step made of what an edit changed, the cursor put on a place where it gives one.
    pub(crate) fn finish_edit(&mut self, cursor: Option<UiCursorPlace>) {
        self.record_edit();
        if cursor.is_some() {
            self.trail.top_mut().cursor = cursor;
        }
    }

    /// Insert a scene after the row the cursor is on, or last from the row that adds one, the cursor on its header.
    pub(crate) fn insert_scene(&mut self) {
        let after = match self.arrange_place() {
            Some(UiCursorPlace::SceneHeader(scene) | UiCursorPlace::Clip { scene, .. }) => {
                Some(scene)
            }
            _ => None,
        };
        self.run_operation(&INSERT_SCENE, Request::new(Target::NewScene { after }));
    }

    /// Add a track: after the track whose header the cursor is on, or last from a group's `+`; among the drum tracks,
    /// after asking whether it is a drum or a kit.
    pub(crate) fn insert_track(&mut self) {
        let target = match self.arrange_place() {
            Some(UiCursorPlace::AddTrack { is_drums }) => {
                Target::NewTrack { after: None, is_drums }
            }
            Some(UiCursorPlace::TrackHeader(track)) => {
                let is_drums = self.session.document.song().track_type(track).is_drum();
                Target::NewTrack { after: Some(track), is_drums }
            }
            _ => return,
        };
        self.run_operation(&ADD_TRACK, Request::new(target));
    }

    /// The track or scene whose header Arrange's cursor is on.
    pub(crate) fn cursor_item(&self) -> Option<ListedItem> {
        listed_item_of(&self.arrange_place()?)
    }

    /// Mute, or unmute, the track of the column the cursor is in, as its Mute field does.
    pub(crate) fn switch_mute(&mut self) {
        let Some(id) = self.cursor_track() else { return };
        let rows = TrackRef { id };
        let document = &mut self.session.document;
        match document.change_set_in(|scope| rows.edit(scope, track::MUTE.id(), FieldEdit::Flip)) {
            Ok(()) => self.finish_edit(None),
            Err(refusal) => self.show_refusal(refusal),
        }
    }

    /// Solo, or unsolo, the track of the column the cursor is in; only one track is soloed at a time.
    pub(crate) fn switch_solo(&mut self) {
        if let Some(track) = self.cursor_track() {
            let is_playing = self.session.transport.is_playing();
            let place = ArrangePlace::Track(track);
            self.run_operation(&SOLO_TRACK, Request::new(Target::Arranged { place, is_playing }));
        }
    }

    /// Give every clip of the song a pattern of its own, after asking.
    pub(crate) fn ask_fracture(&mut self) {
        self.run_operation(&FRACTURE, Request::new(Target::Song));
    }

    /// Rename the track or scene whose header the cursor is on.
    pub(crate) fn ask_rename(&mut self) {
        if let Some(item) = self.cursor_item() {
            self.run_on_listed(&RENAME, item);
        }
    }
}

/// The track or scene a header of Arrange stands for; none for any other place.
pub(crate) fn listed_item_of(place: &UiCursorPlace) -> Option<ListedItem> {
    arranged(place)?.listed_item()
}
