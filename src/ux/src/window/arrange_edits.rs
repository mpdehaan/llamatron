// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's edits by keys, as Arrange makes them, each through the session and one undo step: scenes,
//! tracks and clips added, inserted, copied, deleted and renamed, a clip's pattern chosen or made, and
//! tracks muted and soloed. A question an edit asks is a subwindow over the glass; a refusal shows in the status, or
//! in a subwindow where it has a title. The Edit menu's edits are in `arrange_clipboard`.

use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::addresses::TrackRef;
use llamatron_model::commands::operation::Target;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::fracturing::FracturedClips;
use llamatron_model::objects::ids::{SceneId, TrackId};
use llamatron_model::objects::track;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::clipboard::arranged;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;

use crate::description::details::UiFieldSubject;
use crate::window::UiWindow;

impl UiWindow {
    /// The place Arrange's cursor is on; none on any other page, which it never describes, since the actions' standing
    /// asks it on every key.
    pub(crate) fn arrange_place(&self) -> Option<Focus> {
        (*self.page_address() == PageAddress::Arrange).then(|| self.page_cursor_place()).flatten()
    }

    /// The track of the column Arrange's cursor is on: its header's or a cell's.
    pub(crate) fn cursor_track(&self) -> Option<TrackId> {
        self.arrange_place()?.column_track()
    }

    /// The half of a track's header Arrange's cursor is on, so that a header an edit puts the cursor on keeps it; the
    /// upper where the cursor is on no header.
    pub(crate) fn cursor_half(&self) -> TrackHalf {
        match self.arrange_place() {
            Some(Focus::TrackHeader { half, .. }) => half,
            _ => TrackHalf::Track,
        }
    }

    /// The cell Arrange's cursor is on, by its scene's place and its track.
    pub(crate) fn cursor_cell(&self) -> Option<(usize, TrackId)> {
        match self.arrange_place()? {
            Focus::Clip { track, scene } => Some((self.scene_index(scene)?, track)),
            _ => None,
        }
    }

    /// Whether the cell under Arrange's cursor holds a clip; none off a cell.
    pub(crate) fn is_on_clip(&self) -> Option<bool> {
        let (scene, track) = self.cursor_cell()?;
        Some(self.session.document.song().scenes().get(scene)?.clip_slot(track).is_some())
    }

    /// The clips Arrange's cursor points at: a clip's cell, the clips of a scene or a track by its header, or on the
    /// corner the song's; none on a cell without a clip or anywhere else.
    pub(crate) fn clips_under_cursor(&self) -> Option<FracturedClips> {
        let place = self.arrange_place()?;
        if place == Focus::Corner {
            return Some(FracturedClips::Song);
        }
        if self.is_on_clip() == Some(false) {
            return None;
        }
        arranged(&place).map(FracturedClips::At)
    }

    /// Whether Arrange's cursor points at clips, as `clips_under_cursor` reads them.
    pub(crate) fn is_on_clips(&self) -> bool {
        self.clips_under_cursor().is_some()
    }

    /// The scene of the row Arrange's cursor is on, its header or a cell; none on any other row, a new scene then going
    /// last.
    pub(crate) fn scene_under_cursor(&self) -> Option<SceneId> {
        match self.arrange_place()? {
            Focus::SceneHeader(scene)
            | Focus::Clip { scene, .. }
            | Focus::AddTrack { scene: Some(scene), .. } => Some(scene),
            _ => None,
        }
    }

    /// The place of a new track: after the track whose header Arrange's cursor is on, or last from a group's `+`, among
    /// the drum tracks or not as that track or group is; none anywhere else.
    pub(crate) fn new_track_place(&self) -> Option<Target> {
        match self.arrange_place()? {
            Focus::AddTrack { is_drums, .. } => Some(Target::NewTrack { after: None, is_drums }),
            Focus::TrackHeader { track, .. } => {
                let is_drums = self.session.document.song().track_type(track).is_drum();
                Some(Target::NewTrack { after: Some(track), is_drums })
            }
            _ => None,
        }
    }

    /// The track or scene whose header Arrange's cursor is on.
    pub(crate) fn cursor_item(&self) -> Option<ListedItem> {
        listed_item_of(&self.arrange_place()?)
    }

    /// Mute, or unmute, the track of the column the cursor is in, as its Mute field does.
    pub(crate) fn switch_mute(&mut self) {
        let Some(id) = self.cursor_track() else { return };
        let mute = UiFieldSubject::setting(&TrackRef { id }.shared(), track::MUTE.id());
        self.change_field(&mute, FieldEdit::Flip);
    }
}

/// The track or scene a header of Arrange stands for; none for any other place.
pub(crate) fn listed_item_of(place: &Focus) -> Option<ListedItem> {
    arranged(place)?.listed_item()
}
