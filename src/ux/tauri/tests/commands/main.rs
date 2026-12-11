// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page's three calls, through Tauri's test runtime, with no window and no web engine.

mod constants;

use llamatron_ux::description::info_bar::InfoBarDescription;
use llamatron_ux::lights::LightReport;
use llamatron_ux::window::UxWindow;
use llamatron_ux_tauri::constants::MAIN_WINDOW;
use llamatron_ux_tauri::session_thread::SessionThread;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::ipc::{CallbackFn, InvokeBody};
use tauri::test::{
    get_ipc_response, mock_builder, mock_context, noop_assets, MockRuntime, INVOKE_KEY,
};
use tauri::webview::InvokeRequest;
use tauri::{App, Manager, WebviewWindow, WebviewWindowBuilder};

use crate::constants::{DESCRIBE, LIGHTS, PAGE_ORIGIN, PERFORM};

/// The window's description as the page reads it: which regions it gives, and the info bar's.
#[cfg(test)]
#[derive(Deserialize)]
struct WindowAnswer {
    revision: u64,
    top_bar: Option<IgnoredAny>,
    sidebar: Option<IgnoredAny>,
    page: Option<IgnoredAny>,
    subwindow: Option<IgnoredAny>,
    info_bar: Option<InfoBarDescription>,
}

#[cfg(test)]
impl WindowAnswer {
    /// Whether each region but the page is left out.
    fn is_only_the_page(&self) -> bool {
        self.page.is_some()
            && self.top_bar.is_none()
            && self.sidebar.is_none()
            && self.subwindow.is_none()
            && self.info_bar.is_none()
    }
}

/// The program with its calls and a window named as the real one is, on the test runtime.
#[cfg(test)]
fn program() -> (App<MockRuntime>, WebviewWindow<MockRuntime>) {
    let session = SessionThread::start(UxWindow::default());
    let app = llamatron_ux_tauri::with_commands(mock_builder(), session)
        .build(mock_context(noop_assets()))
        .expect("the program builds");
    let window = WebviewWindowBuilder::new(&app, MAIN_WINDOW, Default::default())
        .build()
        .expect("its window");
    (app, window)
}

/// The answer to one call, as the page reads it.
#[cfg(test)]
fn call<T: DeserializeOwned>(window: &WebviewWindow<MockRuntime>, command: &str, body: Value) -> T {
    let request = InvokeRequest {
        cmd: command.into(),
        callback: CallbackFn(0),
        error: CallbackFn(1),
        url: PAGE_ORIGIN.parse().expect("the page's origin is a web address"),
        body: InvokeBody::Json(body),
        headers: Default::default(),
        invoke_key: INVOKE_KEY.to_string(),
    };
    let answer = get_ipc_response(window, request).expect("the call is answered");
    answer.deserialize().expect("the answer reads as the page reads it")
}

/// A key pressed with no modifier, as the page sends it.
#[cfg(test)]
fn key(name: &str) -> Value {
    let modifiers = json!({"shift": false, "control": false, "alt": false, "command": false});
    json!({"input": {"kind": "Key", "key": name, "code": name, "modifiers": modifiers}})
}

#[test]
fn the_first_description_gives_every_region() {
    let (_app, window) = program();
    let described: WindowAnswer = call(&window, DESCRIBE, json!({}));
    assert!(described.top_bar.is_some() && described.sidebar.is_some() && described.page.is_some());
    assert!(described.subwindow.is_some() && described.info_bar.is_some());
}

#[test]
fn a_key_gives_back_only_the_regions_it_changed() {
    let (_app, window) = program();
    let first: WindowAnswer = call(&window, DESCRIBE, json!({}));
    let moved: WindowAnswer = call(&window, PERFORM, key("ArrowRight"));
    assert!(moved.is_only_the_page(), "the cursor moved on the page, and nothing else changed");
    assert!(moved.revision > first.revision);
}

#[test]
fn the_lights_give_the_clock_and_each_light() {
    let (_app, window) = program();
    let report: LightReport = call(&window, LIGHTS, json!({}));
    assert!(!report.clock_text.is_empty());
    assert!(!report.lights.is_empty());
}

#[test]
fn a_panic_inside_the_window_shows_in_the_info_bar_and_the_next_input_is_answered() {
    let (app, window) = program();
    let _: WindowAnswer = call(&window, DESCRIBE, json!({}));
    let failed = app.state::<SessionThread>().run(|_| panic!("a failure in the window"));
    assert_eq!(failed.err().as_deref(), Some("a failure in the window"));
    let shown: WindowAnswer = call(&window, DESCRIBE, json!({}));
    let info_bar = shown.info_bar.expect("the info bar changed");
    assert_eq!(info_bar.text, "a failure in the window");
    let answered: WindowAnswer = call(&window, PERFORM, key("ArrowRight"));
    assert!(answered.page.is_some(), "the next input still moves the cursor");
    assert_eq!(answered.info_bar.map(|bar| bar.text).as_deref(), Some(""));
}
