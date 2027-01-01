// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo and Redo, a step at a time, of what is shown: the steps of filling in an object, such as a MIDI file's import,
//! where its dialog is shown; else the set's history; the one place that says which. Neither says anything in the
//! status: the cursor goes to the field of the object that changed; and after a change of the set every page follows
//! what it renamed, a page whose object the change took away closes, and Arrange's cursor is on something that is there.

use llamatron_document::history::{History, Renames};
use llamatron_model::commands::pending_object::SharedPending;

use crate::navigation::arranged_places::ArrangedPlaces;
use crate::open_dialog::OpenDialog;
use crate::set_session::SetSession;

/// A way through a history: back, or forward again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryDirection {
    Undo,
    Redo,
}

impl HistoryDirection {
    /// Whether an object being filled in has a step this way.
    fn has_step(self, steps: &History<SharedPending>) -> bool {
        match self {
            HistoryDirection::Undo => steps.can_undo(),
            HistoryDirection::Redo => steps.can_redo(),
        }
    }
}

/// What was shown before a change of the set: whether the set had what each page open over Arrange shows, from the
/// bottom, and the places of the scene and the track that Arrange's cursor was on.
pub(crate) struct ShownBefore {
    live_pages: Vec<bool>,
    arranged: ArrangedPlaces,
}

/// The steps of filling in the object the dialog shows, to change them; none where it shows none.
pub(crate) fn shown_steps(dialog: &mut Option<OpenDialog>) -> Option<&mut History<SharedPending>> {
    match dialog {
        Some(OpenDialog::Settings(dialog)) => Some(&mut dialog.steps),
        _ => None,
    }
}

impl SetSession {
    /// The steps of filling in the object shown, as `shown_steps` finds them.
    pub(crate) fn pending_steps(&self) -> Option<&History<SharedPending>> {
        match &self.dialog {
            Some(OpenDialog::Settings(dialog)) => Some(&dialog.steps),
            _ => None,
        }
    }

    /// Whether what is shown takes a step back or forward: an object being filled in where it has one; the set always.
    pub fn takes_history_step(&self, direction: HistoryDirection) -> bool {
        self.pending_steps().is_none_or(|steps| direction.has_step(steps))
    }

    /// Step the history of what is shown back or forward; nothing where it has no such step. The gesture going on ends,
    /// and a number being typed; Undo with a Borrow scale fly-out open takes back what the fly-out plays alone.
    pub fn step_history(&mut self, direction: HistoryDirection) {
        let has_flyout = self.scale_flyout().is_some();
        self.end_gesture();
        if has_flyout && direction == HistoryDirection::Undo {
            return;
        }
        self.navigation.trail_mut().top_mut().typed = None;
        if self.pending_steps().is_some() {
            self.step_pending(direction);
        } else {
            self.step_set(direction);
        }
    }

    /// Step the set's history, the pages open following it, and the window of settings open.
    fn step_set(&mut self, direction: HistoryDirection) {
        let before = self.shown_before_change();
        let stepped = match direction {
            HistoryDirection::Undo => self.document.undo(),
            HistoryDirection::Redo => self.document.redo(),
        };
        if let Some(renames) = stepped {
            self.follow_set_change(&before, &renames);
            self.reread_settings_window();
        }
    }

    /// Step the filling in of the object the dialog shows, its cursor put on the first field that changed.
    fn step_pending(&mut self, direction: HistoryDirection) {
        let Some(OpenDialog::Settings(dialog)) = &mut self.dialog else { return };
        let leaving = dialog.object().clone();
        let arriving = match direction {
            HistoryDirection::Undo => dialog.steps.undo(),
            HistoryDirection::Redo => dialog.steps.redo(),
        };
        let scope = self.document.scope();
        let changed = arriving.and_then(|arriving| arriving.first_changed_field(&leaving, scope));
        if let Some(field) = changed {
            dialog.put_on_field(field.setting);
        }
    }

    /// Every page open following a change of the set: each following what it renamed, and each whose object the change
    /// took away closing; and Arrange's cursor moved where the change took away what it is on.
    pub(crate) fn follow_set_change(&mut self, before: &ShownBefore, renames: &Renames) {
        self.navigation.follow_renames(renames);
        self.navigation.roll_choices_mut().forget_deleted(self.document.setlist());
        let is_live = self.live_pages();
        let are_gone: Vec<bool> =
            before.live_pages.iter().zip(&is_live).map(|(was, is)| *was && !is).collect();
        self.navigation.close_gone(&are_gone);
        if let Some(cursor) = self.navigation.trail_mut().arrange_cursor_mut() {
            *cursor = before.arranged.cursor_after(self.document.song(), cursor);
        }
        match self.dialog.as_mut() {
            Some(OpenDialog::Songs(window)) => window.follow_renames(renames),
            Some(OpenDialog::Patterns(window)) => window.follow_renames(renames),
            _ => {}
        }
    }

    /// What is shown, read before a change of the set, which `follow_set_change` then follows.
    pub(crate) fn shown_before_change(&self) -> ShownBefore {
        let cursor = self.navigation.trail().arrange_cursor();
        ShownBefore {
            live_pages: self.live_pages(),
            arranged: ArrangedPlaces::new(self.document.song(), cursor),
        }
    }

    /// Whether the set has what each page open over Arrange shows, from the bottom.
    fn live_pages(&self) -> Vec<bool> {
        let scope = self.document.scope();
        self.navigation.trail().pages().map(|visit| visit.address.is_live(scope)).collect()
    }
}
