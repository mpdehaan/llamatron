// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page's four calls, through Tauri's test runtime, with no window and no web engine; and a recording's cue,
//! read from the program's input.

#[path = "../common/mod.rs"]
mod common;
mod constants;

use llamatron_session::status::StatusMessage;
use llamatron_ux::lights::UiLightReport;
use llamatron_ux::testing::{recording_window, test_window};
use llamatron_ux_tauri::session_thread::UiSessionThread;
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::Deserialize;
use serde_json::{json, Value};
use tauri::test::MockRuntime;
use tauri::{App, Manager, WebviewWindow};

use crate::constants::{DESCRIBE, DESCRIBE_WHOLE, LIGHTS, PERFORM};

/// The window's description as the page reads it: which regions it gives, and the status's.
#[cfg(test)]
#[derive(Deserialize)]
struct UiWindowAnswer {
    revision: u64,
    top_bar: Option<IgnoredAny>,
    sidebar: Option<IgnoredAny>,
    page: Option<IgnoredAny>,
    page_cursor: Option<IgnoredAny>,
    subwindow: Option<IgnoredAny>,
    status: Option<StatusMessage>,
}

#[cfg(test)]
impl UiWindowAnswer {
    fn gives_every_region(&self) -> bool {
        let glass = self.top_bar.is_some() && self.sidebar.is_some() && self.page.is_some();
        glass && self.subwindow.is_some() && self.status.is_some()
    }

    /// Whether the page's cursor alone is given, every region left out.
    fn is_only_the_page_cursor(&self) -> bool {
        self.page_cursor.is_some()
            && self.page.is_none()
            && self.top_bar.is_none()
            && self.sidebar.is_none()
            && self.subwindow.is_none()
            && self.status.is_none()
    }
}

/// The program on the test runtime, on Arrange.
#[cfg(test)]
fn program() -> (App<MockRuntime>, WebviewWindow<MockRuntime>) {
    common::program(test_window())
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
    let modifiers = json!({"shift": false, "control": false, "command": false});
    json!({"input": {"kind": "Key", "key": name, "modifiers": modifiers, "is_held": false}})
}

#[test]
fn the_first_description_and_each_of_the_whole_window_give_every_region() {
    let (_app, window) = program();
    for command in [DESCRIBE, DESCRIBE_WHOLE, DESCRIBE_WHOLE] {
        let described: UiWindowAnswer = call(&window, command, json!({}));
        assert!(described.gives_every_region(), "{command}");
    }
}

#[test]
fn a_key_gives_back_only_the_regions_it_changed() {
    let (_app, window) = program();
    let first: UiWindowAnswer = call(&window, DESCRIBE, json!({}));
    let moved: UiWindowAnswer = call(&window, PERFORM, key("ArrowRight"));
    assert!(
        moved.is_only_the_page_cursor(),
        "the cursor moved on the page, and nothing else changed"
    );
    assert!(moved.revision > first.revision);
}

#[test]
fn a_file_dropped_on_the_window_arrives_as_an_input_and_is_opened() {
    let (_app, window) = program();
    let _: UiWindowAnswer = call(&window, DESCRIBE, json!({}));
    let path = "/Users/someone/sets/duck_blur.yml";
    let dropped = json!({"input": {"kind": "Dropped", "path": path}});
    let answered: UiWindowAnswer = call(&window, PERFORM, dropped);
    let bar = answered.status.expect("the status answers the file dropped");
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
    let pressed = json!({"input": {"kind": "Action", "action": "Play"}});
    let _: UiWindowAnswer = call(&window, PERFORM, pressed);
    let report: UiLightReport = call(&window, LIGHTS, json!({}));
    assert!(!report.clock.time_text.is_empty());
    assert!(!report.lights.is_empty());
}

#[test]
fn a_panic_inside_the_window_shows_in_the_status_and_the_next_input_is_answered() {
    let (app, window) = program();
    let _: UiWindowAnswer = call(&window, DESCRIBE, json!({}));
    let failed = app.state::<UiSessionThread>().run(|_| panic!("a failure in the window"));
    let said = failed.err().map(|error| error.to_string());
    assert_eq!(said.as_deref(), Some("a failure in the window"));
    let shown: UiWindowAnswer = call(&window, DESCRIBE, json!({}));
    let status = shown.status.expect("the status changed");
    assert_eq!(status.text, "a failure in the window");
    let answered: UiWindowAnswer = call(&window, PERFORM, key("ArrowRight"));
    assert!(answered.page_cursor.is_some(), "the next input still moves the cursor");
    assert_eq!(answered.status.map(|bar| bar.text).as_deref(), Some(""));
}

/// Whether a recording waits for its cue, before its input is read and once it has been read to `input`'s first line
/// or its end.
#[cfg(test)]
fn is_waiting_before_and_after(input: &'static [u8]) -> (bool, bool) {
    let session = UiSessionThread::start(recording_window());
    let is_waiting = |session: &UiSessionThread| {
        session.run(|window| window.is_launch_waiting_for_cue()).expect("the window answers")
    };
    let before = is_waiting(&session);
    session.cue_launch_on(input).join().expect("the input is read");
    (before, is_waiting(&session))
}

#[test]
fn a_line_of_input_cues_a_recording() {
    let line = b"\n";
    assert_eq!(is_waiting_before_and_after(line), (true, false));
}

#[test]
fn the_end_of_the_input_cues_a_recording() {
    let nothing = b"";
    assert_eq!(is_waiting_before_and_after(nothing), (true, false));
}
