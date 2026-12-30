// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What only the display engine can do, done as the window asks: quitting.

use llamatron_ux::window::engine_request::UiEngineRequest;
use tauri::{AppHandle, Runtime};

/// Each request done in turn.
pub(crate) fn carry_out<R: Runtime>(app: &AppHandle<R>, requests: Vec<UiEngineRequest>) {
    for request in requests {
        match request {
            UiEngineRequest::Quit => app.exit(0),
        }
    }
}
