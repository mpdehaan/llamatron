// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page's three calls, through Tauri's test runtime, with no window and no web engine.

#[path = "../common/mod.rs"]
mod common;
mod constants;

use llamatron_ux::description::info_bar::UiInfoBarDescription;
use llamatron_ux::lights::UiLightReport;
use llamatron_ux::window::UiWindow;
use llamatron_ux_tauri::session_thread::UiSessionThread;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::test::MockRuntime;
use tauri::{App, Manager, WebviewWindow};

use crate::constants::{DESCRIBE, LIGHTS, PERFORM};

/// The window's description as the page reads it: which regions it gives, and the info bar's.
#[cfg(test)]
#[derive(Deserialize)]
struct UiWindowAnswer {
    revision: u64,
    top_bar: Option<IgnoredAny>,
    sidebar: Option<IgnoredAny>,
    page: Option<IgnoredAny>,
    subwindow: Option<IgnoredAny>,
    info_bar: Option<UiInfoBarDescription>,
}

#[cfg(test)]
impl UiWindowAnswer {
    /// Whether each region but the page is left out.
    fn is_only_the_page(&self) -> bool {
        self.page.is_some()
            && self.top_bar.is_none()
            && self.sidebar.is_none()
            && self.subwindow.is_none()
            && self.info_bar.is_none()
    }
}

/// The program on the test runtime, on Arrange.
#[cfg(test)]
fn program() -> (App<MockRuntime>, WebviewWindow<MockRuntime>) {
    common::program(UiWindow::default())
}

/// The answer to one call, as the page reads it.
#[cfg(test)]
fn call<T: DeserializeOwned>(window: &WebviewWindow<MockRuntime>, command: &str, body: Value) -> T {
    let answer = common::call(window, command, body).expect("the call is answered");
    serde_json::from_value(answer).expect("the answer reads as the page reads it")
}

/// A key pressed with no modifier, as the page sends it.
#[cfg(test)]
fn key(name: &str) -> Value {
    let modifiers = json!({"shift": false, "control": false, "alt": false, "command": false});
    json!({"input": {"kind": "Key", "key": name, "code": name, "modifiers": modifiers, "is_held": false}})
}

#[test]
fn the_first_description_gives_every_region() {
    let (_app, window) = program();
    let described: UiWindowAnswer = call(&window, DESCRIBE, json!({}));
    assert!(described.top_bar.is_some() && described.sidebar.is_some() && described.page.is_some());
    assert!(described.subwindow.is_some() && described.info_bar.is_some());
}

#[test]
fn a_key_gives_back_only_the_regions_it_changed() {
    let (_app, window) = program();
    let first: UiWindowAnswer = call(&window, DESCRIBE, json!({}));
    let moved: UiWindowAnswer = call(&window, PERFORM, key("ArrowRight"));
    assert!(moved.is_only_the_page(), "the cursor moved on the page, and nothing else changed");
    assert!(moved.revision > first.revision);
}

#[test]
fn a_file_chosen_in_the_systems_chooser_arrives_as_an_input_and_is_opened() {
    let (_app, window) = program();
    let _: UiWindowAnswer = call(&window, DESCRIBE, json!({}));
    let path = "/Users/someone/sets/duck_blur.yml";
    let chosen = json!({"input": {"kind": "Chosen", "path": path}});
    let answered: UiWindowAnswer = call(&window, PERFORM, chosen);
    let bar = answered.info_bar.expect("the info bar answers the file chosen");
    assert!(
        bar.is_refusal && bar.text.starts_with(path),
        "a file that is nowhere is refused by its path"
    );
}

#[test]
fn a_button_pressed_arrives_as_its_action() {
    let (_app, window) = program();
    let _: UiWindowAnswer = call(&window, DESCRIBE, json!({}));
    let pressed = json!({"input": {"kind": "Action", "action": "Play"}});
    let answered: UiWindowAnswer = call(&window, PERFORM, pressed);
    assert!(answered.top_bar.is_some(), "Play is lit on the top bar");
}

#[test]
fn the_lights_give_the_clock_and_each_light() {
    let (_app, window) = program();
    let report: UiLightReport = call(&window, LIGHTS, json!({}));
    assert!(!report.clock_text.is_empty());
    assert!(!report.lights.is_empty());
}

#[test]
fn a_panic_inside_the_window_shows_in_the_info_bar_and_the_next_input_is_answered() {
    let (app, window) = program();
    let _: UiWindowAnswer = call(&window, DESCRIBE, json!({}));
    let failed = app.state::<UiSessionThread>().run(|_| panic!("a failure in the window"));
    assert_eq!(failed.err().as_deref(), Some("a failure in the window"));
    let shown: UiWindowAnswer = call(&window, DESCRIBE, json!({}));
    let info_bar = shown.info_bar.expect("the info bar changed");
    assert_eq!(info_bar.text, "a failure in the window");
    let answered: UiWindowAnswer = call(&window, PERFORM, key("ArrowRight"));
    assert!(answered.page.is_some(), "the next input still moves the cursor");
    assert_eq!(answered.info_bar.map(|bar| bar.text).as_deref(), Some(""));
}
