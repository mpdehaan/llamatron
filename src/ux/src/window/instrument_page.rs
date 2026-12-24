// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What Reset part puts back on a track's Instrument page: the part of the sound under the cursor as its type starts.

use llamatron_model::addresses::sound_resets::SoundReset;

use crate::window::UiWindow;

impl UiWindow {
    /// What Reset part puts back from the field under the cursor: the part of the sound it belongs to; none on a field
    /// of no part, such as the instrument's own settings.
    pub(crate) fn reset_under_cursor(&self) -> Option<SoundReset> {
        let (_, field) = self.field_under_cursor()?;
        let subject = field.subject?;
        let (rows, setting) = subject.row()?;
        rows.sound_reset(setting)?.offered(self.session.document.scope())
    }
}
