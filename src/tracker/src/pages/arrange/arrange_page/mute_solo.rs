// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether Arrange's tracks are muted, soloed or silenced, as its headings and cells draw them.

use super::ArrangePage;
use crate::prelude::*;

impl ArrangePage {
    pub(super) fn is_drum_track(app: &App, track: &str) -> bool {
        app.session.document.song().track_type(track).is_drum()
    }

    /// Whether a track is muted, by its name.
    pub(super) fn is_muted(app: &App, track: &str) -> bool {
        app.session.document.is_muted(track)
    }

    /// Whether a track is soloed, by its name.
    pub(super) fn is_soloed(app: &App, track: &str) -> bool {
        app.session.document.is_soloed(track)
    }

    pub(super) fn is_silenced(app: &App, track: &str) -> bool {
        let soloing = Self::tracks(app).iter().any(|name| Self::is_soloed(app, name));
        Self::is_muted(app, track) || (soloing && !Self::is_soloed(app, track))
    }
}
