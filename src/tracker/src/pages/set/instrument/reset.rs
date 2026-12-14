// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Puts the part of a sound under the cursor back as its Type starts, after asking.

use llamatron_session::document::sound_addresses::SoundOwner;
use llamatron_session::document::sound_resets::{ResetTarget, SoundReset};
use llamatron_strings::messages;

use super::InstrumentEditor;
use crate::dialogs::{ConfirmDialog, DefaultAnswer};
use crate::fields::settings_target::change_set;
use crate::prelude::*;
use crate::widgets::panels::dialog::TitleKind;

impl InstrumentEditor {
    pub(super) fn ask_reset(&self, app: &mut App, target: ResetTarget) {
        let reset = SoundReset { owner: SoundOwner::Instrument(self.name.clone()), target };
        let what = reset.name(&app.session.document);
        let words = [(fill::WHAT, what.as_str().into())];
        let question = named(messages::MSG_RESET_QUESTION, &words);
        let no_lines = Vec::new();
        let dialog =
            ConfirmDialog::new(&question, no_lines, DefaultAnswer::Yes, TitleKind::Confirm)
                .then(move |app: &mut App| change_set(app, |edited| reset.reset_in(edited)));
        app.show_dialog(Box::new(dialog));
    }
}
