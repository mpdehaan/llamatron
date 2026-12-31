// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The page's tests, through its test door. The tours (`tour.rs`), tests side by side, each run the built page
//! headless, with no window, in Playwright's WebKit (`src/ux/tauri/web/headless_page.mjs`), started once, its calls
//! answered by the program's own calls on Tauri's test runtime. The check runs them. Those that need the real window
//! open it, so they are ignored and run only by `make -f Makefile.dev test-window`, never in the check.

#[path = "../common/mod.rs"]
mod common;

// The tour and its parts are test code, whose checks may panic as a test's do.
#[cfg(test)]
mod arrange;
#[cfg(test)]
mod arrange_in_use;
#[cfg(test)]
mod boot;
#[cfg(test)]
mod chord_window;
mod constants;
use constants::DESCRIBE_CALL;
#[cfg(test)]
mod components;
#[cfg(test)]
mod details;
#[cfg(test)]
mod dialog_tabs;
#[cfg(test)]
mod drags;
#[cfg(test)]
mod edits;
#[cfg(test)]
mod every_page;
#[cfg(test)]
mod import_midi;
#[cfg(test)]
mod instrument_tiles;
#[cfg(test)]
mod instrument_work;
#[cfg(test)]
mod joined_tabs;
#[cfg(test)]
mod keyboard;
#[cfg(test)]
mod keyswitch_map;
#[cfg(test)]
mod lists;
#[cfg(test)]
mod long_plugin_name;
#[cfg(test)]
mod main_paths;
#[cfg(test)]
mod menus;
#[cfg(test)]
mod midi_device;
#[cfg(test)]
mod page_buttons;
#[cfg(test)]
mod pattern_in_use;
#[cfg(test)]
mod pictures;
#[cfg(test)]
mod roll;
mod roll_behind;
#[cfg(test)]
mod single_tab;
#[cfg(test)]
mod status;
#[cfg(test)]
mod top_box;
#[cfg(test)]
mod tour;
#[cfg(test)]
mod window;

use std::fmt;
use std::io::{BufRead, BufReader, Lines, Write};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use llamatron_model::commands::menus::SystemMenuItem;
use llamatron_model::pages::lists::ListGroupKind;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_ux::description::arrange::UiArrangeDescription;
use llamatron_ux::description::details::UiDetailsDescription;
use llamatron_ux::description::drag::UiDragLook;
use llamatron_ux::description::list::UiListRow;
use llamatron_ux::description::page::UiPageDescription;
use llamatron_ux::description::sidebar::UiSidebarDescription;
#[cfg(test)]
use llamatron_ux::lights::UiLightReport;
use llamatron_ux::testing::constants::{ENGINE_FIELD, TEST_SCENE, TEST_TRACK};
use llamatron_ux::testing::{test_window, UiDescriptionReader};
use llamatron_ux::window::constants::STRESS_TABLE_OPTION;
use llamatron_ux::window::input::UiClickCount;
use llamatron_ux::window::targets::UiTargetId;
use llamatron_ux::window::UiWindow;
use llamatron_ux_tauri::session_thread::UiSessionThread;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::test::MockRuntime;
use tauri::{App, Manager, WebviewWindow};

use crate::constants::{
    BROWSERS, BROWSERS_VARIABLE, BUILT_PAGE, HEADLESS_PAGE, NODE, PICTURES_WINDOW,
};
#[cfg(test)]
use crate::constants::{LIGHTS_CALL, MOST_ANSWERS_TO_SILENCE};
#[cfg(test)]
use crate::pictures::{UiAwaitedPicture, UiMotion, UiPictures};

/// The window program's configuration, which declares the window's least size.
const WINDOW_CONFIG: &str = include_str!("../../tauri.conf.json");

/// What starts each line the door answers with, each call the headless page makes, and each answer to a call.
const ANSWER_MARK: &str = "ANSWER ";
const CALL_MARK: &str = "CALL ";
const RESULT_MARK: &str = "RESULT ";
/// What the test runtime panics with as it refuses to quit, as it refuses anything it has not built.
const NOT_BUILT_IN_TEST_RUNTIME: &str = "not implemented";

/// Arrange as the window first shows it, on the tests' set.
#[cfg(test)]
pub fn test_arrange() -> UiArrangeDescription {
    match test_window().description().page {
        Some(UiPageDescription::Arrange(arrange)) => *arrange,
        _ => panic!("the window starts on Arrange"),
    }
}

/// The sidebar on the tests' set, the list of its patterns open.
#[cfg(test)]
pub fn first_sidebar() -> UiSidebarDescription {
    let mut reader = UiDescriptionReader::new();
    reader.show_mode(lists::PATTERNS);
    reader.sidebar().cloned().expect("the window describes the sidebar")
}

/// The current song of the tests' set, by its name on the top bar.
#[cfg(test)]
pub fn current_song() -> String {
    let top_bar = test_window().description().top_bar;
    top_bar.expect("the window's first description holds the top bar").song.name
}

/// The first track of the tests' set's Arrange, by its name, and its Track and Instrument pages on every tab, each
/// page opened from the track's header and each tab clicked in turn.
#[cfg(test)]
pub fn first_track_tabs() -> (String, Vec<(TrackHalf, UiDetailsDescription)>) {
    let track = test_arrange().tracks().next().map(|track| track.name.clone());
    let track = track.expect("the tests' set has a track");
    let mut tabs = Vec::new();
    for half in TrackHalf::ALL {
        let mut reader = UiDescriptionReader::new();
        match half {
            TrackHalf::Track => {
                let place = reader.track_header(&track);
                reader.click_place(&place, UiClickCount::Double);
            }
            TrackHalf::Instrument => reader.open_instrument(&track),
        }
        for title in tab_titles(&reader) {
            reader.click(&title, UiClickCount::Single);
            tabs.extend(reader.details().cloned().map(|page| (half, page)));
        }
    }
    (track, tabs)
}

/// A reader on the first track's Instrument page.
#[cfg(test)]
fn on_first_track_instrument() -> UiDescriptionReader {
    let track = test_arrange().tracks().next().map(|track| track.name.clone());
    let track = track.expect("the tests' set has a track");
    let mut reader = UiDescriptionReader::new();
    reader.open_instrument(&track);
    reader
}

/// The titles of the tabs a reader's page shows.
#[cfg(test)]
fn tab_titles(reader: &UiDescriptionReader) -> Vec<String> {
    let titles = reader.details().into_iter().flat_map(|page| &page.tabs.labels);
    titles.map(|tab| tab.title.clone()).collect()
}

/// The words of the buttons under the notes of the pattern a reader's page shows.
#[cfg(test)]
fn box_button_labels(reader: &UiDescriptionReader) -> Vec<String> {
    let buttons = reader.details().into_iter().flat_map(|page| &page.box_buttons);
    buttons.map(|button| button.label.clone()).collect()
}

/// Each engine the first track's Engine offers but the one it plays on, with the tabs its Instrument page then shows.
#[cfg(test)]
pub fn first_track_engines() -> Vec<(String, Vec<String>)> {
    let opened = || {
        let mut reader = on_first_track_instrument();
        reader.click(ENGINE_FIELD, UiClickCount::Single);
        reader
    };
    let first = opened();
    let current = first.value(ENGINE_FIELD);
    let others = first.subwindow_rows().into_iter().filter(|engine| engine != current);
    let tabs = |engine: String| {
        let mut reader = opened();
        reader.click_subwindow_row(&engine);
        (engine, tab_titles(&reader))
    };
    others.map(tabs).collect()
}

/// The patterns the tests' clip plays, by name, and the first pattern the sidebar's Patterns mode lists that the clip
/// does not play, of the clip's kind: one shown with the icon its first pattern's row shows.
#[cfg(test)]
pub fn clip_patterns_and_another(patterns: &str) -> (Vec<String>, String) {
    let mut reader = UiDescriptionReader::new();
    reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double);
    let played = reader.clip_patterns();
    reader.click_mode(patterns);
    let listed = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
    let first = listed.iter().find(|row| played.first().is_some_and(|name| name == row.name()));
    let icon = first.and_then(|row| row.icon);
    let is_another = |row: &&UiListRow| {
        row.icon.is_some() && row.icon == icon && !played.iter().any(|name| name == row.name())
    };
    let another =
        listed.iter().find(is_another).expect("the set has another pattern of the clip's kind");
    (played, another.name().to_string())
}

/// The tests' set's pattern groups as the sidebar's Patterns mode offers them, each by its name with its patterns'
/// names in the list's order, as their headings stand in the list; the patterns in no group left out.
#[cfg(test)]
pub fn pattern_groups(patterns: &str) -> Vec<(String, Vec<String>)> {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(patterns);
    let rows = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    let mut is_named = false;
    for row in &rows {
        match &row.group {
            Some(ListGroupKind::Named(name)) => {
                groups.push((name.clone(), Vec::new()));
                is_named = true;
            }
            Some(ListGroupKind::Ungrouped) => is_named = false,
            None if is_named => {
                if let Some((_, names)) = groups.last_mut() {
                    names.push(row.name().to_string());
                }
            }
            None => {}
        }
    }
    groups
}

/// A path from this crate's folder.
#[cfg(test)]
pub fn from_crate(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

/// The window's least width and height, in the page's pixels, as the window program's configuration declares them.
#[cfg(test)]
pub fn least_window() -> (u32, u32) {
    let config: tauri::Config =
        serde_json::from_str(WINDOW_CONFIG).expect("the window program's configuration reads");
    let window = config.app.windows.first().expect("the configuration declares the window");
    let least = |length: Option<f64>| length.expect("the window declares its least size") as u32;
    (least(window.min_width), least(window.min_height))
}

/// A step for the page, as the page's door reads it (`src/ux/tauri/web/src/tests/door.ts`): read everything a
/// stop of the tour checks (`tour::UiStopReport`); press keys in turn, each press timed to the frame that shows its
/// change, or untimed, each answered before the next; press an arrow until the cursor stops, saying what it was on
/// after each press; click the thing on the glass with these words, or the sidebar's row with them; click the place a
/// target names a number of times in a row; drag a field's gauge to a share of its width; report the tab
/// box's size and each field's place; report every element's box; say what the status tells; say what the cursor is on; scroll Arrange's grid to its far corner; click a
/// scroll arrow of the tab box a number of times; report every name on the glass; click the button that says a hint
/// under the pointer; press a row of the sidebar or a list's button and hold it while the page answers, then let go;
/// type into the sidebar's filter box; select the filter box's text and say it; raise a system's
/// Edit item as the web engine does, by its clipboard event, in the filter box or on the page; say which of the top
/// bar's things are shown; say what the line over the page names; say what the subwindow
/// shows; click in the corner cut from a tab and say which tab is chosen; click the tabs' after-chevron a number of times
/// and say which ends have more; click the llama and say how
/// the page area is covered; click a chevron of each row of columns a number of times (before, where the number is
/// less than nothing) and say which columns show whole and which texts a chevron stands over; double-click a named
/// thing and say what the glass shows; press the glass's drawing on a
/// character, move to another and let go there, and say the drawing's lines; press one character of it by either
/// button, or press nothing, and say its lines and where its cursor is; press every place of the glass a cursor can be
/// on in its middle and say what is wrong with any; say
/// the sidebar's heading and rows; click where nothing is to be clicked, on the sidebar's heading or the page's own
/// glass, and say what the cursor is on; walk the arrows over every control on the glass and say which were not
/// reached or not led back from; say what the box's boot is doing, stop its clock at a time into what it plays, or let
/// it run to its end; on the headless page alone, save a picture of the page at a path, and make
/// the page as tall as given in pixels; and, in the real window alone, a step the door does itself: choose a system's
/// Edit item, its action sent to the web view.
#[cfg(test)]
#[derive(Serialize, Debug)]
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
    SystemItemChosen { item: SystemMenuItem },
    Subwindow,
    ClickShade,
    Dropdowns,
    Arrows,
    TabEnds { chevrons: i32 },
    Picture { path: PathBuf },
    Size { width: u32, height: u32 },
    PressInSidebar { text: String },
    Press { keys: Vec<String>, count: u32 },
    Keys { keys: Vec<String> },
    KeyUntilStopped { key: String },
    Click { text: String },
    ClickRow { text: String },
    ClickPlace { target: UiTargetId, count: u32 },
    Drag { label: String, to: f64, moves: u32 },
    DragOver { from: String, onto: String },
    DragRowOver { from: String, onto: String },
    DragPlaces { from: UiTargetId, onto: UiTargetId, landing: UiTargetId, look: UiDragLook },
    LetGo,
    DragDrawing { from: (u32, u32), to: (u32, u32) },
    ClickDrawing { at: (u32, u32), is_second: bool },
    Drawing,
    Places,
    PointOver { at: (u32, u32) },
    ClickRowCell { label: String },
    Boxes,
    Cursor,
    ScrollGrid,
    ScrollMark { place: UiScrolledPlace, across: bool },
    Names,
    Pluses,
    Gaps,
    BoxButtons,
    TopBar,
    ClickBlank { in_sidebar: bool },
    Reach,
    Boot,
    BootAt { time: u32 },
    BootEnd,
    TypeBox { text: String },
    Field { label: String },
    DoubleClick { text: String },
    ClickToggle { label: String },
    GlassType,
    Parts,
    Status,
    ContextBar,
    DropFile { path: PathBuf },
    BoxesShown,
    BoxesChanged { keys: Vec<String>, frames: u32 },
    HoldPlace { target: UiTargetId },
    ClickTabCorner { text: String },
    PatternShown,
    TurnWheel { lines: f64, turns: u32 },
    DragMap { from: f64, to: f64 },
    KeyWork { key: String },
}

/// What the subwindow shows: its title (a dropdown's, the words of what it opened from), its shown rows' words,
/// whether it is where it belongs (a dropdown next to what it opened from, a dialog centered on the window's glass), its
/// size in the page's pixels, and the problems of each text it shows cut (layout rule 16).
#[cfg(test)]
#[derive(Deserialize, Debug)]
pub struct UiSubwindowShown {
    pub title: String,
    pub rows: Vec<String>,
    pub is_in_place: bool,
    pub width: f64,
    pub height: f64,
    pub cut: Vec<String>,
}

/// A place whose area scrolls beside its scroll mark: a page's tab box or, where the page has a line above its tabs, the
/// whole page; a dialog's text; Arrange's grid.
#[cfg(test)]
#[derive(Serialize, Debug, Clone, Copy)]
pub enum UiScrolledPlace {
    WholePage,
    TabBox,
    Dialog,
    Arrange,
}

/// A scroll mark's block dragged along its track: whether its area holds more than it shows that way, whether the mark
/// shows, how far down or across the area stood before, how far the area and the block moved, in the page's pixels, and
/// how far the glass itself scrolled.
#[cfg(test)]
#[derive(Deserialize, Debug)]
pub struct UiMarkScroll {
    pub overflows: bool,
    pub is_shown: bool,
    pub stood_at: f64,
    pub moved: f64,
    pub block_moved: f64,
    pub glass: f64,
}

#[cfg(test)]
impl UiMarkScroll {
    /// Whether the mark shows exactly where its area holds more than it shows, and a drag of its block moves both the
    /// block and the area, the glass itself left in place.
    pub fn is_right(&self) -> bool {
        let is_dragged =
            self.moved > 0.0 && self.block_moved > 0.0 && self.glass.abs() < f64::EPSILON;
        self.overflows == self.is_shown && (!self.is_shown || is_dragged)
    }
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
/// read; the headless page's calls are answered on the way, the next of the name given as failing with a failure.
#[cfg(test)]
pub struct UiPageDoor {
    program: Child,
    steps: Option<ChildStdin>,
    answers: Lines<BufReader<ChildStdout>>,
    calls: Option<UiCallAnswerer>,
    failing: Option<&'static str>,
    quits: usize,
    pictures: UiPictures,
    motion: UiMotion,
}

#[cfg(test)]
impl UiPageDoor {
    /// The built page run headless on a window, at Arrange.
    pub fn headless(window: UiWindow) -> UiPageDoor {
        let mut command = Command::new(NODE);
        let (width, height) = PICTURES_WINDOW;
        command.arg(from_crate(HEADLESS_PAGE)).arg(from_crate(BUILT_PAGE));
        command.arg(width.to_string()).arg(height.to_string());
        command.env(BROWSERS_VARIABLE, from_crate(BROWSERS));
        UiPageDoor::start(command, Some(common::program(window)))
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
        UiPageDoor::start(Command::new(env!("CARGO_BIN_EXE_llamatron")), None)
    }

    /// The program started on the stress table, as its command line opens it, its window open.
    pub fn in_window_on_stress_table() -> UiPageDoor {
        let mut command = Command::new(env!("CARGO_BIN_EXE_llamatron"));
        command.arg(STRESS_TABLE_OPTION);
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
        let pictures = UiPictures::from_environment();
        let motion = UiMotion::Still;
        UiPageDoor { program, steps, answers, calls, failing: None, quits: 0, pictures, motion }
    }

    /// A line written to the page.
    fn send(&mut self, line: &str) {
        let steps = self.steps.as_mut().expect("the door is open");
        writeln!(steps, "{line}").expect("the line is sent");
        steps.flush().expect("the line is sent");
    }

    /// How many times the program quit, as Quit and a quit dialog's answer quit it.
    pub fn quits(&self) -> usize {
        self.quits
    }

    /// The next call of a name fails, as a call fails whose work in the program broke off.
    pub fn fail_next(&mut self, call: &'static str) {
        self.failing = Some(call);
    }

    /// Whether the call given to fail has been made.
    pub fn has_failed(&self) -> bool {
        self.failing.is_none()
    }

    /// The headless page's call answered by the program's own call; the program quitting, which the test runtime
    /// cannot do, noted and answered by the window as it stands. The test runtime refuses to quit by panicking, as it
    /// refuses anything it has not built; any other panic goes on.
    fn answer(&mut self, call: &str) {
        let call: UiPageCall =
            serde_json::from_str(call).expect("a call reads as the page makes it");
        if self.failing.take_if(|failing| *failing == call.cmd).is_some() {
            return self.send(&format!("{RESULT_MARK}{}", json!({ "error": call.cmd })));
        }
        let (_app, window) =
            self.calls.as_ref().expect("only the headless page makes its calls through the door");
        let performed =
            catch_unwind(AssertUnwindSafe(|| common::call(window, &call.cmd, call.args)));
        let answered = performed.unwrap_or_else(|refusal| {
            if refusal.downcast_ref::<&str>() != Some(&NOT_BUILT_IN_TEST_RUNTIME) {
                resume_unwind(refusal);
            }
            self.quits += 1;
            common::call(window, DESCRIBE_CALL, json!({}))
        });
        if let (LIGHTS_CALL, Ok(lights)) = (call.cmd.as_str(), &answered) {
            self.motion = motion_of(lights);
        }
        let result = match answered {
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

    /// Waits until nothing on the page moves, as after a note that a key played has ended.
    fn wait_until_still(&mut self) {
        let is_still = (0..MOST_ANSWERS_TO_SILENCE).any(|_| {
            let _: Value = self.ask(&UiDoorStep::Keys { keys: Vec::new() });
            self.motion == UiMotion::Still
        });
        assert!(is_still, "something on the page never stops moving");
    }

    /// Takes the picture of the page by the name of what it shows, where a table asks for it and a record of the window
    /// is being made: as it is now, or once nothing moves where the table names it as a still one.
    pub(crate) fn picture(&mut self, name: &str) {
        let Some(UiAwaitedPicture { path, motion }) = self.pictures.take_awaited(name) else {
            return;
        };
        if motion == UiMotion::Still && self.motion == UiMotion::Moving {
            self.wait_until_still();
        }
        let _: String = self.ask(&UiDoorStep::Picture { path });
    }

    /// The files of the pictures that the tables ask of the test and that it has not shown.
    pub(crate) fn awaited_pictures(&self) -> Vec<&'static str> {
        self.pictures.awaited()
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

/// Whether anything moves, by the page's lights as they were sent to it: something plays or blinks, or the page still
/// shows the output of what last played.
#[cfg(test)]
fn motion_of(lights: &Value) -> UiMotion {
    let lights =
        UiLightReport::deserialize(lights).expect("the lights read as the page reads them");
    if lights.is_moving || lights.output.is_some() {
        UiMotion::Moving
    } else {
        UiMotion::Still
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
