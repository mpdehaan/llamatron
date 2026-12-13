// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The program on Tauri's test runtime, with no window and no web engine: its calls, and a window named as the real
//! one is, answering the page's calls as the bridge carries them. Shared by the tests of the calls and the tests of
//! the page run headless.

use llamatron_ux::window::UiWindow;
use llamatron_ux_tauri::constants::MAIN_WINDOW;
use llamatron_ux_tauri::session_thread::UiSessionThread;
use serde_json::Value;
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    get_ipc_response, mock_builder, mock_context, noop_assets, MockRuntime, INVOKE_KEY,
};
use tauri::webview::InvokeRequest;
use tauri::{App, WebviewWindow, WebviewWindowBuilder};

/// The origin the system's web engine serves the page from.
#[cfg(any(target_os = "windows", target_os = "android"))]
const PAGE_ORIGIN: &str = "http://tauri.localhost";
#[cfg(not(any(target_os = "windows", target_os = "android")))]
const PAGE_ORIGIN: &str = "tauri://localhost";

/// The program with its calls, owning `ux_window`, and its window.
#[cfg(test)]
pub(crate) fn program(ux_window: UiWindow) -> (App<MockRuntime>, WebviewWindow<MockRuntime>) {
    let session = UiSessionThread::start(ux_window);
    let app = llamatron_ux_tauri::with_commands(mock_builder(), session)
        .build(mock_context(noop_assets()))
        .expect("the program builds");
    let window = WebviewWindowBuilder::new(&app, MAIN_WINDOW, Default::default())
        .build()
        .expect("its window");
    (app, window)
}

/// The answer to one call as the page receives it: its value, or the failure it is refused with.
#[cfg(test)]
pub(crate) fn call(
    window: &WebviewWindow<MockRuntime>,
    command: &str,
    body: Value,
) -> Result<Value, Value> {
    let failure = |error: &dyn std::fmt::Display| Value::String(error.to_string());
    let request = InvokeRequest {
        cmd: command.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: PAGE_ORIGIN.parse().map_err(|error| failure(&error))?,
        body: InvokeBody::Json(body),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    let answer = get_ipc_response(window, request)?;
    answer.deserialize().map_err(|error| failure(&error))
}
