// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the display engine can do, asked of it by an input; where it has an answer, it sends it back as an input.
//! The window program, which uses this crate alone, reaches the session's file choices through it.

pub use llamatron_session::file_chooser::FileChoice;

/// A request to the display engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiEngineRequest {
    /// Show the system's chooser, its answer coming back as `UiUserInput::Chosen`.
    ChooseFile(FileChoice),
    Quit,
}
