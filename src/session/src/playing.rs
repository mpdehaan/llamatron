// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Stopping what plays, and the emergency stop, each with what the status then says.

use llamatron_strings::text::messages::MSG_STOPPED;

use crate::set_session::SetSession;

impl SetSession {
    /// Stop everything playing: the song, a clip and the pattern preview.
    pub fn stop(&mut self) {
        self.playback.stop();
        self.tell(MSG_STOPPED.to_string());
    }

    /// The emergency stop: everything stopped, even where no channel needs silencing, and every channel the
    /// instruments use silenced, as the status says.
    pub fn silence(&mut self) {
        let said = self.playback.silence(&self.document);
        self.tell(said);
    }
}
