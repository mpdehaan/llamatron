// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the display engine can do, asked of it by an input; where it has an answer, it sends it back as an input.

use std::path::PathBuf;

use llamatron_exporters::constants::export_kinds::ExportKind;

/// A request to the display engine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiEngineRequest {
    /// Show the system's chooser, its answer coming back as `UiUserInput::Chosen`.
    ChooseFile(UiFileChoice),
    Quit,
}

/// What the system's chooser is asked for: a file to open, only one of an extension, starting in a folder where one is
/// given, else where the system starts; a file to save as, offered first as a path; or the folder an export of a kind
/// goes to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UiFileChoice {
    Open { folder: Option<PathBuf>, extension: &'static str },
    SaveAs { offer: PathBuf },
    ExportFolder(ExportKind),
}
