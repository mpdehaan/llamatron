// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an input told: the status message, shown until the next input, a refusal lit, or under its title in a dialog.

use llamatron_core::editing::refused::Refused;
use llamatron_model::commands::dialog::Dialog;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::window::MSG_WINDOW_NOT_BUILT;

use crate::open_dialog::OpenDialog;
use crate::set_session::SetSession;

/// The status message's text, empty when there is nothing to tell, and whether it is a refusal, which is lit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "typescript", derive(serde::Serialize, serde::Deserialize, ts_rs::TS))]
#[cfg_attr(feature = "typescript", serde(deny_unknown_fields))]
pub struct StatusMessage {
    pub text: String,
    pub is_refusal: bool,
}

impl StatusMessage {
    /// A text told, unlit.
    pub fn new(text: String) -> StatusMessage {
        StatusMessage { text, is_refusal: false }
    }
}

impl SetSession {
    /// The status message.
    pub fn status(&self) -> &StatusMessage {
        &self.status
    }

    /// Tell something in the status, unlit.
    pub fn tell(&mut self, text: String) {
        self.status = StatusMessage::new(text);
    }

    /// Show a refusal, wherever it comes from: in a dialog under its title where it has one, else lit in the status, as
    /// every refusal is while a dialog that shows under a question is open, such as the one that asks for a file, which
    /// stays open for another choice.
    pub fn show_refusal(&mut self, refusal: Refused) {
        let Refused { title, lines } = refusal;
        match title.filter(|_| !self.has_dialog_under_questions()) {
            Some(title) => self.open_dialog(OpenDialog::Notice(Dialog::notice(title, lines))),
            None => {
                self.status = StatusMessage { text: lines.into_iter().collect(), is_refusal: true }
            }
        }
    }

    /// Tell in the status that what a title names is not built yet.
    pub fn tell_not_built(&mut self, title: &str) {
        self.tell(named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, title.into())]));
    }

    /// Clear the status, as every input but a press let go does.
    pub fn clear_status(&mut self) {
        self.status = StatusMessage::default();
    }
}
