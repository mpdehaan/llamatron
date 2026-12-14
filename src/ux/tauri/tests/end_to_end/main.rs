// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page's tests, through its test door. The tour (`tour.rs`), four tests side by side, each runs the built page
//! headless, with no window, in Playwright's WebKit (`src/ux/tauri/web/headless_page.mjs`), started once, its calls
//! answered by the program's own calls on Tauri's test runtime: `make -f Makefile.dev test-page`. Those that need the real window open it, so
//! they are ignored and run only by `make -f Makefile.dev test-window`, never in the check.

#[path = "../common/mod.rs"]
mod common;

// The tour and its parts are test code, whose checks may panic as a test's do.
#[cfg(test)]
mod arrange;
#[cfg(test)]
mod boot;
mod constants;
#[cfg(test)]
mod details;
#[cfg(test)]
mod lists;
#[cfg(test)]
mod main_paths;
#[cfg(test)]
mod menus;
#[cfg(test)]
mod tour;
#[cfg(test)]
mod window;

use std::fmt;
use std::io::{BufRead, BufReader, Lines, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use llamatron_ux::actions::menus::UiSystemItem;
use llamatron_ux::captured_pages::capture_start::UiCaptureStart;
use llamatron_ux::captured_pages::constants::CAPTURE_OPTION;
use llamatron_ux::description::arrange::UiArrangeDescription;
use llamatron_ux::description::page::UiPageDescription;
use llamatron_ux::description::sidebar::UiSidebarDescription;
use llamatron_ux::window::UiWindow;
use llamatron_ux_tauri::session_thread::UiSessionThread;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::test::MockRuntime;
use tauri::{App, Manager, WebviewWindow};

use crate::constants::{BROWSERS, BROWSERS_VARIABLE, BUILT_PAGE, HEADLESS_PAGE, NODE};

/// What starts each line the door answers with, each call the headless page makes, and each answer to a call.
const ANSWER_MARK: &str = "ANSWER ";
const CALL_MARK: &str = "CALL ";
const RESULT_MARK: &str = "RESULT ";

/// Arrange as the window first shows it, on the captures' set.
pub fn capture_arrange() -> UiArrangeDescription {
    match UiWindow::default().description().page {
        Some(UiPageDescription::Arrange(arrange)) => arrange,
        _ => panic!("the window starts on Arrange"),
    }
}

/// The sidebar as the window first shows it, on the captures' set.
pub fn first_sidebar() -> UiSidebarDescription {
    UiWindow::default()
        .description()
        .sidebar
        .expect("the window's first description holds the sidebar")
}

/// The current song of the captures' set, by its name on the top bar.
pub fn current_song() -> String {
    let top_bar = UiWindow::default().description().top_bar;
    top_bar.expect("the window's first description holds the top bar").song.name
}

/// A path from this crate's folder.
#[cfg(test)]
pub fn from_crate(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

/// A step for the page, as the page's door reads it (`src/ux/tauri/web/src/end_to_end/door.ts`): read everything a
/// stop of the tour checks (`tour::UiStopReport`); press keys in turn, each press timed to the frame that shows its
/// change, or untimed, each answered before the next; click the thing on the glass with these words, or the sidebar's row with them; drag a field's gauge to a share of its width; report the tab
/// box's size and each field's place; say what the cursor is on; scroll Arrange's grid to its far corner; click a
/// scroll arrow of the tab box a number of times; report every name on the glass; click the button that says a hint
/// under the pointer; type into the sidebar's filter box; select the filter box's text and say it; raise a system's
/// Edit item as the web engine does, by its clipboard event, in the filter box or on the page; say what the subwindow
/// shows; click the tabs' after-chevron a number of times and say which ends have more; click the back icon and say how
/// the page area is covered; click a chevron of each row of columns a number of times (before, where the number is
/// less than nothing) and say which columns show whole; double-click a named thing and say what the glass shows; say
/// the sidebar's heading and rows; click where nothing is to be clicked, on the sidebar's heading or the glass's
/// caption, and say what the cursor is on; walk the arrows over every control on the glass and say which were not
/// reached or not led back from; say what the box's boot is doing, stop its clock at a time into what it plays, or let
/// it run to its end; on the headless page alone, save a picture of the page at a path, and make
/// the page as tall as given in pixels; and, in the real window alone, a step the door does itself: choose a system's
/// Edit item, its action sent to the web view.
#[cfg(test)]
#[derive(Serialize)]
#[serde(tag = "step")]
pub enum UiDoorStep {
    Stop,
    Back,
    Columns { chevrons: i32 },
    Open { text: String },
    Sidebar,
    Button { hint: String },
    TypeFilter { text: String },
    FilterBox,
    SystemItem { event: String, in_box: bool },
    SystemItemChosen { item: UiSystemItem },
    Subwindow,
    ClickShade,
    PointerLeaves,
    Dropdowns,
    Arrows,
    TabEnds { chevrons: u32 },
    Picture { path: PathBuf },
    Height { height: u32 },
    PressInSidebar { text: String },
    Press { keys: Vec<String>, count: u32 },
    Keys { keys: Vec<String> },
    Click { text: String },
    ClickRow { text: String },
    Drag { label: String, to: f64, moves: u32 },
    Boxes,
    Cursor,
    ScrollGrid,
    ScrollArrow { down: bool, count: u32 },
    Names,
    Pluses,
    Sections,
    ClickBlank { in_sidebar: bool },
    Reach,
    Boot,
    BootAt { time: u32 },
    BootEnd,
    TypeBox { text: String },
    Field { label: String },
}

/// What the subwindow shows: its title (a dropdown's, the words of what it opened from), its shown rows' words,
/// whether it stands where it belongs (a dropdown next to what it opened from, a dialog boxed inside the page's glass),
/// and its size in the page's pixels.
#[cfg(test)]
#[derive(Deserialize, Debug)]
pub struct UiSubwindowShown {
    pub title: String,
    pub rows: Vec<String>,
    pub is_in_place: bool,
    pub width: f64,
    pub height: f64,
}

/// The pointer leaving a dropdown: whether it stood open as the pointer went from what it opened from onto it, and
/// what stands open once the pointer left both.
#[cfg(test)]
#[derive(Deserialize, Debug)]
pub struct UiPointerLeaving {
    pub stays_between: bool,
    pub left: Option<UiSubwindowShown>,
}

/// A box on the page, in the page's pixels.
#[cfg(test)]
#[derive(Deserialize, Debug, PartialEq, Clone, Copy)]
pub struct UiPageBox {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

/// The median, the 95th of 100 and the slowest of a run's times, in milliseconds.
#[cfg(test)]
#[derive(Deserialize)]
pub struct UiTimeSpread {
    median: f64,
    pub p95: f64,
    slowest: f64,
}

#[cfg(test)]
impl fmt::Display for UiTimeSpread {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "median {} ms, 95th {} ms, slowest {} ms", self.median, self.p95, self.slowest)
    }
}

/// A run of presses: llamatron's own work for each (the key to its description applied), the whole from the key to
/// the frame painted, how many showed their change on the first frame after the key, and how many changed nothing.
#[cfg(test)]
#[derive(Deserialize)]
pub struct UiPressTimes {
    count: u32,
    pub own_work: UiTimeSpread,
    whole: UiTimeSpread,
    pub painted_first: u32,
    pub unchanged: u32,
}

#[cfg(test)]
impl fmt::Display for UiPressTimes {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "{} presses; own work {}; key to frame painted {}; painted on the first frame {}; unchanged {}",
            self.count, self.own_work, self.whole, self.painted_first, self.unchanged
        )
    }
}

/// The program on Tauri's test runtime that answers the headless page's calls, and its window.
#[cfg(test)]
type UiCallAnswerer = (App<MockRuntime>, WebviewWindow<MockRuntime>);

/// A call the headless page makes, as it carries it: the call's name and its arguments.
#[cfg(test)]
#[derive(Deserialize)]
struct UiPageCall {
    cmd: String,
    args: Value,
}

/// The page running with its door open, headless or in the real window: steps are written to it, and its answers
/// read; the headless page's calls are answered on the way.
#[cfg(test)]
pub struct UiPageDoor {
    program: Child,
    steps: Option<ChildStdin>,
    answers: Lines<BufReader<ChildStdout>>,
    calls: Option<UiCallAnswerer>,
}

#[cfg(test)]
impl UiPageDoor {
    /// The built page run headless on Arrange.
    pub fn headless() -> UiPageDoor {
        let mut command = Command::new(NODE);
        command.arg(from_crate(HEADLESS_PAGE)).arg(from_crate(BUILT_PAGE));
        command.env(BROWSERS_VARIABLE, from_crate(BROWSERS));
        UiPageDoor::start(command, Some(common::program(UiWindow::on_capture(None))))
    }

    /// What `read` reads of the window the headless page's calls reach, as it stands now.
    pub fn read_window<T: Send + 'static>(
        &self,
        read: impl FnOnce(&mut UiWindow) -> T + Send + 'static,
    ) -> T {
        let (app, _window) = self
            .calls
            .as_ref()
            .expect("only the headless page's window is reached through the door");
        app.state::<UiSessionThread>().run(read).expect("the window answers")
    }

    /// The program started on Arrange, its window open.
    pub fn in_window() -> UiPageDoor {
        UiPageDoor::start(Command::new(env!("CARGO_BIN_EXE_llamatron-window")), None)
    }

    /// The program started on a capture, as its command line opens it, its window open.
    pub fn in_window_on(capture: &UiCaptureStart) -> UiPageDoor {
        let mut command = Command::new(env!("CARGO_BIN_EXE_llamatron-window"));
        command.args([CAPTURE_OPTION, capture.name()]);
        UiPageDoor::start(command, None)
    }

    fn start(mut command: Command, calls: Option<UiCallAnswerer>) -> UiPageDoor {
        let mut program = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("the program starts");
        let steps = program.stdin.take();
        let answers = BufReader::new(program.stdout.take().expect("its output")).lines();
        UiPageDoor { program, steps, answers, calls }
    }

    /// A line written to the page.
    fn send(&mut self, line: &str) {
        let steps = self.steps.as_mut().expect("the door is open");
        writeln!(steps, "{line}").expect("the line is sent");
        steps.flush().expect("the line is sent");
    }

    /// The headless page's call answered by the program's own call.
    fn answer(&mut self, call: &str) {
        let call: UiPageCall =
            serde_json::from_str(call).expect("a call reads as the page makes it");
        let (_app, window) =
            self.calls.as_ref().expect("only the headless page makes its calls through the door");
        let result = match common::call(window, &call.cmd, call.args) {
            Ok(value) => json!({ "ok": value }),
            Err(failure) => json!({ "error": failure }),
        };
        self.send(&format!("{RESULT_MARK}{result}"));
    }

    /// Keys pressed in turn, each timed to the frame that shows its change.
    pub fn press(&mut self, keys: &[&str]) -> UiPressTimes {
        let keys: Vec<String> = keys.iter().map(|key| (*key).to_string()).collect();
        let count = u32::try_from(keys.len()).expect("a few keys");
        self.ask(&UiDoorStep::Press { keys, count })
    }

    /// The page's answer to one step.
    pub fn ask<T: DeserializeOwned>(&mut self, step: &UiDoorStep) -> T {
        self.send(&serde_json::to_string(step).expect("a step is written as JSON"));
        loop {
            let line = self.answers.next().expect("the door answers").expect("its answer reads");
            if let Some(call) = line.strip_prefix(CALL_MARK) {
                self.answer(call);
            } else if let Some(answer) = line.strip_prefix(ANSWER_MARK) {
                return serde_json::from_str(answer)
                    .unwrap_or_else(|_| panic!("the door's answer reads as expected: {answer}"));
            }
        }
    }
}

/// The door closed, which ends the program.
#[cfg(test)]
impl Drop for UiPageDoor {
    fn drop(&mut self) {
        self.steps = None;
        let _ = self.program.wait();
    }
}
