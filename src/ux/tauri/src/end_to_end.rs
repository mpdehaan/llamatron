// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The test door, built only with the feature `end-to-end`. The window opens off the visible screen, where the system
//! still draws it, so frames keep coming and its timings stay real. Each line of standard input is a step for the
//! page, sent to it as an event; the page runs the step through the same listeners a person's key or click reaches
//! and answers through `door_answer`; each answer goes out as one line of standard output after `ANSWER`. Choosing a
//! system's Edit item is the one step the door does itself, as the system's menu would, answering null. The door
//! waits for the page to answer before it reads the first step, and the program ends when standard input does.

use std::io::BufRead;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use llamatron_ux::description::menu_bar::SystemMenuItem;
use serde::Deserialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, Runtime, State, WebviewWindow};

use crate::constants::READY_ANSWER;
use crate::platform::choose_system_item;

/// Far past the screen's top left corner; the system keeps a sliver of the window at the screen's edge.
const OFF_SCREEN: PhysicalPosition<i32> = PhysicalPosition { x: -6000, y: -6000 };
/// The event that carries a step to the page.
const STEP_EVENT: &str = "door-step";
/// The step that asks whether the page listens.
const READY_STEP: &str = "Ready";
/// How often the page is asked whether it listens while it loads, and for how long.
const READY_ASKED_EVERY: Duration = Duration::from_millis(100);
const READY_WAIT: Duration = Duration::from_secs(30);
/// The longest a step may take, a long run of timed presses included.
const STEP_WAIT: Duration = Duration::from_secs(300);
/// What starts each answer's line, and the line written where the page did not answer.
const ANSWER_MARK: &str = "ANSWER";
const NO_ANSWER: &str = "the page did not answer";

/// The step the door does itself, as the system's menu would: a system's Edit item chosen.
#[derive(Deserialize)]
#[serde(tag = "step")]
enum UiDoorOwnStep {
    SystemItemChosen { item: SystemMenuItem },
}

/// Where the page's answers arrive.
pub(crate) struct UiTestDoor {
    answers: Sender<String>,
}

/// The page's answer to the step it was given.
#[tauri::command]
#[expect(clippy::needless_pass_by_value, reason = "Tauri hands a command its state by value")]
pub(crate) fn door_answer(door: State<'_, UiTestDoor>, text: String) {
    let _ = door.answers.send(text);
}

/// The window placed off the visible screen, and the door opened on a thread of its own.
pub(crate) fn open<R: Runtime>(app: &AppHandle<R>, window: &WebviewWindow<R>) -> tauri::Result<()> {
    window.set_position(OFF_SCREEN)?;
    let (answers, arriving) = channel();
    app.manage(UiTestDoor { answers });
    let app = app.clone();
    let window = window.clone();
    thread::spawn(move || serve(&app, &window, &arriving));
    Ok(())
}

/// Every step of standard input answered, once the page listens: a system's Edit item chosen by the door itself, any
/// other step sent to the page; then the program ends.
fn serve<R: Runtime>(app: &AppHandle<R>, window: &WebviewWindow<R>, arriving: &Receiver<String>) {
    if is_page_listening(app, arriving) {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            println!("{ANSWER_MARK} {}", answer(app, window, arriving, line));
        }
    } else {
        println!("{ANSWER_MARK} {NO_ANSWER}");
    }
    app.exit(0);
}

/// One step's answer: the door's own step done, null where it went well; any other step the page's answer.
fn answer<R: Runtime>(
    app: &AppHandle<R>,
    window: &WebviewWindow<R>,
    arriving: &Receiver<String>,
    line: String,
) -> String {
    match serde_json::from_str::<UiDoorOwnStep>(&line) {
        Ok(UiDoorOwnStep::SystemItemChosen { item }) => match choose_system_item(window, item) {
            Ok(()) => Value::Null.to_string(),
            Err(failure) => failure.to_string(),
        },
        Err(_) => {
            let _ = app.emit(STEP_EVENT, line);
            next_answer(arriving, STEP_WAIT).unwrap_or_else(|| NO_ANSWER.to_string())
        }
    }
}

/// Whether the page answers the ready step, asked again and again while it loads.
fn is_page_listening<R: Runtime>(app: &AppHandle<R>, arriving: &Receiver<String>) -> bool {
    let ready = serde_json::json!({ "step": READY_STEP }).to_string();
    let started = Instant::now();
    while started.elapsed() < READY_WAIT {
        let _ = app.emit(STEP_EVENT, &ready);
        if arriving.recv_timeout(READY_ASKED_EVERY).is_ok() {
            return true;
        }
    }
    false
}

/// The page's next answer within `wait`, past any late answer to the ready step.
fn next_answer(arriving: &Receiver<String>, wait: Duration) -> Option<String> {
    let started = Instant::now();
    loop {
        let left = wait.checked_sub(started.elapsed())?;
        let answer = arriving.recv_timeout(left).ok()?;
        if answer != READY_ANSWER {
            return Some(answer);
        }
    }
}
