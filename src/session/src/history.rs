// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo and Redo, a step of the set's history at a time, as the text UI steps it, and every page open following a
//! change of the set: the status says what was undone or restored, or that there is nothing to; every page follows what
//! the change renamed, and a page drawn from the set whose object the change took away closes, with every page over it
//! but one a person has filled in.

use llamatron_document::history::Renames;
use llamatron_document::HistoryStep;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::{
    MSG_NOTHING_TO_REDO, MSG_NOTHING_TO_UNDO, MSG_RESTORED, MSG_UNDONE,
};

use crate::set_session::SetSession;

/// A way through the set's history: back, or forward again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistoryDirection {
    Undo,
    Redo,
}

impl SetSession {
    /// Step the set's history back or forward, the pages open following it.
    pub fn step_history(&mut self, direction: HistoryDirection) {
        let was_live = self.live_pages();
        let (step, done, nothing) = match direction {
            HistoryDirection::Undo => (self.document.undo(), MSG_UNDONE, MSG_NOTHING_TO_UNDO),
            HistoryDirection::Redo => (self.document.redo(), MSG_RESTORED, MSG_NOTHING_TO_REDO),
        };
        let Some(HistoryStep { what, renames }) = step else {
            self.tell(nothing.to_string());
            return;
        };
        self.follow_set_change(&was_live, &renames);
        self.tell(named(done, &[(fill::WHAT, what.as_str().into())]));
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
