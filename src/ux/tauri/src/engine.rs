// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the display engine can do, done as the window asks: the system's chooser and quitting.

use llamatron_ux::window::engine_request::UiEngineRequest;
use tauri::{AppHandle, Runtime};

use crate::file_chooser::choose_file;

/// Each request done in turn. Showing a folder, the window's title and its zoom have no caller yet.
pub(crate) fn carry_out<R: Runtime>(app: &AppHandle<R>, requests: Vec<UiEngineRequest>) {
    for request in requests {
        match request {
            UiEngineRequest::ChooseFile(choice) => choose_file(app, choice),
            UiEngineRequest::Quit => app.exit(0),
            UiEngineRequest::RevealInFolder { .. }
            | UiEngineRequest::SetTitle { .. }
            | UiEngineRequest::SetZoom(_) => {}
        }
    }
}
