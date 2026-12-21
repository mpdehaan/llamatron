// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every edit of the set a person makes, as one undo step made whole or not at all: an operation's, a field's and an
//! own editor's alike.

use llamatron_core::editing::refused::Refused;
use llamatron_math::mersenne_twister::MersenneTwister;
use llamatron_model::addresses::scope::EditScope;

use crate::set_session::SetSession;

impl SetSession {
    /// Make an edit of the set as one undo step, whole or not at all: refused, nothing changed; a change that leaves the
    /// set as it was leaves its unsaved changes as they were, and only ends an undo step it was continuing (3090 A). A
    /// change of the global settings is saved to their file at once and makes no undo step (3639 A), a save that fails
    /// told on the status line. What the change answers is given back.
    pub fn edit<T>(
        &mut self,
        change: impl FnOnce(&mut EditScope<'_>, &mut MersenneTwister) -> Result<T, Refused>,
    ) -> Result<T, Refused> {
        let answered = self.document.change_whole_set(change)?;
        self.document.record_edit();
        if let Err(error) = self.document.save_global_settings() {
            self.tell(error.into_message());
        }
        Ok(answered)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::refused::Refused;
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::file::constants::file_format::SetSectionWords;

    use crate::set_session::SetSession;

    /// What an edit ends with once it has copied the set's patterns: made, or refused.
    const MADE: Result<(), Refused> = Ok(());

    fn refused() -> Result<(), Refused> {
        Err(Refused::said(String::new()))
    }

    /// An edit that copies every pattern of the set, then ends as given.
    fn copy_every_pattern(
        session: &mut SetSession,
        ending: Result<(), Refused>,
    ) -> Result<(), Refused> {
        session.edit(|scope, _| {
            for name in scope.setlist.names_of(SetSectionWords::PATTERNS) {
                scope.setlist.copy_listed(SetSectionWords::PATTERNS, &name)?;
            }
            ending
        })
    }

    /// An edit that changes the set is made, as one undo step, and leaves unsaved changes.
    #[test]
    fn an_edit_that_changes_the_set_is_one_undo_step() {
        let mut session = SetSession::new(empty_set());
        let before = session.document.setlist().clone();
        let steps = session.document.undo_step_count();
        assert!(copy_every_pattern(&mut session, MADE).is_ok(), "the edit is made");
        assert_ne!(session.document.setlist(), &before, "the set changed");
        assert_eq!(session.document.undo_step_count(), steps + 1, "one undo step");
        assert!(session.document.is_dirty(), "the change is unsaved");
    }

    /// An edit refused partway through its change leaves the set as it was, unsaved changes and history alike.
    #[test]
    fn an_edit_refused_partway_through_changes_nothing() {
        let mut session = SetSession::new(empty_set());
        let before = session.document.setlist().clone();
        let steps = session.document.undo_step_count();
        assert!(copy_every_pattern(&mut session, refused()).is_err(), "the edit is refused");
        assert_eq!(session.document.setlist(), &before, "the set is as it was");
        assert_eq!(session.document.undo_step_count(), steps, "no undo step");
        assert!(!session.document.is_dirty(), "nothing is unsaved");
    }

    /// An edit that leaves the set as it was leaves it with no unsaved changes and makes no undo step (3090 A).
    #[test]
    fn an_edit_that_changes_nothing_leaves_nothing_unsaved() {
        let mut session = SetSession::new(empty_set());
        let steps = session.document.undo_step_count();
        assert!(session.edit(|_, _| Ok(())).is_ok(), "the edit is made");
        assert_eq!(session.document.undo_step_count(), steps, "no undo step");
        assert!(!session.document.is_dirty(), "nothing is unsaved");
    }

    /// An edit that changes nothing ends the undo step it was continuing, so that the next edit is a step of its own.
    #[test]
    fn an_edit_that_changes_nothing_ends_the_undo_step_it_continued() {
        let mut session = SetSession::new(empty_set());
        assert!(copy_every_pattern(&mut session, MADE).is_ok(), "the first edit is made");
        let steps = session.document.undo_step_count();
        session.document.continue_edit();
        assert!(session.edit(|_, _| Ok(())).is_ok(), "the edit changing nothing is made");
        assert!(copy_every_pattern(&mut session, MADE).is_ok(), "the next edit is made");
        assert_eq!(
            session.document.undo_step_count(),
            steps + 1,
            "the next edit is a step of its own"
        );
    }
}
