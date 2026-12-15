// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! llamatron's session, shared by every front end: the set being edited with its undo history, its playing and
//! previewing, its exports, and the music worked out from it for a page to show.

pub mod about;
pub mod arrange;
pub mod chord_dialog;
pub mod constants;
pub mod document;
pub mod drawing;
pub mod input;
pub mod keyswitch_dialog;
pub mod music;
pub mod pattern_page;
pub mod playback;
pub(crate) mod prelude;
pub mod program_start;
pub mod saving;
pub mod set_session;
#[cfg(any(test, feature = "testing"))]
#[expect(clippy::expect_used, reason = "a test set that cannot be read fails the test reading it")]
pub mod testing;
pub mod version;
