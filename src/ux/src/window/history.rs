// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo and Redo, by the keys and the Edit menu, a step of the set's history at a time, as the text UI steps it: the
//! status says what was undone or restored, or that there is nothing to; every page open follows what the step
//! renamed, and a page drawn from the set whose object the step took away closes, with every page over it.

use llamatron_document::history::Renames;
use llamatron_document::HistoryStep;
use llamatron_session::navigation::trail::PageVisit;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::{
    MSG_NOTHING_TO_REDO, MSG_NOTHING_TO_UNDO, MSG_RESTORED, MSG_UNDONE,
};

use crate::description::status::UiStatus;
use crate::looks::pages::{describe_live_page, UiShownVisit};
use crate::window::UiWindow;

/// A way through the set's history: back, or forward again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiHistoryDirection {
    Undo,
    Redo,
}

impl UiWindow {
    /// Step the set's history back or forward, the pages open following it.
    pub(crate) fn step_history(&mut self, direction: UiHistoryDirection) {
        let was_live = self.live_pages();
        let (step, done, nothing) = match direction {
            UiHistoryDirection::Undo => {
                (self.session.document.undo(), MSG_UNDONE, MSG_NOTHING_TO_UNDO)
            }
            UiHistoryDirection::Redo => {
                (self.session.document.redo(), MSG_RESTORED, MSG_NOTHING_TO_REDO)
            }
        };
        let Some(HistoryStep { what, renames }) = step else {
            self.notice = UiStatus::new(nothing.to_string());
            return;
        };
        self.follow_set_change(&was_live, &renames);
        let text = named(done, &[(fill::WHAT, what.as_str().into())]);
        self.notice = UiStatus::new(text);
    }

    /// Every page open following a change of the set: each following what it renamed, and the first page that was
    /// drawn from the set but whose object the change took away closing, with every page over it.
    pub(in crate::window) fn follow_set_change(&mut self, was_live: &[bool], renames: &Renames) {
        self.session
            .navigation
            .trail_mut()
            .pages_mut()
            .for_each(|visit| visit.address.follow_renames(renames));
        let is_live = self.live_pages();
        let gone = was_live.iter().zip(&is_live).position(|(was, is)| *was && !is);
        if let Some(at) = gone {
            self.session.navigation.trail_mut().close_from(at);
        }
    }

    /// Whether each page open over Arrange, from the bottom, is drawn from the set as it now stands.
    pub(in crate::window) fn live_pages(&mut self) -> Vec<bool> {
        let document = &self.session.document;
        let pages = self.session.navigation.trail_mut().pages_mut();
        let is_live = |visit: &mut PageVisit| {
            describe_live_page(document, &UiShownVisit::from_visit(visit.clone())).is_some()
        };
        pages.map(is_live).collect()
    }
}
