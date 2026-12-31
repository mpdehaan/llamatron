// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The four calls the page makes: what changed in the window, the whole of it, what an input does, and the lights; and
//! the inputs that come from outside the page (a menu item chosen, a file dropped, a MIDI keyboard's key), whose answer
//! is sent to the page unasked. A description is turned into text on the session thread, so the whole of Rust's part of
//! an answer is spent there.

use llamatron_ux::description::window::UiWindowDescription;
use llamatron_ux::lights::UiLightReport;
use llamatron_ux::window::input::UiUserInput;
use llamatron_ux::window::keyboard_keys::KeyMessage;
use llamatron_ux::window::UiWindow;
use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, Manager, Runtime, State};

use crate::constants::DESCRIPTION_EVENT;
use crate::engine::carry_out;
use crate::error::UiBridgeError;
use crate::menu_bar::grey_menu_items;
use crate::session_thread::UiSessionThread;

/// What the window shows now, the regions unchanged since the last description left out.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands a command its state by value")]
pub(crate) fn describe(session: State<'_, UiSessionThread>) -> Result<Response, UiBridgeError> {
    session.run(described).map(Response::new)
}

/// What the window shows now, every region of it.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands a command its state by value")]
pub(crate) fn describe_whole(
    session: State<'_, UiSessionThread>,
) -> Result<Response, UiBridgeError> {
    session.run(|window| text_of(&window.whole_description())).map(Response::new)
}

/// What an input does, answered with what the window then shows. Where the window failed, the failure is in the info
/// bar of the description that answers.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands a command its state by value")]
pub(crate) fn perform<R: Runtime>(
    app: AppHandle<R>,
    session: State<'_, UiSessionThread>,
    input: UiUserInput,
) -> Result<Response, UiBridgeError> {
    match answer(&app, &session, input) {
        Ok(text) => Ok(Response::new(text)),
        Err(_) => describe(session),
    }
}

/// What moves at the screen's rate: the drawing following the play head, each light's state and the clock.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands a command its state by value")]
pub(crate) fn lights(session: State<'_, UiSessionThread>) -> Result<UiLightReport, UiBridgeError> {
    session.run(UiWindow::frame)
}

/// An input from outside the page performed, and what the window then shows sent to the page.
pub(crate) fn push<R: Runtime>(app: &AppHandle<R>, input: UiUserInput) {
    let session = app.state::<UiSessionThread>();
    if let Ok(text) = answer(app, &session, input) {
        let _ = app.emit(DESCRIPTION_EVENT, text);
    }
}

/// A key of the MIDI keyboard pressed or let go, taken by the window, and what the window then shows sent to the page.
pub(crate) fn play_key<R: Runtime>(app: &AppHandle<R>, key: KeyMessage) {
    let session = app.state::<UiSessionThread>();
    if let Ok(text) = session.run(move |window| {
        window.take_key(key);
        described(window)
    }) {
        let _ = app.emit(DESCRIPTION_EVENT, text);
    }
}

/// What an input does: the window changes, the engine does what it was asked, the menu bar's items are greyed
/// afresh; the description that answers, as text.
fn answer<R: Runtime>(
    app: &AppHandle<R>,
    session: &UiSessionThread,
    input: UiUserInput,
) -> Result<String, UiBridgeError> {
    let (requests, text) = session.run(move |window| (window.perform(input), described(window)))?;
    carry_out(app, requests);
    grey_menu_items(app);
    Ok(text)
}

/// What changed in the window since the last description, as text.
fn described(window: &mut UiWindow) -> String {
    text_of(&window.description())
}

/// A description as the text that the bridge sends.
fn text_of(description: &UiWindowDescription) -> String {
    serde_json::to_string(description).unwrap_or_default()
}
