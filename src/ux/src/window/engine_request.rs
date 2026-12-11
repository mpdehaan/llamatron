// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the display engine can do, asked of it by an input; where it has an answer, it sends it back as an input.

/// A request to the display engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineRequest {
    /// Show the system's chooser, its answer coming back as `UserInput::Chosen`.
    ChooseFile(FileChoice),
    /// Show the system's own About.
    ShowAbout,
    RevealInFolder {
        path: String,
    },
    Quit,
    SetTitle {
        title: String,
    },
    SetZoom(ZoomChange),
}

/// What the system's chooser is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileChoice {
    Open,
    SaveAs,
    ExportFolder,
}

/// How the window's contents are scaled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoomChange {
    Larger,
    Smaller,
    ActualSize,
}
