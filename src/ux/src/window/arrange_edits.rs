// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's edits by keys, as the tracker's Arrange makes them, each through the session and one undo step: scenes,
//! tracks and clips added, inserted, copied, deleted and renamed, a clip's pattern chosen or made, and
//! tracks muted and soloed. A question the tracker asks in a dialog is a subwindow over the glass; a refusal shows in
//! the status, or in a subwindow where the tracker's is a dialog. The Edit menu's edits are in `arrange_clipboard`.

use llamatron_model::addresses::addressed::SettingRows as _;
use llamatron_model::addresses::listed_item::ListedItem;
use llamatron_model::addresses::TrackRef;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::ids::TrackId;
use llamatron_model::objects::track;
use llamatron_model::objects::track::Track;
use llamatron_model::objects::track_type::TrackType;
use llamatron_session::document::clip_slots::ArrangeCell;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::{
    MSG_DELETE_CLIP_QUESTION, MSG_FRACTURED, MSG_FRACTURE_TITLE, MSG_NEW_DRUM_TRACK_TITLE,
    MSG_NEW_PATTERN_CHOICE, MSG_NOTHING_TO_FRACTURE, MSG_PATTERN_FOR_CLIP_TITLE,
};

use crate::description::page::UiPageDescription;
use crate::subwindows::confirmation::UiConfirmation;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::field_edit::refusal_text;
use crate::window::page_address::UiPageAddress;
use crate::window::picker::{UiPicker, UiPickerSubject};
use crate::window::questions::UiQuestion;
use crate::window::UiWindow;

/// Whether a new pattern's page opens once its clip is made, as ENTER and B open it, or Arrange stays, as P leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiAfterPattern {
    OpensPattern,
    StaysOnArrange,
}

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

    /// Say in the status what an edit did, where it says anything.
    pub(crate) fn tell_said(&mut self, said: Option<String>) {
        if let Some(text) = said {
            self.tell(text);
        }
    }

    /// Ask a question in a picker over the glass, its cursor on a row.
    pub(crate) fn ask_choice(&mut self, question: UiQuestion, title: &str, rows: Vec<String>) {
        self.ask_rows(question, title, rows.into_iter().map(|row| vec![row]).collect());
    }

    /// Ask a question in a picker over the glass, a row of cells a choice, its cursor on the first.
    pub(crate) fn ask_rows(&mut self, question: UiQuestion, title: &str, rows: Vec<Vec<String>>) {
        let subject = UiPickerSubject::Question(question);
        self.open_picker(UiPicker::asking(subject, title, rows, 0));
    }

    /// A scene's header, by its place; the row that adds a scene where the song has no scene there.
    fn scene_header(&self, index: usize) -> UiCursorPlace {
        let scene = self.session.document.song().scenes().get(index);
        scene.map_or(UiCursorPlace::AddScene, |scene| UiCursorPlace::SceneHeader(scene.id()))
    }

    /// Insert a scene after the row the cursor is on, or last from the row that adds one, the cursor on its header.
    pub(crate) fn insert_scene(&mut self) {
        let index = match self.arrange_place() {
            Some(UiCursorPlace::AddScene) => self.session.document.song().scenes().len(),
            _ => self.cursor_scene().map_or(0, |scene| scene + 1),
        };
        let added = self.session.document.insert_scene(index);
        self.finish_edit(Some(UiCursorPlace::SceneHeader(added)));
    }

    /// Add a track: after the track whose header the cursor is on, or last from a group's `+`; among the drum tracks,
    /// after asking whether it is a drum or a kit.
    pub(crate) fn insert_track(&mut self) {
        let (is_drums, place) = match self.arrange_place() {
            Some(UiCursorPlace::AddTrack { is_drums }) => (is_drums, None),
            Some(UiCursorPlace::TrackHeader(track)) => {
                let is_drums = self.session.document.song().track_type(track).is_drum();
                (is_drums, self.session.document.place_after_track(track))
            }
            _ => return,
        };
        if is_drums {
            let rows = TrackType::DRUM_KINDS.map(|kind| kind.label().to_string()).to_vec();
            self.ask_choice(UiQuestion::DrumKind(place), MSG_NEW_DRUM_TRACK_TITLE, rows);
        } else {
            self.insert_track_of_kind(TrackType::Normal, place);
        }
    }

    pub(crate) fn insert_track_of_kind(&mut self, kind: TrackType, place: Option<usize>) {
        match self.session.document.insert_track(kind, place) {
            Ok(added) => self.finish_edit(Some(UiCursorPlace::TrackHeader(added))),
            Err(problem) => self.refuse(problem),
        }
    }

    /// The track or scene whose header Arrange's cursor is on.
    pub(crate) fn cursor_item(&self) -> Option<ListedItem> {
        listed_item_of(&self.arrange_place()?)
    }

    /// Ask before deleting the clip under the cursor.
    pub(crate) fn ask_delete_clip(&mut self) {
        let Some((scene, track)) = self.cursor_cell() else { return };
        let name = self.session.document.song().track_name(track);
        let title = named(MSG_DELETE_CLIP_QUESTION, &[(fill::TRACK, name.into())]);
        let question = UiQuestion::DeleteClip { scene, track };
        self.confirm(UiConfirmation::of_question(question, &title, Vec::new()));
    }

    /// The header of the scene now at a place, or of the last scene where none is.
    pub(crate) fn scene_header_near(&self, index: usize) -> UiCursorPlace {
        let last = self.session.document.song().scenes().len().saturating_sub(1);
        self.scene_header(index.min(last))
    }

    /// The header of the track now at a place in Arrange's order, or of the last where none is; the corner where no
    /// track is left.
    pub(crate) fn track_header_near(&self, at: usize) -> UiCursorPlace {
        let shown = self.tracks_shown();
        let near = shown.get(at.min(shown.len().saturating_sub(1))).copied();
        near.map_or(UiCursorPlace::Corner, UiCursorPlace::TrackHeader)
    }

    /// The tracks in Arrange's order.
    pub(crate) fn tracks_shown(&self) -> Vec<TrackId> {
        let song = self.session.document.song();
        song.shown_tracks().into_iter().map(Track::id).collect()
    }

    pub(crate) fn delete_clip(&mut self, scene: usize, track: TrackId) {
        self.session.document.remove_clip(scene, track);
        self.finish_edit(None);
    }

    /// Mute, or unmute, the track of the column the cursor is in, as its Mute field does.
    pub(crate) fn switch_mute(&mut self) {
        let Some(id) = self.cursor_track() else { return };
        let rows = TrackRef { id };
        let document = &mut self.session.document;
        match document.change_set_in(|scope| rows.edit(scope, track::MUTE.id(), FieldEdit::Flip)) {
            Ok(()) => self.finish_edit(None),
            Err(refusal) => self.refuse(refusal_text(&refusal)),
        }
    }

    /// Solo, or unsolo, the track of the column the cursor is in; only one track is soloed at a time.
    pub(crate) fn switch_solo(&mut self) {
        if let Some(track) = self.cursor_track() {
            self.session.document.switch_solo(track);
            self.finish_edit(None);
        }
    }

    /// Ask the pattern of a new clip in the empty cell under the cursor: a new one, or one of the track's kind.
    pub(crate) fn ask_clip_pattern(&mut self, after: UiAfterPattern) {
        let Some((scene, track)) = self.cursor_cell() else { return };
        let patterns = self.session.document.patterns_for_track(track);
        let rows = [vec![MSG_NEW_PATTERN_CHOICE.to_string()], patterns].concat();
        let question = UiQuestion::ClipPattern { scene, track, after };
        self.ask_choice(question, MSG_PATTERN_FOR_CLIP_TITLE, rows);
    }

    /// Put a clip of a pattern in a cell: the pattern chosen, by its row among the track's (after the new pattern's), or
    /// else a new blank one, whose page then opens where asked.
    pub(crate) fn add_clip(&mut self, cell: ArrangeCell, row: usize, after: UiAfterPattern) {
        let patterns = self.session.document.patterns_for_track(cell.track);
        let Some(pattern) = row.checked_sub(1).and_then(|at| patterns.get(at)) else {
            self.add_blank_clip(cell, after);
            return;
        };
        match self.session.document.add_clip(cell, pattern) {
            Ok(()) => self.finish_edit(None),
            Err(problem) => self.refuse(problem),
        }
    }

    /// Put a clip of a new blank pattern in a cell, its page opening where asked.
    pub(crate) fn add_blank_clip(&mut self, cell: ArrangeCell, after: UiAfterPattern) {
        match self.session.document.add_blank_clip(cell) {
            Ok(name) => {
                self.finish_edit(None);
                if after == UiAfterPattern::OpensPattern {
                    self.open_with_keys(UiPageAddress::pattern(&name));
                }
            }
            Err(problem) => self.refuse(problem),
        }
    }

    /// B on an empty cell: a clip of a new blank pattern, its page opening.
    pub(crate) fn add_blank_clip_under_cursor(&mut self) {
        if let Some((scene, track)) = self.cursor_cell() {
            self.add_blank_clip(ArrangeCell { scene, track }, UiAfterPattern::OpensPattern);
        }
    }

    /// Ask before giving every clip a pattern of its own.
    pub(crate) fn ask_fracture(&mut self) {
        self.confirm(UiConfirmation::of_question(
            UiQuestion::Fracture,
            MSG_FRACTURE_TITLE,
            Vec::new(),
        ));
    }

    pub(crate) fn fracture(&mut self) {
        match self.session.document.fracture() {
            Ok(copies) if copies.is_empty() => self.tell(MSG_NOTHING_TO_FRACTURE.to_string()),
            Ok(copies) => {
                self.finish_edit(None);
                self.tell(named(MSG_FRACTURED, &[(fill::COUNT, copies.len().into())]));
            }
            Err(problem) => self.refuse(problem),
        }
    }

    /// Ask the new name of the track or scene whose header the cursor is on.
    pub(crate) fn ask_rename(&mut self) {
        if let Some(item) = self.cursor_item() {
            self.ask_new_name(item);
        }
    }
}

/// The track or scene a header of Arrange stands for; none for any other place.
pub(crate) fn listed_item_of(place: &UiCursorPlace) -> Option<ListedItem> {
    match place {
        UiCursorPlace::TrackHeader(track) => Some(ListedItem::Track(*track)),
        UiCursorPlace::SceneHeader(scene) => Some(ListedItem::Scene(*scene)),
        _ => None,
    }
}

/// The header of a track or a scene on Arrange; none for an item of a list.
pub(crate) fn header_of(item: &ListedItem) -> Option<UiCursorPlace> {
    match item {
        ListedItem::Track(track) => Some(UiCursorPlace::TrackHeader(*track)),
        ListedItem::Scene(scene) => Some(UiCursorPlace::SceneHeader(*scene)),
        ListedItem::Named { .. } => None,
    }
}
