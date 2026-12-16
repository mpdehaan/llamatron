// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Edit menu's Cut, Copy, Paste and Delete on the page side, by what the keys' cursor is on there; the sidebar's
//! are its own. On Arrange they act on the scene, track or clip under the cursor through the session's clipboard;
//! Delete deletes after asking.

use llamatron_model::addresses::listed_item::DELETE;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_session::clipboard::arranged;
use llamatron_session::commands::dispatcher::KeyScope;
use llamatron_session::navigation::focus::Focus;

use crate::window::UiWindow;

/// One of the Edit menu's edits of what the cursor is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiEdit {
    Cut,
    Copy,
    Paste,
    Delete,
}

impl UiWindow {
    /// Whether an edit acts on what the page's cursor is on, the keys on the page.
    pub(crate) fn can_edit_on_page(&self, edit: UiEdit) -> bool {
        self.key_scope() == KeyScope::Page && self.edit_acts_on_page(edit)
    }

    /// Whether an edit acts on what the page's cursor is on, wherever the keys are: on Arrange, a scene's or a track's
    /// header or a clip, or for Paste the place what the clipboard has goes.
    pub(crate) fn edit_acts_on_page(&self, edit: UiEdit) -> bool {
        let Some(place) = self.arrange_place() else { return false };
        match edit {
            UiEdit::Paste => self.session.clipboard().can_paste_at(&place),
            UiEdit::Cut | UiEdit::Copy | UiEdit::Delete => {
                matches!(place, Focus::SceneHeader(_) | Focus::TrackHeader(_))
                    || self.is_on_clip() == Some(true)
            }
        }
    }

    /// Do an edit of what the page's cursor is on.
    pub(crate) fn edit_on_page(&mut self, edit: UiEdit) {
        let Some(place) = self.arrange_place() else { return };
        let was_live = self.live_pages();
        let result = match edit {
            UiEdit::Cut => self.session.cut_arranged(&place),
            UiEdit::Copy => return self.session.copy_arranged(&place),
            UiEdit::Paste => self.session.paste_at(&place),
            UiEdit::Delete => return self.run_on_arranged(&DELETE),
        };
        if let Some(result) = result {
            self.go_on(result, &was_live);
        }
    }

    /// Run an operation of what Arrange's cursor is on, where it is on a scene, a track or a cell.
    pub(crate) fn run_on_arranged(&mut self, operation: &'static Operation) {
        let Some(place) = self.arrange_place().as_ref().and_then(arranged) else { return };
        let is_playing = self.session.playback.transport().is_playing();
        self.run_operation(operation, Request::new(Target::Arranged { place, is_playing }));
    }
}
