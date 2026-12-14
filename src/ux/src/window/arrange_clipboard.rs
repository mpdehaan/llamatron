// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Edit menu's Cut, Copy, Paste and Delete on the page side, by what the keys' cursor is on there; the sidebar's
//! are its own. On Arrange, Copy puts a scene, a track or a clip on the clipboard as it stands, nothing changing yet;
//! Cut takes one out at once, as one undo step, and puts it on the clipboard; Paste puts what the clipboard has at the
//! cursor, as another: a scene after the row the cursor is on, a track after the track whose header it is on, a clip
//! into the cell. A scene or a track copied is pasted as a copy, under a name of its own, after asking whether its
//! clips play the same patterns or copies of them, and pastes as often as asked; one cut pastes once, under its own
//! name. Delete deletes after asking.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::scene;
use llamatron_session::document::arrangement::{ArrangeItem, CopiedPatterns};
use llamatron_session::document::clip_slots::ArrangeCell;
use llamatron_strings::named;
use llamatron_strings::text::errors::ERR_CANT_DELETE_TITLE;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::{MSG_COPY_SCENE_TITLE, MSG_COPY_TRACK_TITLE};
use llamatron_strings::text::names::MSG_SCENE_WITHOUT_A_NAME;

use crate::actions::{UiActionId, UiActionScope};
use crate::subwindows::confirmation::telling;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::questions::UiQuestion;
use crate::window::UiWindow;

/// Arrange's clipboard: what was last cut or copied there, and which of the two.
#[derive(Default)]
pub struct UiArrangeClipboard {
    item: Option<(ArrangeItem, UiTaking)>,
}

/// How an item came to the clipboard: cut, taken out of the song, or copied, left in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiTaking {
    Cut,
    Copy,
}

/// One of the Edit menu's edits of what the cursor is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiEdit {
    Cut,
    Copy,
    Paste,
    Delete,
}

impl UiEdit {
    /// The edits, in the Edit menu's order.
    pub const ALL: [UiEdit; 4] = [UiEdit::Cut, UiEdit::Copy, UiEdit::Paste, UiEdit::Delete];

    /// The Edit menu's action that makes the edit.
    pub fn action(self) -> UiActionId {
        match self {
            UiEdit::Cut => UiActionId::Cut,
            UiEdit::Copy => UiActionId::Copy,
            UiEdit::Paste => UiActionId::Paste,
            UiEdit::Delete => UiActionId::Delete,
        }
    }
}

impl UiWindow {
    /// Whether an edit acts on what the page's cursor is on, the keys on the page.
    pub(crate) fn can_edit_on_page(&self, edit: UiEdit) -> bool {
        self.key_scope() == UiActionScope::Page && self.edit_acts_on_page(edit)
    }

    /// Whether an edit acts on what the page's cursor is on, wherever the keys are: on Arrange, a scene's or a track's
    /// header or a clip, or for Paste the place what the clipboard has goes.
    pub(crate) fn edit_acts_on_page(&self, edit: UiEdit) -> bool {
        let place = self.arrange_place();
        let is_on_item =
            matches!(place, Some(UiCursorPlace::SceneHeader(_) | UiCursorPlace::TrackHeader(_)))
                || self.is_on_clip() == Some(true);
        match (edit, self.clipboard.item.as_ref().map(|(item, _)| item)) {
            (UiEdit::Paste, Some(ArrangeItem::Scene(_))) => self.cursor_scene().is_some(),
            (UiEdit::Paste, Some(ArrangeItem::Track { .. })) => {
                matches!(place, Some(UiCursorPlace::TrackHeader(_)))
            }
            (UiEdit::Paste, Some(ArrangeItem::Clip(_))) => self.is_on_clip().is_some(),
            (UiEdit::Paste, None) => false,
            (UiEdit::Cut | UiEdit::Copy | UiEdit::Delete, _) => is_on_item,
        }
    }

    /// Do an edit of what the page's cursor is on.
    pub(crate) fn edit_on_page(&mut self, edit: UiEdit) {
        match edit {
            UiEdit::Cut => self.cut(),
            UiEdit::Copy => self.copy(),
            UiEdit::Paste => self.paste(),
            UiEdit::Delete => self.delete(),
        }
    }

    /// Put the scene, track or clip under the cursor on the clipboard as it stands.
    fn copy(&mut self) {
        let document = &self.session.document;
        let item = match (self.arrange_place(), self.cursor_scene(), self.cursor_cell()) {
            (Some(UiCursorPlace::SceneHeader(_)), Some(scene), _) => document.scene_item(scene),
            (Some(UiCursorPlace::TrackHeader(track)), _, _) => document.track_item(&track),
            (_, _, Some((scene, track))) => {
                document.song().scenes()[scene].clip_slot(&track).cloned().map(ArrangeItem::Clip)
            }
            _ => None,
        };
        if item.is_some() {
            self.clipboard.item = item.map(|item| (item, UiTaking::Copy));
        }
    }

    fn delete(&mut self) {
        match self.arrange_place() {
            Some(UiCursorPlace::SceneHeader(_)) => self.ask_delete_scene(),
            Some(UiCursorPlace::TrackHeader(_)) => self.ask_delete_track(),
            _ => self.ask_delete_clip(),
        }
    }

    /// Take the scene, track or clip under the cursor out and put it on the clipboard, the cursor staying in its place; the last
    /// scene, or a scene or track with clips while the song plays, is refused in a dialog, as its deletion is.
    fn cut(&mut self) {
        let is_playing = self.session.transport.is_playing();
        let (place, scene, cell) = (self.arrange_place(), self.cursor_scene(), self.cursor_cell());
        let track_at = self
            .cursor_track()
            .and_then(|track| self.tracks_shown().iter().position(|name| *name == track));
        let document = &mut self.session.document;
        let cut = match (place, scene, cell) {
            (Some(UiCursorPlace::SceneHeader(_)), Some(scene), _) => {
                document.cut_scene(scene, is_playing)
            }
            (Some(UiCursorPlace::TrackHeader(track)), _, _) => {
                document.cut_track(&track, is_playing)
            }
            (_, _, Some((scene, track))) => {
                Ok(document.take_clip(ArrangeCell { scene, track: &track }).map(ArrangeItem::Clip))
            }
            _ => Ok(None),
        };
        match cut {
            Ok(Some(item)) => {
                let cursor = match &item {
                    ArrangeItem::Scene(_) => scene.map(|scene| self.scene_header_near(scene)),
                    ArrangeItem::Track { .. } => track_at.map(|at| self.track_header_near(at)),
                    ArrangeItem::Clip(_) => None,
                };
                self.clipboard.item = Some((item, UiTaking::Cut));
                self.finish_edit(cursor);
            }
            Ok(None) => {}
            Err(refusal) => self.open_subwindow(telling(ERR_CANT_DELETE_TITLE, &[&refusal])),
        }
    }

    /// Put what the clipboard has at the cursor: a scene after the row it is on, a track after the track whose header
    /// it is on, a clip into the cell, in place of any clip there. A scene or a track copied asks first how its clips'
    /// patterns copy; one cut goes back under its own name, once.
    fn paste(&mut self) {
        let (after_scene, place, cell) =
            (self.cursor_scene(), self.arrange_place(), self.cursor_cell());
        let Some((item, taking)) = self.clipboard.item.clone() else { return };
        if taking == UiTaking::Copy && !matches!(item, ArrangeItem::Clip(_)) {
            return self.ask_to_paste_copy(&item, after_scene.unwrap_or_default(), place);
        }
        let document = &mut self.session.document;
        let pasted = match (&item, place, cell) {
            (ArrangeItem::Scene(scene), _, _) => {
                self.clipboard.item = None;
                let at = document.paste_scene(after_scene.unwrap_or_default(), scene.clone());
                Ok((None, Some(UiCursorPlace::SceneHeader(document.song().scene_name(at)))))
            }
            (
                ArrangeItem::Track { name, track, clips },
                Some(UiCursorPlace::TrackHeader(after)),
                _,
            ) => {
                let pasted = document.paste_track(&after, (name, track.as_ref(), clips));
                if pasted.is_ok() {
                    self.clipboard.item = None;
                }
                pasted.map(|()| (None, Some(UiCursorPlace::TrackHeader(name.clone()))))
            }
            (ArrangeItem::Clip(clip), _, Some((scene, track))) => {
                let pasted = document.paste_clip(ArrangeCell { scene, track: &track }, clip);
                pasted.map(|said| (said, None))
            }
            _ => Ok((None, None)),
        };
        match pasted {
            Ok((said, cursor)) => {
                self.finish_edit(cursor);
                self.tell_said(said);
            }
            Err(refusal) => self.refuse(refusal),
        }
    }

    /// Ask how the clips of a scene copied, pasted after a scene's row, or of a track copied, pasted after the track
    /// whose header the cursor is on, copy their patterns.
    fn ask_to_paste_copy(
        &mut self,
        item: &ArrangeItem,
        after: usize,
        place: Option<UiCursorPlace>,
    ) {
        match (item, place) {
            (ArrangeItem::Scene(scene), _) => {
                let name = scene.own(&scene::NAME).unwrap_or(MSG_SCENE_WITHOUT_A_NAME.to_string());
                let question = UiQuestion::PasteSceneCopy(after);
                self.ask_how_patterns_copy(question, MSG_COPY_SCENE_TITLE, &name);
            }
            (ArrangeItem::Track { name, .. }, Some(UiCursorPlace::TrackHeader(after))) => {
                let question = UiQuestion::PasteTrackCopy(after);
                self.ask_how_patterns_copy(question, MSG_COPY_TRACK_TITLE, name);
            }
            _ => {}
        }
    }

    /// Ask how the clips of a scene or a track copied, by its name, copy their patterns as it is pasted.
    fn ask_how_patterns_copy(&mut self, question: UiQuestion, title: &str, name: &str) {
        let title = named(title, &[(fill::NAME, name.into())]);
        let rows = CopiedPatterns::ALL.map(|copies| copies.label().to_string()).to_vec();
        self.ask_choice(question, &title, rows);
    }

    /// Paste a copy of the scene on the clipboard after the scene at a place, its clips playing the same patterns or
    /// copies of them.
    pub(crate) fn paste_scene_copy(&mut self, after: usize, copies: CopiedPatterns) {
        let Some((ArrangeItem::Scene(scene), _)) = self.clipboard.item.clone() else { return };
        match self.session.document.paste_scene_copy(after, &scene, copies) {
            Ok(at) => self.finish_edit(Some(self.scene_header_near(at))),
            Err(refusal) => self.refuse(refusal),
        }
    }

    /// Paste a copy of the track on the clipboard after a track of its kind, its clips playing the same patterns or
    /// copies of them; a copy FluidSynth has no channel left for is switched off, as the status says.
    pub(crate) fn paste_track_copy(&mut self, after: &str, copies: CopiedPatterns) {
        let Some((ArrangeItem::Track { name, track, clips }, _)) = self.clipboard.item.clone()
        else {
            return;
        };
        let copied = self.session.document.paste_track_copy(after, (&name, &track, &clips), copies);
        match copied {
            Ok(copy) => {
                self.finish_edit(Some(UiCursorPlace::TrackHeader(copy.name)));
                copy.refusal.into_iter().for_each(|refusal| self.refuse(refusal));
            }
            Err(refusal) => self.refuse(refusal),
        }
    }
}
