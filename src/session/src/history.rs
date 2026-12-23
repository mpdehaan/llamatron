// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo and Redo, a step at a time, of what is shown: the steps of filling in an object, such as the song wizard's new
//! song, where its page or its dialog is shown, or a preset chosen on a tab, while there are any; else the set's
//! history; the one place that says which. The status says
//! what was undone or restored, or that there is nothing to; the cursor goes to the field of the object that changed, or
//! to the item of its list, its tab shown; and after a change of the set every page follows what it renamed, and a page drawn from the set whose
//! object the change took away closes, with every page over it but one a person has filled in.

use llamatron_document::history::{History, Renames};
use llamatron_document::HistoryStep;
use llamatron_model::addresses::rows_address::RowsAddress;
use llamatron_model::commands::pending_object::{PendingChange, PlacedField, SharedPending};
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::{
    MSG_NOTHING_TO_REDO, MSG_NOTHING_TO_UNDO, MSG_RESTORED, MSG_UNDONE,
};

use crate::navigation::focus::{FieldId, Focus};
use crate::navigation::Navigation;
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

/// The steps of filling in the object the dialog shows, else the page on top, to change them; none where neither shows
/// one.
pub(crate) fn shown_steps<'a>(
    dialog: &'a mut Option<OpenDialog>,
    navigation: &'a mut Navigation,
) -> Option<&'a mut History<SharedPending>> {
    match dialog {
        Some(OpenDialog::Settings(dialog)) => Some(&mut dialog.steps),
        _ => navigation.trail_mut().top_mut().steps_mut(),
    }
}

impl SetSession {
    /// The steps of filling in the object shown, as `shown_steps` finds them.
    pub(crate) fn pending_steps(&self) -> Option<&History<SharedPending>> {
        match &self.dialog {
            Some(OpenDialog::Settings(dialog)) => Some(&dialog.steps),
            _ => self.navigation.trail().top().steps(),
        }
    }

    /// The steps of filling in an object a step back or forward goes through: those of the object shown, where its page
    /// or its dialog is its own, or while it has one that way, where it stands on a tab of one of the set's pages; none
    /// where the step is the set's.
    fn steps_taken(&self, direction: HistoryDirection) -> Option<&History<SharedPending>> {
        let has_step = |steps: &History<SharedPending>| direction.has_step(steps);
        self.pending_steps().filter(|steps| steps.current().has_own_page() || has_step(steps))
    }

    /// Whether what is shown takes a step back or forward: an object being filled in where it has one; the set always,
    /// its status saying where there is none.
    pub fn takes_history_step(&self, direction: HistoryDirection) -> bool {
        self.steps_taken(direction).is_none_or(|steps| direction.has_step(steps))
    }

    /// Step the history of what is shown back or forward, the status saying what it changed. A number being typed ends.
    pub fn step_history(&mut self, direction: HistoryDirection) {
        self.navigation.trail_mut().top_mut().typed = None;
        let stepped = if self.steps_taken(direction).is_some() {
            self.step_pending(direction)
        } else {
            self.step_set(direction)
        };
        let (done, nothing) = match direction {
            HistoryDirection::Undo => (MSG_UNDONE, MSG_NOTHING_TO_UNDO),
            HistoryDirection::Redo => (MSG_RESTORED, MSG_NOTHING_TO_REDO),
        };
        self.tell(match stepped {
            Some(what) => named(done, &[(fill::WHAT, what.as_str().into())]),
            None => nothing.to_string(),
        });
    }

    /// Step the set's history, the pages open following it; what changed.
    fn step_set(&mut self, direction: HistoryDirection) -> Option<String> {
        let was_live = self.live_pages();
        let HistoryStep { what, renames } = match direction {
            HistoryDirection::Undo => self.document.undo(),
            HistoryDirection::Redo => self.document.redo(),
        }?;
        self.follow_set_change(&was_live, &renames);
        Some(what)
    }

    /// Step the filling in of the object shown, the item or the first field that changed shown under the cursor; the
    /// words for it.
    fn step_pending(&mut self, direction: HistoryDirection) -> Option<String> {
        let steps = shown_steps(&mut self.dialog, &mut self.navigation)?;
        let leaving = steps.current().clone();
        let arriving = match direction {
            HistoryDirection::Undo => steps.undo(),
            HistoryDirection::Redo => steps.redo(),
        }?
        .clone();
        let changed = arriving.first_change(&leaving, self.document.scope())?;
        let words = changed.words().to_string();
        match changed {
            PendingChange::Item(changed) => {
                self.navigation.trail_mut().top_mut().show_item(changed.item);
            }
            PendingChange::Field { placed, .. } => self.show_placed_field(placed),
            // The path over the page shows the name, and no cursor is on it.
            PendingChange::Name(_) => {}
        }
        Some(words)
    }

    /// Put the cursor on a field of the object shown, its tab shown on the item whose columns contain it.
    fn show_placed_field(&mut self, PlacedField { tab, item, field }: PlacedField) {
        if let Some(OpenDialog::Settings(dialog)) = &mut self.dialog {
            return dialog.put_on_field(field.setting);
        }
        let rows = RowsAddress::Pending(field.part);
        let visit = self.navigation.trail_mut().top_mut();
        visit.tab = Some(tab);
        if let Some(item) = item {
            visit.choose_item(item);
        }
        visit.cursor = Some(Focus::Field(FieldId::Setting { rows, setting: field.setting }));
    }

    /// Every page open following a change of the set: each following what it renamed, and the first page that was
    /// drawn from the set but whose object the change took away closing, with every page over it but one a person has
    /// filled in.
    pub(crate) fn follow_set_change(&mut self, was_live: &[bool], renames: &Renames) {
        self.navigation.follow_renames(renames);
        let is_live = self.live_pages();
        let gone = was_live.iter().zip(&is_live).position(|(was, is)| *was && !is);
        if let Some(at) = gone {
            self.navigation.close_gone(at);
        }
    }

    /// Whether each page open over Arrange, from the bottom, shows what the set as it now stands holds.
    pub(crate) fn live_pages(&self) -> Vec<bool> {
        let scope = self.document.scope();
        self.navigation.trail().pages().map(|visit| visit.address.is_live(scope)).collect()
    }
}
