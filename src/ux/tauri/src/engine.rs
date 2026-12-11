// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the display engine can do, done as the window asks: the system's chooser, quitting, the system's About.

use llamatron_ux::window::engine_request::EngineRequest;
use tauri::{AppHandle, Runtime};

use crate::file_chooser::choose_file;
use crate::platform::show_about;

/// Each request done in turn. Showing a folder, the window's title and its zoom have no caller yet.
pub(crate) fn carry_out<R: Runtime>(app: &AppHandle<R>, requests: Vec<EngineRequest>) {
    for request in requests {
        match request {
            EngineRequest::ChooseFile(choice) => choose_file(app, choice),
            EngineRequest::ShowAbout => show_about(app),
            EngineRequest::Quit => app.exit(0),
            EngineRequest::RevealInFolder { .. }
            | EngineRequest::SetTitle { .. }
            | EngineRequest::SetZoom(_) => {}
        }
    }
}
