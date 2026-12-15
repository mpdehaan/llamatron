// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the display engine can do, asked of it by an input; where it has an answer, it sends it back as an input.

use std::path::PathBuf;

/// A request to the display engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiEngineRequest {
    /// Show the system's chooser, its answer coming back as `UiUserInput::Chosen`.
    ChooseFile(UiFileChoice),
    RevealInFolder {
        path: String,
    },
    Quit,
    SetTitle {
        title: String,
    },
    SetZoom(UiZoomChange),
}

/// What the system's chooser is asked for: a file to open, a file to save as, offered first as a path, or a folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiFileChoice {
    Open,
    SaveAs { offer: PathBuf },
    ExportFolder,
}

/// How the window's contents are scaled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiZoomChange {
    Larger,
    Smaller,
    ActualSize,
}
