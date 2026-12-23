// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a track's Instrument page changes beyond its settings: a kit's voice renamed, and Reset part putting back the
//! part of the sound under the cursor as its type starts, after asking.

use llamatron_model::addresses::sound_addresses::RENAME_VOICE;
use llamatron_model::addresses::sound_resets::{ResetTarget, SoundReset};
use llamatron_model::commands::dialog::Answer;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_session::navigation::focus::FieldId;

use crate::window::UiWindow;

impl UiWindow {
    /// Rename a voice of a kit as typed, or give it back its slot's name where nothing is typed; the cursor stays on its
    /// name.
    pub(crate) fn rename_voice(&mut self, voice: Target, typed: &str) {
        let answers = vec![Answer::Text(typed.to_string())];
        self.run_operation(&RENAME_VOICE, Request { target: voice, answers });
    }

    /// What Reset part puts back from the field under the cursor: the part of the sound it belongs to, a kit's voice
    /// from its name; none on a field of no part, such as the instrument's own settings.
    pub(crate) fn reset_under_cursor(&self) -> Option<SoundReset> {
        let (id, field) = self.field_under_cursor()?;
        let subject = field.subject?;
        let reset = match (id, subject.row(), subject.target.clone()) {
            (FieldId::Setting { .. }, Some((rows, setting)), _) => rows.sound_reset(setting)?,
            (FieldId::Item(_), _, Some(Target::Voice { owner, number })) => {
                SoundReset { owner, target: ResetTarget::Voice(number) }
            }
            _ => return None,
        };
        reset.offered(self.session.document.scope())
    }
}
