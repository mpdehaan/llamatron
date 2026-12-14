// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Undo and Redo, by the keys and the Edit menu, a step of the set's history at a time, as the text UI steps it: the
//! info bar says what was undone or restored, or that there is nothing to; every page open follows what the step
//! renamed, and a page drawn from the set whose object the step took away closes, with every page over it.

use llamatron_session::document::HistoryStep;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::messages::{
    MSG_NOTHING_TO_REDO, MSG_NOTHING_TO_UNDO, MSG_RESTORED, MSG_UNDONE,
};

use crate::description::info_bar::UiInfoBarDescription;
use crate::looks::pages::describe_live_page;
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
            self.notice = UiInfoBarDescription { text: nothing.to_string(), is_refusal: false };
            return;
        };
        self.trail.pages_mut().for_each(|visit| visit.address.follow_renames(&renames));
        let is_live = self.live_pages();
        let gone = was_live.iter().zip(&is_live).position(|(was, is)| *was && !is);
        if let Some(at) = gone {
            self.trail.close_from(at);
        }
        let text = named(done, &[(fill::WHAT, what.as_str().into())]);
        self.notice = UiInfoBarDescription { text, is_refusal: false };
    }

    /// Whether each page open over Arrange, from the bottom, is drawn from the set as it now stands.
    fn live_pages(&mut self) -> Vec<bool> {
        let document = &self.session.document;
        let pages = self.trail.pages_mut();
        pages.map(|visit| describe_live_page(document, visit).is_some()).collect()
    }
}
