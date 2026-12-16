// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Edit menu's Cut, Copy, Paste and Delete on the page side, by what the keys' cursor is on there; the sidebar's
//! are its own. On Arrange, Copy puts a scene, a track or a clip on the clipboard as it stands, nothing changing yet;
//! Cut and Paste are the model's operations, the clipboard holding what Cut took or Copy copied: a scene or a track
//! copied is pasted as a copy, as often as asked; one cut pastes once, under its own name. Delete deletes after asking.

use llamatron_model::addresses::listed_item::DELETE;
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::objects::song::clipboard::{ArrangeItem, ArrangePlace, Taking, CUT, PASTE};

use crate::actions::UiActionScope;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::UiWindow;

/// Arrange's clipboard: what was last cut or copied there, and which of the two.
#[derive(Default)]
pub struct UiArrangeClipboard {
    item: Option<(ArrangeItem, Taking)>,
}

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

    /// The scene, track or clip under Arrange's cursor, as it stands.
    fn item_under_cursor(&self) -> Option<(ArrangePlace, ArrangeItem)> {
        let place = arranged(&self.arrange_place()?)?;
        Some((place, ArrangeItem::of(self.session.document.song(), place)?))
    }

    /// Put the scene, track or clip under the cursor on the clipboard as it stands.
    fn copy(&mut self) {
        if let Some((_, item)) = self.item_under_cursor() {
            self.clipboard.item = Some((item, Taking::Copy));
        }
    }

    /// Delete the scene, track or clip under the cursor, after asking.
    fn delete(&mut self) {
        self.run_on_arranged(&DELETE);
    }

    /// Run an operation of what Arrange's cursor is on, where it is on a scene, a track or a cell.
    pub(crate) fn run_on_arranged(&mut self, operation: &'static Operation) {
        let Some(place) = self.arrange_place().as_ref().and_then(arranged) else { return };
        let is_playing = self.session.playback.transport().is_playing();
        self.run_operation(operation, Request::new(Target::Arranged { place, is_playing }));
    }

    /// Take the scene, track or clip under the cursor out and put it on the clipboard.
    fn cut(&mut self) {
        let Some((place, item)) = self.item_under_cursor() else { return };
        let is_playing = self.session.playback.transport().is_playing();
        let was_live = self.live_pages();
        let result = self.session.run(&CUT, Request::new(Target::Arranged { place, is_playing }));
        if matches!(result, Some(Ok(_))) {
            self.clipboard.item = Some((item, Taking::Cut));
        }
        self.go_on(result, &was_live);
    }

    /// Put what the clipboard has at the cursor: a scene after the row it is on, a track after the track whose header
    /// it is on, a clip into the cell. What was cut leaves the clipboard once pasted.
    fn paste(&mut self) {
        let Some((item, taking)) = self.clipboard.item.clone() else { return };
        let Some(after) = self.arrange_place().and_then(|place| paste_place(&item, &place)) else {
            return;
        };
        let was_live = self.live_pages();
        let result = self.session.run(&PASTE, Request::new(Target::Paste { item, taking, after }));
        if taking == Taking::Cut && matches!(result, Some(Ok(_))) {
            self.clipboard.item = None;
        }
        self.go_on(result, &was_live);
    }
}

/// What Cut, Paste and Delete act on under a cursor on Arrange: a scene's or a track's header, or a cell.
pub(crate) fn arranged(place: &UiCursorPlace) -> Option<ArrangePlace> {
    match *place {
        UiCursorPlace::SceneHeader(scene) => Some(ArrangePlace::Scene(scene)),
        UiCursorPlace::TrackHeader(track) => Some(ArrangePlace::Track(track)),
        UiCursorPlace::Clip { scene, track } => Some(ArrangePlace::Cell { scene, track }),
        _ => None,
    }
}

/// Where an item pastes from a cursor on Arrange: a scene after the scene of the row, a track after the track whose
/// header it is, a clip into the cell.
fn paste_place(item: &ArrangeItem, place: &UiCursorPlace) -> Option<ArrangePlace> {
    match (item, place) {
        (
            ArrangeItem::Scene(_),
            UiCursorPlace::SceneHeader(scene) | UiCursorPlace::Clip { scene, .. },
        ) => Some(ArrangePlace::Scene(*scene)),
        (ArrangeItem::Track { .. }, UiCursorPlace::TrackHeader(_))
        | (ArrangeItem::Clip(_), UiCursorPlace::Clip { .. }) => arranged(place),
        _ => None,
    }
}
