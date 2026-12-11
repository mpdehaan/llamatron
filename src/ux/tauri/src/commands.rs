// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The three calls the page makes: what the window shows, what an input does, and the lights. A description is turned
//! into text on the session thread, so the whole of Rust's part of an answer is spent there.

use llamatron_ux::lights::LightReport;
use llamatron_ux::window::input::UserInput;
use llamatron_ux::window::UxWindow;
use tauri::ipc::Response;
use tauri::State;

use crate::session_thread::SessionThread;

/// What the window shows now, the regions unchanged since the last description left out.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands a command its state by value")]
pub(crate) fn describe(session: State<'_, SessionThread>) -> Result<Response, String> {
    session.run(described).map(Response::new)
}

/// What an input does, answered with what the window then shows. Where the window failed, the failure is in the info
/// bar of the description that answers.
#[tauri::command]
pub(crate) fn perform(
    session: State<'_, SessionThread>,
    input: UserInput,
) -> Result<Response, String> {
    let performed = session.run(move |window| {
        let _requests = window.perform(input);
        described(window)
    });
    match performed {
        Ok(text) => Ok(Response::new(text)),
        Err(_) => describe(session),
    }
}

/// Each light's state and the clock.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands a command its state by value")]
pub(crate) fn lights(session: State<'_, SessionThread>) -> Result<LightReport, String> {
    session.run(|window| window.lights())
}

/// The window's description as the text the bridge carries.
fn described(window: &mut UxWindow) -> String {
    serde_json::to_string(&window.description()).unwrap_or_default()
}
