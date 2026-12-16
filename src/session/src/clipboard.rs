// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Arrange's clipboard and the edits that fill and empty it: Copy puts a scene, a track or a clip on it as it stands,
//! nothing changing yet; Cut and Paste are the model's operations, a scene or a track copied pasting as a copy, as
//! often as asked, one cut pasting once, under its own name.

use llamatron_core::editing::refused::Refused;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::commands::outcome::Outcome;
use llamatron_model::objects::song::clipboard::{ArrangeItem, ArrangePlace, Taking, CUT, PASTE};

use crate::navigation::focus::Focus;
use crate::set_session::SetSession;

/// What was last cut or copied on Arrange, and which of the two.
#[derive(Default)]
pub struct Clipboard {
    item: Option<(ArrangeItem, Taking)>,
}

/// An operation's result as the session's `run` gives it: none while a prompt waits.
pub type RunResult = Option<Result<Outcome, Refused>>;

impl Clipboard {
    /// Whether what the clipboard holds pastes at a place of Arrange: a scene on a scene's row, a track on a track's
    /// header, a clip into a cell.
    pub fn can_paste_at(&self, place: &Focus) -> bool {
        self.item.as_ref().is_some_and(|(item, _)| paste_place(item, place).is_some())
    }
}

impl SetSession {
    /// Arrange's clipboard.
    pub fn clipboard(&self) -> &Clipboard {
        &self.clipboard
    }

    /// The scene, track or clip at a place of Arrange, as it stands.
    fn arranged_item(&self, place: &Focus) -> Option<(ArrangePlace, ArrangeItem)> {
        let place = arranged(place)?;
        Some((place, ArrangeItem::of(self.document.song(), place)?))
    }

    /// Put the scene, track or clip at a place of Arrange on the clipboard as it stands.
    pub fn copy_arranged(&mut self, place: &Focus) {
        if let Some((_, item)) = self.arranged_item(place) {
            self.clipboard.item = Some((item, Taking::Copy));
        }
    }

    /// Take the scene, track or clip at a place of Arrange out and put it on the clipboard; none where there is nothing
    /// there.
    pub fn cut_arranged(&mut self, place: &Focus) -> Option<RunResult> {
        let (place, item) = self.arranged_item(place)?;
        let is_playing = self.playback.transport().is_playing();
        let result = self.run(&CUT, Request::new(Target::Arranged { place, is_playing }));
        if matches!(result, Some(Ok(_))) {
            self.clipboard.item = Some((item, Taking::Cut));
        }
        Some(result)
    }

    /// Put what the clipboard holds at a place of Arrange: a scene after the row, a track after the track whose header
    /// it is, a clip into the cell; what was cut leaves the clipboard once pasted. None where nothing pastes there.
    pub fn paste_at(&mut self, place: &Focus) -> Option<RunResult> {
        let (item, taking) = self.clipboard.item.clone()?;
        let after = paste_place(&item, place)?;
        let result = self.run(&PASTE, Request::new(Target::Paste { item, taking, after }));
        if taking == Taking::Cut && matches!(result, Some(Ok(_))) {
            self.clipboard.item = None;
        }
        Some(result)
    }
}

/// What Cut, Paste and Delete act on under a cursor on Arrange: a scene's or a track's header, or a cell.
pub fn arranged(place: &Focus) -> Option<ArrangePlace> {
    match *place {
        Focus::SceneHeader(scene) => Some(ArrangePlace::Scene(scene)),
        Focus::TrackHeader(track) => Some(ArrangePlace::Track(track)),
        Focus::Clip { scene, track } => Some(ArrangePlace::Cell { scene, track }),
        _ => None,
    }
}

/// Where an item pastes from a cursor on Arrange: a scene after the scene of the row, a track after the track whose
/// header it is, a clip into the cell.
fn paste_place(item: &ArrangeItem, place: &Focus) -> Option<ArrangePlace> {
    match (item, place) {
        (ArrangeItem::Scene(_), Focus::SceneHeader(scene) | Focus::Clip { scene, .. }) => {
            Some(ArrangePlace::Scene(*scene))
        }
        (ArrangeItem::Track { .. }, Focus::TrackHeader(_))
        | (ArrangeItem::Clip(_), Focus::Clip { .. }) => arranged(place),
        _ => None,
    }
}
