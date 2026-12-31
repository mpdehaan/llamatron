// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tests' one reader of the window: it says what a person would see, by
//! the words on the page, and presses keys and clicks and drags named things through `UiWindow::perform`, moving the
//! cursor to a named row by what is under it, never by counting presses. A question it cannot answer is added here.

mod arrange;
mod arrows;
mod bars;
pub mod constants;
mod finding;
#[cfg(test)]
pub(crate) mod listened;
pub mod live_pages;
pub mod pattern_cells;
#[cfg(test)]
pub(crate) mod record;
pub mod roll;
pub mod sent;

use std::collections::BTreeMap;
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::tab_name::TabName;
use llamatron_document::testing::fixtures::with_fixed_random;
use llamatron_document::Document;
use llamatron_drawing::clip_picture::ClipPicture;
use llamatron_drawing::drawn::{
    DotArea, Drawing, Primitive, Role, TrackColor, DOTS_ACROSS, DOTS_DOWN,
};
use llamatron_drawing::part_drawing::PartDrawing;
#[cfg(test)]
use llamatron_engine::realizer::TEST_SEED;
use llamatron_math::constants::units::HALVES;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::lists::{ListGroupKind, ListRowId};
#[cfg(test)]
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::dragging::LandingKind;
use llamatron_session::input::key::Key;
use llamatron_session::launch::LaunchOptions;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::KeyRegion;
use llamatron_session::set_session::SetSession;
use llamatron_session::status::StatusMessage;
use llamatron_strings::labels::MSG_ENABLED_LABEL;
use llamatron_strings::text::window::MSG_WINDOW_ADD_PATTERN;

use crate::description::boot::UiBootDescription;
use crate::description::button_bar::UiBarButton;
use crate::description::context_bar::{UiContextBarDescription, UiContextCell};
use crate::description::details::{
    UiColumnDescription, UiDetailsDescription, UiFieldControl, UiFieldDescription, UiTabLabel,
};
use crate::description::drag::UiDragDescription;
use crate::description::drawing::UiDrawing;
use crate::description::legend::UiLegendDescription;
use crate::description::list::{UiListDescription, UiListRow};
use crate::description::menu_bar::{MenuEntry, UiMenuItem, UiShortcut, MENU_BAR};
use crate::description::page::UiPageDescription;
use crate::description::pattern_row::UiPlacedPattern;
use crate::description::sidebar::UiSidebarDescription;
use crate::description::subwindow::{UiDropdownAnchor, UiSearchLine, UiSubwindowDescription};
use crate::description::top_bar::UiTopBarDescription;
use crate::description::window::{UiCursorRegion, UiScroll, UiWindowDescription};
use crate::keys::key_names::{NAMED_KEYS, SPACE_BAR};
use crate::lights::{UiLightReport, UiLightState};
use crate::testing::constants::{MODULATOR_SWITCH, PRESET_FIELD, TEST_SET};
use crate::testing::finding::expect_shown;
use crate::testing::sent::UiLastSent;
use crate::window::engine_request::UiEngineRequest;
use crate::window::input::{
    UiChosenAction, UiClickCount, UiDragPhase, UiDragStep, UiGlassRoom, UiGridCell, UiKeyStroke,
    UiLegendClick, UiModifiers, UiPointerButton, UiPointerPress, UiRegionClick, UiTextEntry,
    UiUserInput,
};
use crate::window::keyboard_keys::KeyMessage;
use crate::window::targets::{UiTargetId, UiTargetTable};
use crate::window::UiWindow;

/// The time between two frames of the screen, and the most of them that a wait for pictures takes.
const FRAME: Duration = Duration::from_millis(16);
const MOST_FRAMES: usize = 1_000;
/// The most rows a move to a named row passes before it gives up.
const MOST_ROWS: usize = 200;

/// The window as it starts on the tests' set, on Arrange.
pub fn test_window() -> UiWindow {
    window_of(Path::new(TEST_SET))
}

/// The window as it starts on the tests' set for a recording, waiting for its cue.
#[expect(
    clippy::expect_used,
    reason = "the tests' set's song ends, so its recording is never refused"
)]
pub fn recording_window() -> UiWindow {
    let mut window = test_window();
    let recording = LaunchOptions { for_recording: true, ..LaunchOptions::default() };
    window.begin_launch(recording).expect("the tests' set's song ends");
    window
}

/// The window as it starts on a set file of the repository, on Arrange, what it draws at random the same in every run.
#[expect(clippy::panic, reason = "the tests open only the repository's sets")]
pub fn window_of(set: &Path) -> UiWindow {
    let document = Document::open(set).unwrap_or_else(|error| panic!("{}: {error}", set.display()));
    window_on(document)
}

/// The window as it starts on an open set, on Arrange, what it draws at random the same in every run.
pub fn window_on(document: Document) -> UiWindow {
    UiWindow::new(SetSession::new(with_fixed_random(document)))
}

/// What opens a page for a test's case, giving a reader of it with the cursor where the case begins.
pub type UiReaderOpening = fn() -> UiDescriptionReader;

/// A window, and what it shows: the last description of each region.
pub struct UiDescriptionReader {
    window: UiWindow,
    last_sent: UiLastSent,
    boot: Option<UiBootDescription>,
    top_bar: Option<UiTopBarDescription>,
    sidebar: Option<UiSidebarDescription>,
    context_bar: Option<UiContextBarDescription>,
    page: Option<UiPageDescription>,
    legend: Option<UiLegendDescription>,
    subwindow: Option<UiSubwindowDescription>,
    status: Option<StatusMessage>,
    drag: Option<UiDragDescription>,
    /// The step that lets go of what a test has dragged; none while it drags nothing.
    letting_go: Option<UiUserInput>,
    scroll: Option<UiScroll>,
    clip_pictures: BTreeMap<String, ClipPicture>,
    brought_pictures: Vec<String>,
    part_pictures: BTreeMap<String, PartDrawing>,
}

impl UiDescriptionReader {
    /// The window as it starts on the tests' set, on Arrange.
    pub fn new() -> UiDescriptionReader {
        UiDescriptionReader::of(test_window())
    }

    /// A reader of a window as it stands.
    pub fn of(window: UiWindow) -> UiDescriptionReader {
        let mut reader = UiDescriptionReader {
            window,
            last_sent: UiLastSent::new(&UiWindowDescription::default()),
            boot: None,
            top_bar: None,
            sidebar: None,
            context_bar: None,
            page: None,
            legend: None,
            subwindow: None,
            status: None,
            drag: None,
            letting_go: None,
            scroll: None,
            clip_pictures: BTreeMap::new(),
            brought_pictures: Vec::new(),
            part_pictures: BTreeMap::new(),
        };
        let described = reader.window.whole_description();
        reader.apply(described);
        reader
    }

    /// A reader of a window on an open set, whose song plays on a clock that the test moves on by hand, what it chooses at
    /// random as it plays the same in every run.
    #[cfg(test)]
    pub(crate) fn from_document_on_clock(
        document: Document,
        clock: &TestClock,
    ) -> UiDescriptionReader {
        let mut session = SetSession::new(with_fixed_random(document));
        session.playback.use_test_clock(clock);
        session.playback.seed_plays(TEST_SEED);
        UiDescriptionReader::of(UiWindow::new(session))
    }

    /// Ask the window what it shows now, keeping each region it gives.
    pub fn read(&mut self) {
        let described = self.window.description();
        self.apply(described);
    }

    fn apply(&mut self, described: UiWindowDescription) {
        self.last_sent = UiLastSent::new(&described);
        self.boot = described.boot.or(self.boot.take());
        self.top_bar = described.top_bar.or(self.top_bar.take());
        self.sidebar = described.sidebar.or(self.sidebar.take());
        if let (Some(sidebar), Some(cursor)) = (self.sidebar.as_mut(), described.sidebar_cursor) {
            sidebar.set_cursor_part(cursor);
        }
        self.context_bar = described.context_bar.or(self.context_bar.take());
        self.page = described.page.or(self.page.take());
        if let (Some(page), Some(cursor)) = (self.page.as_mut(), described.page_cursor) {
            page.set_cursor_part(cursor);
        }
        self.legend = described.legend.or(self.legend.take());
        self.subwindow = described.subwindow.or(self.subwindow.take());
        self.status = described.status.or(self.status.take());
        self.drag = described.drag;
        self.scroll = described.scroll;
        self.brought_pictures = described.clip_pictures.keys().cloned().collect();
        self.clip_pictures.extend(described.clip_pictures);
        self.part_pictures.extend(described.part_pictures);
    }

    /// What the window sent to its page after the last input.
    pub fn last_sent(&self) -> &UiLastSent {
        &self.last_sent
    }

    pub fn is_boot_played(&self) -> bool {
        self.boot.as_ref().is_some_and(|boot| boot.is_played)
    }

    /// The picture Arrange's clips show of a pattern, as last brought.
    pub fn clip_picture(&self, pattern: &str) -> Option<&ClipPicture> {
        self.clip_pictures.get(pattern)
    }

    /// The patterns whose pictures the last description alone brought.
    pub fn brought_pictures(&self) -> &[String] {
        &self.brought_pictures
    }

    /// The pictures of the parts of the instrument shown, by the parts' keys, as last brought.
    pub fn part_pictures(&self) -> &BTreeMap<String, PartDrawing> {
        &self.part_pictures
    }

    /// Frames of the screen, as the page asks for them, until nothing on the page moves and no picture is still to
    /// arrive, and what it then shows read.
    #[track_caller]
    #[expect(clippy::panic, reason = "a wait that never ends fails its test")]
    pub fn wait_for_pictures(&mut self) {
        for _ in 0..MOST_FRAMES {
            let report = self.window.frame();
            if report.is_page_changed {
                self.read();
            }
            if !report.is_moving {
                return;
            }
            sleep(FRAME);
        }
        panic!("the page still moves after {MOST_FRAMES} frames");
    }

    /// The way the page is told to scroll by the last description, where it is told to.
    pub fn scrolled(&self) -> Option<UiScroll> {
        self.scroll
    }

    /// The window read, for what the set then holds.
    pub fn window(&self) -> &UiWindow {
        &self.window
    }

    /// What moves at the screen's rate, as it is before the window's next tick.
    pub fn lights(&self) -> UiLightReport {
        self.window.lights()
    }

    /// Do something to the window that no key or click does, such as putting the cursor back where it was, and read what
    /// it then shows.
    #[cfg(test)]
    pub(crate) fn change_window<T>(&mut self, change: impl FnOnce(&mut UiWindow) -> T) -> T {
        let changed = change(&mut self.window);
        self.read();
        changed
    }

    /// The window itself, as the reader leaves it.
    pub fn into_window(self) -> UiWindow {
        self.window
    }

    /// Send an input and read what the window then shows; what the engine is asked for.
    pub fn send(&mut self, input: UiUserInput) -> Vec<UiEngineRequest> {
        let asked = self.window.perform(input);
        self.read();
        asked
    }

    /// Click the close button of the system's title bar.
    pub fn close_window(&mut self) -> Vec<UiEngineRequest> {
        self.send(UiUserInput::Closing)
    }

    /// Make the window larger or smaller, so that its glass has this room.
    pub fn resize_glass(&mut self, room: UiGlassRoom) -> Vec<UiEngineRequest> {
        self.send(UiUserInput::Room(room))
    }

    /// A MIDI keyboard's key pressed or let go, as the keyboard sends it, and read what the window then shows.
    pub fn take_midi_key(&mut self, key: KeyMessage) {
        self.window.take_key(key);
        self.read();
    }

    /// One of the window's ticks between inputs, as its program runs them, and read what the window then shows.
    pub fn tick(&mut self) {
        self.window.tick();
        self.read();
    }

    /// One of the window's ticks and one frame of the screen, as its program and the page run them, and read what the
    /// window then shows where the frame says that it changed; whether the page asks for another frame.
    pub fn tick_frame(&mut self) -> bool {
        sleep(FRAME);
        self.window.tick();
        let report = self.window.frame();
        if report.is_page_changed {
            self.read();
        }
        report.is_moving
    }

    /// Press a key: a shortcut of an item of the menu bar that is not greyed chooses it, as the system does, and any
    /// other key goes to the page.
    pub fn press(&mut self, key: Key) -> Vec<UiEngineRequest> {
        let shortcut = UiShortcut::from_key(key);
        let has_shortcut = |item: &UiMenuItem| shortcut.is_some() && item.shortcut == shortcut;
        let item = menu_items().find(has_shortcut).filter(|item| self.window.can_act(item.command));
        self.send(item.map_or_else(|| UiUserInput::Key(key_stroke(key)), UiMenuItem::chosen))
    }

    /// An arrow on the page as one held down, the cursor staying at the page's edge: held, it never crosses to the
    /// sidebar; past the page's top it gives the keys to the context bar, and Down brings them back.
    pub fn step(&mut self, key: Key) {
        self.send(UiUserInput::Key(held_stroke(key)));
        if self.keys_region() == KeyRegion::ContextBar {
            self.press(Key::Down);
        }
    }

    /// Click a thing by its name, on the page first, then in the sidebar's list.
    #[track_caller]
    pub fn click(&mut self, name: &str, clicks: UiClickCount) {
        let target = self.named_target(name);
        let placed = self.details().into_iter().flat_map(UiDetailsDescription::placed_buttons);
        let pressed = placed.filter(|placed| placed.target == target);
        let action = pressed.map(|placed| placed.button.action).next();
        self.click_target(target, clicks);
        // The page sends a button's action after the click on its place.
        if let Some(action) = action {
            self.send(UiUserInput::Action(UiChosenAction { action }));
        }
    }

    /// Click the mark of a group's heading in the sidebar's list, by the heading as it shows.
    #[track_caller]
    pub fn click_group_mark(&mut self, heading: &str, clicks: UiClickCount) {
        let mut rows = self.sidebar.iter().flat_map(|sidebar| &sidebar.list.rows);
        let row = rows.find(|row| row.group.is_some() && row_words(row) == heading);
        let mark = row.and_then(|row| row.mark.as_ref());
        let mark = expect_shown(mark, "heading of the sidebar", heading, || self.sidebar_rows());
        self.click_target(mark.target, clicks);
    }

    #[track_caller]
    pub fn click_place(&mut self, place: &Focus, clicks: UiClickCount) {
        self.click_target(self.place_target(place), clicks);
    }

    /// Press a place of the page, not yet moving or letting go.
    #[track_caller]
    pub fn press_place(&mut self, place: &Focus) {
        self.send(press_on(self.place_target(place), UiClickCount::Single));
    }

    fn click_target(&mut self, target: UiTargetId, clicks: UiClickCount) {
        click_on(&mut self.window, target, clicks);
        self.read();
    }

    /// Press a thing by its name, on the page first, then in the sidebar's list, and move it over a place of the page,
    /// else of the sidebar's list, as a person drags it, not yet letting go.
    #[track_caller]
    pub fn carry(&mut self, name: &str, onto: &Focus) {
        self.carry_from(self.named_target(name), onto);
    }

    /// Press a place of the page and move it over another place of the page, else of the sidebar's list, as a person
    /// drags it, not yet letting go.
    #[track_caller]
    pub fn carry_place(&mut self, from: &Focus, onto: &Focus) {
        self.carry_from(self.place_target(from), onto);
    }

    /// Press a row of the sidebar's list by its name, whatever the page shows, and move it over a place of the page,
    /// else of the sidebar's list, not yet letting go.
    #[track_caller]
    pub fn carry_sidebar_row(&mut self, name: &str, onto: &Focus) {
        let mut rows = self.sidebar().into_iter().flat_map(|sidebar| &sidebar.list.rows);
        let row = rows.find(|row| row.is_item() && row_words(row) == name);
        let row = expect_shown(row, "row of the sidebar", name, || self.sidebar_rows());
        self.carry_from(row.target, onto);
    }

    #[track_caller]
    fn carry_from(&mut self, from: UiTargetId, onto: &Focus) {
        let over = UiTargetTable::of(self.page_and_sidebar_places()).target(onto);
        let over =
            expect_shown(over, "place to drop on", &format!("{onto:?}"), || self.place_names());
        self.carry_over(from, over);
    }

    fn carry_over(&mut self, from: UiTargetId, over: UiTargetId) {
        self.send(press_on(from, UiClickCount::Single));
        self.send(drag_step(from, UiDragPhase::Start, from));
        self.send(drag_step(from, UiDragPhase::Move, over));
        self.letting_go = Some(drag_step(from, UiDragPhase::End, over));
    }

    /// Press a thing by its name, as `carry` does, and move it over the play button of a clip of Arrange, not yet
    /// letting go.
    #[track_caller]
    pub fn carry_onto_play_button(&mut self, name: &str, track: &str, scene: &str) {
        let clip = expect_shown(self.clip(track, scene), "clip at", scene, || self.track_names());
        self.carry_over(self.named_target(name), clip.play);
    }

    /// Let go of the thing dragged where the pointer is.
    #[track_caller]
    pub fn let_go(&mut self) {
        let letting_go = self.letting_go.take();
        self.send(expect_shown(letting_go, "drag to let go", "", Vec::new));
    }

    /// Drag a thing by its name, on the page first, then in the sidebar's list, onto a place of the page and let go
    /// there.
    #[track_caller]
    pub fn drag_onto(&mut self, name: &str, onto: &Focus) {
        self.carry(name, onto);
        self.let_go();
    }

    /// Drag along a named field's track through places along it (shares of its width, 0 to 1, or past either end), let
    /// go at the last.
    #[track_caller]
    pub fn drag(&mut self, label: &str, places: &[f64]) {
        let target = self.field(label).target;
        for input in gauge_drag_inputs(target, places, UiModifiers::default()) {
            self.send(input);
        }
    }

    #[track_caller]
    fn mode_button(&self, title: &str) -> &UiBarButton {
        let buttons = || self.top_bar().into_iter().flat_map(|bar| &bar.list_buttons);
        let titles = || buttons().map(|button| button.title.clone()).collect();
        let button = buttons().find(|button| button.title == title);
        expect_shown(button, "button of a list", title, titles)
    }

    /// Click the button of the list of one of the sidebar's modes by its title, which opens the list, or closes it where
    /// it is open.
    #[track_caller]
    pub fn click_mode(&mut self, title: &str) {
        let action = self.mode_button(title).action;
        self.send(UiUserInput::Action(UiChosenAction { action }));
    }

    /// Show the list of one of the sidebar's modes by its title, by a click on its button where another list is open or
    /// none is.
    #[track_caller]
    pub fn show_mode(&mut self, title: &str) {
        if self.mode_button(title).availability != Availability::Active {
            self.click_mode(title);
        }
    }

    /// The entries of the page's legend, each its keys and its title as they show.
    pub fn legend_entries(&self) -> Vec<(&str, &str)> {
        let keys = self.legend.iter().flat_map(|legend| &legend.keys);
        keys.map(|key| (key.keys.as_str(), key.title.as_str())).collect()
    }

    /// The buttons at the right end of the context bar, a column at a time, from the top.
    pub fn stacked_buttons(&self) -> impl Iterator<Item = &UiBarButton> {
        self.context_bar().into_iter().flat_map(|bar| bar.midi_buttons.iter().chain(&bar.squares))
    }

    #[track_caller]
    pub fn stacked_button(&self, command: Command) -> &UiBarButton {
        let button = self.stacked_buttons().find(|button| button.action == command);
        let titles = || self.stacked_buttons().map(|button| button.title.clone()).collect();
        expect_shown(button, "button of the context bar", crate::actions::title(command), titles)
    }

    /// Click a button at the right end of the context bar, which the page sends with no region before it.
    #[track_caller]
    pub fn click_stacked_button(&mut self, command: Command) {
        let action = self.stacked_button(command).action;
        self.send(UiUserInput::Action(UiChosenAction { action }));
    }

    /// Click a button that stands in the page or the sidebar, by its region and its command.
    pub fn click_button(&mut self, region: KeyRegion, command: Command) {
        click_button(&mut self.window, region, command);
        self.read();
    }

    /// Play the song: the llama clicked, which shows Arrange, then Play.
    pub fn play_song(&mut self) {
        self.click_button(KeyRegion::ContextBar, Command::BackToArrange);
        self.click_button(KeyRegion::TopBar, Command::Play);
    }

    /// Whether the song plays, by its light, the first of all.
    pub fn is_song_playing(&mut self) -> bool {
        self.frame().lights.first().is_some_and(|song| song.state != UiLightState::Stopped)
    }

    /// The buttons of a region's bars: the top bar's, the llama on the context bar, the sidebar's foot's or the
    /// page's own; none in any other region.
    pub fn buttons(&self, region: KeyRegion) -> Vec<&UiBarButton> {
        match region {
            KeyRegion::TopBar => {
                self.top_bar().into_iter().flat_map(UiTopBarDescription::buttons).collect()
            }
            KeyRegion::ContextBar => {
                self.context_bar().into_iter().flat_map(|bar| &bar.llama).collect()
            }
            KeyRegion::Foot => self.sidebar().into_iter().flat_map(|bar| &bar.buttons).collect(),
            KeyRegion::PageButtons => {
                self.details().into_iter().flat_map(|page| &page.buttons).collect()
            }
            _ => Vec::new(),
        }
    }

    /// A region's button of a command; none where the region shows no such button.
    pub fn button(&self, region: KeyRegion, command: Command) -> Option<&UiBarButton> {
        self.buttons(region).into_iter().find(|button| button.action == command)
    }

    /// Every button that is a place of the page: at the right of the tabs, after a clip's patterns, and at the foot of a
    /// tab's settings.
    fn placed_buttons(&self) -> impl Iterator<Item = &UiBarButton> {
        let placed = self.details().into_iter().flat_map(UiDetailsDescription::placed_buttons);
        placed.map(|placed| &placed.button)
    }

    /// The button of a command that is a place of the page; none where the page has no such button.
    pub fn placed_button(&self, command: Command) -> Option<&UiBarButton> {
        self.placed_buttons().find(|button| button.action == command)
    }

    /// The titles of the buttons at the right of the tabs that are shown lit, from the left.
    pub fn lit_buttons(&self) -> Vec<String> {
        let placed = self.details().into_iter().flat_map(|page| &page.tab_row_buttons);
        let lit = placed.filter(|placed| placed.button.availability == Availability::Active);
        lit.map(|placed| placed.button.title.clone()).collect()
    }

    /// The place of a command's button among the fields; none where the page shows no such button.
    pub fn field_button(&self, command: Command) -> Option<FieldId> {
        let is_its =
            |id: &&FieldId| matches!(id, FieldId::Button { command: each, .. } if *each == command);
        self.tab_fields_first().filter_map(UiFieldDescription::id).find(is_its).cloned()
    }

    /// Click the button of a command among the fields as the page sends it, its place first and then its action.
    #[track_caller]
    pub fn click_field_button(&mut self, command: Command) {
        let place = self.field_button(command).map(Focus::Field);
        let title = crate::actions::title(command);
        let place =
            expect_shown(place, "button among the fields", title, || self.tab_field_labels());
        self.click_place(&place, UiClickCount::Single);
        self.send(UiUserInput::Action(UiChosenAction { action: command }));
    }

    /// Click the button of a command that is a place of the page as the page sends it, its place first and then its
    /// action.
    #[track_caller]
    pub fn click_placed_button(&mut self, command: Command) {
        self.click_place(&Focus::Button(command), UiClickCount::Single);
        self.send(UiUserInput::Action(UiChosenAction { action: command }));
    }

    #[track_caller]
    pub fn click_legend(&mut self, title: &str) {
        let mut entries = self.legend.iter().flat_map(|legend| &legend.keys);
        let titles = || self.legend_entries().iter().map(|(_, title)| title.to_string()).collect();
        let entry = entries.find(|key| key.title == title);
        let action = expect_shown(entry, "entry of the legend", title, titles).command;
        let click = UiLegendClick { action, clicks: UiClickCount::Single };
        self.window.perform(UiUserInput::ButtonRegion(UiRegionClick { region: KeyRegion::Page }));
        self.send(UiUserInput::Legend(click));
    }

    /// The buttons that show a global setting, each by its picture and its word, in order.
    pub fn marks(&self) -> Vec<(Icon, String)> {
        let faces = self.stacked_buttons().filter_map(|button| button.face.as_deref());
        faces.map(|face| (face.icon, face.text.clone())).collect()
    }

    /// The rows of the list the subwindow shows, by their first cell's words; none where no list is open.
    pub fn subwindow_rows(&self) -> Vec<String> {
        self.subwindow().map(subwindow_rows).unwrap_or_default()
    }

    /// The row the cursor is on in the list the subwindow shows, by its first cell's words.
    pub fn list_cursor(&self) -> Option<String> {
        subwindow_marks(self.subwindow()?).0
    }

    /// The rows of the list the subwindow shows, each by all its cells' words.
    pub fn subwindow_cells(&self) -> Vec<Vec<String>> {
        let list = self.subwindow().and_then(subwindow_list);
        list.map(|list| list.rows.iter().map(|row| row.cells.clone()).collect()).unwrap_or_default()
    }

    /// The title over the list of the dropdown open, where it has one.
    pub fn list_title(&self) -> Option<&str> {
        match self.subwindow()? {
            UiSubwindowDescription::Dropdown { title, .. } => title.as_deref(),
            _ => None,
        }
    }

    /// The line over the list the subwindow shows that its search is typed on, that of the dropdown open from one of its
    /// fields first; none where typing searches no list.
    pub fn search_line(&self) -> Option<&UiSearchLine> {
        let subwindow = match self.subwindow()? {
            UiSubwindowDescription::Open { dropdown: Some(dropdown), .. } => dropdown,
            subwindow => subwindow,
        };
        match subwindow {
            UiSubwindowDescription::Open { search, .. }
            | UiSubwindowDescription::Dropdown { search, .. } => search.as_ref(),
            UiSubwindowDescription::Closed => None,
        }
    }

    #[track_caller]
    pub fn type_in_box(&mut self, text: &str) {
        let input = self.subwindow().and_then(|open| box_input(open, text));
        let title = || self.subwindow_title().map(str::to_string).into_iter().collect();
        self.send(expect_shown(input, "dialog with a box to type", text, title));
    }

    /// Choose a path in the dialog that asks for a file, as a person does: typed whole into its box, then ENTER; what
    /// the engine is asked for.
    #[track_caller]
    pub fn choose_path(&mut self, path: &Path) -> Vec<UiEngineRequest> {
        self.type_in_box(&path.display().to_string());
        self.press(Key::Enter)
    }

    /// The name of the file that the question open asks about; none where it asks about no file.
    pub fn file_asked_about(&self) -> Option<&str> {
        match self.subwindow()? {
            UiSubwindowDescription::Open { files: Some(files), .. } => {
                files.line.as_ref().map(|line| line.name.as_str())
            }
            _ => None,
        }
    }

    /// The path of the folder that the dialog open shows; none where it shows no folder.
    pub fn shown_folder(&self) -> Option<&str> {
        match self.subwindow()? {
            UiSubwindowDescription::Open { files: Some(files), .. } => {
                files.folder.as_ref().map(|folder| folder.path.as_str())
            }
            _ => None,
        }
    }

    /// Whether the box of the dialog open is an area of several lines.
    pub fn is_box_area(&self) -> bool {
        matches!(
            self.subwindow(),
            Some(UiSubwindowDescription::Open { text_box: Some(text_box), .. }) if text_box.area.is_some()
        )
    }

    /// The text the box of the dialog open holds; none where no dialog with a box is open.
    pub fn box_text(&self) -> Option<&str> {
        match self.subwindow()? {
            UiSubwindowDescription::Open { text_box: Some(text_box), .. } => Some(&text_box.text),
            _ => None,
        }
    }

    /// The sidebar's filter box's text replaced by a text, as a person types it whole or clears it.
    #[track_caller]
    pub fn type_in_filter(&mut self, text: &str) {
        let target = self.sidebar().map(|sidebar| sidebar.filter);
        let target = expect_shown(target, "filter box to type", text, Vec::new);
        self.send(UiUserInput::Text(UiTextEntry { target, text: text.to_string() }));
    }

    #[track_caller]
    pub fn click_subwindow_row(&mut self, name: &str) {
        let list = self.subwindow().and_then(subwindow_list);
        let row = list.and_then(|list| list.rows.iter().find(|row| row_words(row) == name));
        let target =
            expect_shown(row, "row of the open list", name, || self.subwindow_rows()).target;
        self.click_target(target, UiClickCount::Single);
    }

    #[track_caller]
    pub fn click_subwindow_tab(&mut self, title: &str) {
        let target = self.subwindow().and_then(|open| subwindow_tab_target(open, title));
        let titles = || self.subwindow().map(|open| subwindow_tabs(open).0).unwrap_or_default();
        self.click_target(
            expect_shown(target, "tab of the dialog", title, titles),
            UiClickCount::Single,
        );
    }

    /// The top bar as last shown.
    pub fn top_bar(&self) -> Option<&UiTopBarDescription> {
        self.top_bar.as_ref()
    }

    /// The current song's name, as the top bar shows it.
    #[expect(clippy::expect_used, reason = "every window has its top bar")]
    pub fn song_name(&self) -> &str {
        &self.top_bar().expect("the top bar is shown").song.name
    }

    /// The sidebar as last shown.
    pub fn sidebar(&self) -> Option<&UiSidebarDescription> {
        self.sidebar.as_ref()
    }

    pub fn context_bar(&self) -> Option<&UiContextBarDescription> {
        self.context_bar.as_ref()
    }

    fn context_cells(&self) -> impl Iterator<Item = &UiContextCell> {
        self.context_bar.iter().flat_map(|bar| &bar.places)
    }

    /// The words of each thing's button on the context bar, from the left: its kind, then its name.
    pub fn context(&self) -> Vec<(&str, &str)> {
        self.context_cells().map(|cell| (cell.kind.as_str(), cell.name.as_str())).collect()
    }

    /// The words of the place of the page shown on the context bar, its kind and its name; none where the page
    /// has none, as Arrange.
    pub fn shown_place(&self) -> Option<(&str, &str)> {
        let shown = self.context_cells().find(|cell| cell.is_shown);
        shown.map(|cell| (cell.kind.as_str(), cell.name.as_str()))
    }

    /// Click the button of a kind of thing on the context bar, by the kind's word.
    #[track_caller]
    pub fn click_context(&mut self, kind: &str) {
        let kinds = || self.context_cells().map(|cell| cell.kind.clone()).collect();
        let cell = self.context_cells().find(|cell| cell.kind == kind);
        let target = expect_shown(cell, "button of the context bar", kind, kinds).target;
        self.click_target(target, UiClickCount::Single);
    }

    /// The page that the keys and the clicks reach, as last shown: the one in a window of settings, else the one on the
    /// glass.
    pub fn page(&self) -> Option<&UiPageDescription> {
        match &self.subwindow {
            Some(UiSubwindowDescription::Open { look, .. }) if self.window.has_page_window() => {
                Some(look)
            }
            _ => self.page.as_ref(),
        }
    }

    /// The details page shown, where the page is one.
    pub fn details(&self) -> Option<&UiDetailsDescription> {
        match self.page()? {
            UiPageDescription::Details(details) => Some(details),
            _ => None,
        }
    }

    fn placed_patterns(&self) -> impl Iterator<Item = &UiPlacedPattern> {
        let rows = self.details().into_iter().flat_map(|details| &details.pattern_row);
        rows.flat_map(|row| &row.patterns)
    }

    /// The names of a clip's patterns, in the order of their row; none where the page shows no such row.
    pub fn clip_patterns(&self) -> Vec<String> {
        self.placed_patterns().map(|pattern| pattern.name.clone()).collect()
    }

    /// The places of the names in the row of a clip's patterns, two of which may be of one pattern.
    pub fn clip_pattern_places(&self) -> Vec<Focus> {
        self.placed_patterns().filter_map(|pattern| pattern.row.clone().map(Focus::Row)).collect()
    }

    /// How many times each of a clip's patterns plays, as their row shows it.
    pub fn clip_pattern_counts(&self) -> Vec<String> {
        self.placed_patterns().map(|pattern| pattern.count.value_text.clone()).collect()
    }

    /// The place in the row of a clip's patterns of the one whose notes are shown, from 0.
    pub fn chosen_clip_pattern(&self) -> Option<usize> {
        self.placed_patterns().position(|pattern| pattern.is_chosen)
    }

    /// The commands of the buttons under the details page shown, in order; none where it has none.
    pub fn page_buttons(&self) -> Vec<Command> {
        self.buttons(KeyRegion::PageButtons).into_iter().map(|button| button.action).collect()
    }

    /// Every word the details page shows, a line each: the places on the context bar, its tabs' titles, a clip's patterns,
    /// its fields' labels and values, its drawing's lines, its boxes' buttons, and its remarks.
    pub fn details_text(&self) -> String {
        let Some(details) = self.details() else {
            return String::new();
        };
        let places = self.context().into_iter().map(|(kind, name)| format!("{kind} {name}"));
        let mut lines: Vec<String> = places.collect();
        lines.extend(details.tabs.labels.iter().map(|tab| tab.title.clone()));
        lines.extend(self.clip_patterns());
        lines.extend(details.fields().map(|field| format!("{} {}", field.label, field.value_text)));
        lines.extend(details.grid.iter().flat_map(|grid| grid.drawing.lines.iter().cloned()));
        lines.extend(details.box_buttons.iter().map(|button| button.label.clone()));
        lines.extend(details.remarks.iter().cloned());
        lines.join("\n")
    }

    /// The steps the pattern's drawing has on screen, from the first to before the last.
    pub fn steps_on_screen(&self) -> Option<std::ops::Range<usize>> {
        self.details()?.steps_on_screen()
    }

    /// One frame of the screen while something plays: the window's tick, then its frame, then what it shows read; what
    /// moves at the screen's rate is answered.
    pub fn frame(&mut self) -> UiLightReport {
        self.window.tick();
        let report = self.window.frame();
        self.read();
        report
    }

    /// The row of steps that the cursor is in, or the details page's drawing where the cursor is in none.
    pub(crate) fn placed_drawing(&self) -> Option<&UiDrawing> {
        let details = self.details()?;
        let steps = match self.cursor() {
            Some(Focus::Field(id)) => details.field(&id).and_then(UiFieldDescription::steps),
            _ => None,
        };
        steps.or(details.grid.as_ref())
    }

    pub fn drawing(&self) -> Option<&Drawing> {
        self.placed_drawing().map(|placed| &placed.drawing)
    }

    /// The shapes of the drawing in a role, such as the piano roll's notes or its cursor's outline.
    pub fn drawn_shapes(&self, role: Role) -> Vec<&Primitive> {
        let primitives = self.drawing().into_iter().flat_map(|drawing| &drawing.primitives);
        primitives.filter(|primitive| primitive.role() == role).collect()
    }

    /// The tracks named beside the notes of a scene's page, from the top, each with the left and the width of each of its
    /// notes, from the first.
    pub fn scene_notes(&self) -> Vec<(String, Vec<(u16, u16)>)> {
        let notes = self.drawn_shapes(Role::TrackNote);
        let notes_in = |of_name: &TrackColor| {
            let boxes = notes.iter().filter_map(|shape| match shape {
                Primitive::TrackNotes { boxes, color, .. } if color == of_name => Some(boxes),
                _ => None,
            });
            let mut across: Vec<_> = boxes.flatten().map(|note| (note.left, note.width)).collect();
            across.sort_unstable();
            across
        };
        let names = self.drawn_shapes(Role::TrackName);
        let named = names.into_iter().filter_map(|shape| match shape {
            Primitive::Name { text, color: Some(color), .. } => {
                Some((text.clone(), notes_in(color)))
            }
            _ => None,
        });
        named.collect()
    }

    /// Every field of the details page shown but the types of the tiles not chosen, those of the chosen tab first, then
    /// the type of its part: the order in which one is looked for by its label, which a field over the tabs may share,
    /// such as Type.
    pub fn tab_fields_first(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.details().into_iter().flat_map(|page| {
            let of_part = page.chosen_tab().and_then(|tab| tab.type_field.as_ref());
            let of_tab = page.tab_fields().chain(of_part);
            of_tab.chain(page.header_fields()).chain(page.fields_above_tabs())
        })
    }

    #[track_caller]
    fn tab_label(&self, title: &str) -> &UiTabLabel {
        let mut labels = self.details().into_iter().flat_map(|page| &page.tabs.labels);
        let label = labels.find(|label| label.title == title);
        expect_shown(label, "tab of the page", title, || self.tab_titles())
    }

    /// The type of the part on a tile, by the title of the part's tab; none where the tile shows no type to choose.
    #[track_caller]
    pub fn type_on_tile(&self, tab: &str) -> Option<&UiFieldDescription> {
        self.tab_label(tab).type_field.as_ref()
    }

    #[track_caller]
    pub fn click_type_on_tile(&mut self, tab: &str) {
        let field = expect_shown(self.type_on_tile(tab), "type on the tile", tab, Vec::new);
        self.click_target(field.target, UiClickCount::Single);
    }

    /// The field with a label on the details page shown: the tab's, the type of its part, or else one above the tabs.
    #[track_caller]
    pub fn field(&self, label: &str) -> &UiFieldDescription {
        let found = self.tab_fields_first().find(|field| field.label == label);
        expect_shown(found, "field of the tab", label, || self.tab_field_labels())
    }

    #[track_caller]
    pub fn click_field_with_secondary(&mut self, label: &str) {
        let target = self.field(label).target;
        let button = UiPointerButton::Secondary;
        let clicks = UiClickCount::Single;
        self.send(UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell: None }));
    }

    #[track_caller]
    pub fn value(&self, label: &str) -> &str {
        &self.field(label).value_text
    }

    /// The text of the value of a field above the tabs, which a field of the tab may share its label with.
    #[track_caller]
    pub fn value_above_tabs(&self, label: &str) -> &str {
        let above = || self.details().into_iter().flat_map(|page| page.fields_above_tabs());
        let labels = || above().map(|field| field.label.clone()).collect();
        let field = above().find(|field| field.label == label);
        &expect_shown(field, "field above the tabs", label, labels).value_text
    }

    /// Whether a toggle is on; none where the field with the label is no toggle.
    #[track_caller]
    pub fn is_on(&self, label: &str) -> Option<bool> {
        match self.field(label).control {
            UiFieldControl::Toggle { is_on } => Some(is_on),
            _ => None,
        }
    }

    /// The boxes of the tab shown.
    fn boxes(&self) -> impl Iterator<Item = &UiColumnDescription> {
        self.details().into_iter().flat_map(|page| &page.groups).flat_map(|group| &group.columns)
    }

    /// Each switch of the tab shown that turns other fields off, by its label.
    pub fn switches(&self) -> Vec<String> {
        let switches = self.details().into_iter().flat_map(switches_of);
        switches.map(|switch| switch.label.clone()).collect()
    }

    /// The fields that a switch of the tab shown turns off, by the switch's label: those of the box whose heading it is
    /// in, else every other field of the tab but Preset, which turns the switch on, and those of a box with a switch of
    /// its own.
    #[track_caller]
    pub fn switched_fields(&self, switch: &str) -> Vec<&UiFieldDescription> {
        let is_in_heading = |column: &&UiColumnDescription| {
            column.switch.as_ref().is_some_and(|field| field.label == switch)
        };
        if let Some(column) = self.boxes().find(is_in_heading) {
            return column.fields.iter().collect();
        }
        let others = self.boxes().filter(|column| column.switch.is_none());
        let fields = others.flat_map(|column| &column.fields);
        fields.filter(|field| ![switch, PRESET_FIELD].contains(&field.label.as_str())).collect()
    }

    #[track_caller]
    pub fn click_switched_fields(&mut self, switch: &str) {
        let targets = self.switched_fields(switch).into_iter().map(|field| field.target);
        for target in targets.collect::<Vec<_>>() {
            self.click_target(target, UiClickCount::Single);
        }
    }

    /// Turns a switch of the tab shown on, with the keys.
    #[track_caller]
    pub fn turn_on(&mut self, switch: &str) {
        if self.is_on(switch) == Some(false) {
            self.flip(switch);
        }
    }

    /// Turns a switch of the tab shown off, with the keys.
    #[track_caller]
    pub fn turn_off(&mut self, switch: &str) {
        if self.is_on(switch) == Some(true) {
            self.flip(switch);
        }
    }

    #[track_caller]
    fn flip(&mut self, switch: &str) {
        self.move_to(switch);
        self.press(Key::Space);
    }

    pub fn turn_on_switches(&mut self) {
        for switch in self.switches() {
            self.turn_on(&switch);
        }
    }

    /// The titles of the tabs of the page shown, in order.
    pub fn tab_titles(&self) -> Vec<String> {
        let labels = self.details().into_iter().flat_map(|page| &page.tabs.labels);
        labels.map(|tab| tab.title.clone()).collect()
    }

    /// The tab shown.
    pub fn chosen_tab(&self) -> Option<&str> {
        self.details()?.chosen_tab().map(|tab| tab.title.as_str())
    }

    #[track_caller]
    pub fn tab_place(&self, title: &str) -> Focus {
        let name = self.details().and_then(|details| tab_named(details, title));
        Focus::Tab(expect_shown(name, "tab of the page", title, || self.tab_titles()))
    }

    /// The place of the field the page shows under a column's heading, where the column has one, and a label, as a
    /// person reads them.
    #[track_caller]
    pub fn field_place(&self, heading: Option<&str>, label: &str) -> Focus {
        let id = self.details().and_then(|details| field_named(details, heading, label));
        let words = heading.into_iter().chain([label]).collect::<Vec<_>>().join(": ");
        Focus::Field(expect_shown(id, "field of the page", &words, || self.tab_field_labels()))
    }

    /// What the page's cursor is on.
    pub fn cursor(&self) -> Option<Focus> {
        self.page()?.cursor_place()
    }

    /// Whether the page's cursor is in the page's drawing.
    pub fn is_cursor_in_drawing(&self) -> bool {
        self.cursor() == Some(Focus::GridCell)
    }

    /// The names of the sidebar's list's rows as they show, headings by their marked titles.
    pub fn sidebar_rows(&self) -> Vec<String> {
        let rows = self.sidebar().into_iter().flat_map(|sidebar| &sidebar.list.rows);
        rows.map(|row| row_words(row).to_string()).collect()
    }

    /// The row the sidebar's cursor is on.
    pub fn sidebar_cursor(&self) -> Option<Focus> {
        self.sidebar.as_ref()?.list.cursor_place()
    }

    /// The name of the row the sidebar's cursor is on.
    pub fn sidebar_cursor_name(&self) -> Option<String> {
        let list = &self.sidebar.as_ref()?.list;
        row_at(list, list.cursor)
    }

    /// The name of the row the sidebar's list marks with its dot, the one whose page is open.
    pub fn dotted_row(&self) -> Option<String> {
        let list = &self.sidebar.as_ref()?.list;
        row_at(list, list.chosen)
    }

    /// The drag under way, as last shown: its label, where it came from and where it would land.
    pub fn dragged(&self) -> Option<&UiDragDescription> {
        self.drag.as_ref()
    }

    /// The place of the page or of the sidebar's list the drag under way would land on, and how; none where it cannot
    /// land.
    pub fn landing(&self) -> Option<(Focus, LandingKind)> {
        let landing = self.dragged()?.landing?;
        let place =
            UiTargetTable::of(self.page_and_sidebar_places()).place(landing.target)?.clone();
        Some((place, landing.kind))
    }

    /// The place the drag under way came from: a place of the page, or a row of the sidebar's list.
    pub fn drag_from(&self) -> Option<Focus> {
        let from = self.dragged()?.from?;
        UiTargetTable::of(self.page_and_sidebar_places()).place(from).cloned()
    }

    /// Every target of the page with the place it stands for, then every one of the sidebar's list.
    fn page_and_sidebar_places(&self) -> Vec<(UiTargetId, Focus)> {
        let page = self.page().map(UiPageDescription::places).unwrap_or_default();
        let sidebar = self.sidebar().map(|sidebar| sidebar.list.places()).unwrap_or_default();
        page.into_iter().chain(sidebar).collect()
    }

    /// The subwindow over the page, as last shown: the question over a dialog, where one is asked there.
    pub fn subwindow(&self) -> Option<&UiSubwindowDescription> {
        self.subwindow.as_ref().map(topmost)
    }

    /// Whether a dialog or a picker stands open over the page.
    pub fn is_subwindow_open(&self) -> bool {
        !matches!(self.subwindow(), None | Some(UiSubwindowDescription::Closed))
    }

    /// The title of the dialog open, where one is.
    pub fn subwindow_title(&self) -> Option<&str> {
        match self.subwindow()? {
            UiSubwindowDescription::Open { title, .. } => Some(title),
            _ => None,
        }
    }

    /// The commands of the buttons under the dialog open, in order; none where no dialog is open.
    pub fn subwindow_actions(&self) -> Vec<Command> {
        let Some(UiSubwindowDescription::Open { buttons, .. }) = self.subwindow() else {
            return Vec::new();
        };
        buttons.iter().map(|button| button.action).collect()
    }

    /// The details the dialog open holds, where it holds a page of fields.
    fn subwindow_details(&self) -> Option<&UiDetailsDescription> {
        let UiSubwindowDescription::Open { look, .. } = self.subwindow()? else { return None };
        match look.as_ref() {
            UiPageDescription::Details(details) => Some(details),
            _ => None,
        }
    }

    #[track_caller]
    pub fn dialog_field(&self, label: &str) -> &UiFieldDescription {
        let mut fields = self.subwindow_details().into_iter().flat_map(|details| details.fields());
        let found = fields.find(|field| field.label == label);
        expect_shown(found, "dialog field", label, || self.dialog_labels())
    }

    /// The lines the dialog open shows round its fields: its drawing above them, then its drawing below them.
    pub fn dialog_lines(&self) -> Vec<String> {
        let Some(details) = self.subwindow_details() else { return Vec::new() };
        let grids = details.opening.iter().chain(&details.grid);
        grids.flat_map(|grid| grid.drawing.lines.iter().cloned()).collect()
    }

    /// Click the drawing of the dialog open where it draws a text, by the text's place from 0 among those it draws alike.
    #[track_caller]
    pub fn click_in_dialog(&mut self, text: &str, place: usize, clicks: UiClickCount) {
        let lines = self.dialog_drawing().map(|grid| grid.drawing.lines.clone());
        let lines = lines.unwrap_or_default();
        let mut places = (0..).zip(&lines).flat_map(|(line, drawn)| {
            let columns = drawn.match_indices(text).map(|(at, _)| drawn[..at].chars().count());
            columns.map(move |column| UiGridCell::new(line, column as u32)).collect::<Vec<_>>()
        });
        let cell = expect_shown(places.nth(place), "text of a dialog", text, || lines.clone());
        self.click_dialog_cell(cell, clicks);
    }

    /// Click a key of the keyboard that the dialog open draws, by its place from 0 among the keys in the order they are
    /// drawn, the white ones first.
    #[track_caller]
    pub fn click_piano_key(&mut self, place: usize) {
        let drawing = self.dialog_drawing().map(|grid| &grid.drawing);
        let mut keys =
            drawing.into_iter().flat_map(|drawing| &drawing.primitives).filter_map(|primitive| {
                match primitive {
                    Primitive::Box { area, role: Role::PianoKey | Role::ChosenPianoKey } => {
                        Some(*area)
                    }
                    _ => None,
                }
            });
        let area = expect_shown(keys.nth(place), "piano key", &place.to_string(), Vec::new);
        let line = (area.top + area.height) / DOTS_DOWN - 1;
        let column = (area.left + area.width / HALVES as u32) / DOTS_ACROSS;
        self.click_dialog_cell(UiGridCell::new(line, column), UiClickCount::Single);
    }

    /// The drawing of the dialog open; none where it has none.
    fn dialog_drawing(&self) -> Option<&UiDrawing> {
        self.subwindow_details()?.grid.as_ref()
    }

    #[track_caller]
    fn click_dialog_cell(&mut self, cell: UiGridCell, clicks: UiClickCount) {
        let target = self.dialog_drawing().and_then(|grid| grid.target);
        let target = expect_shown(target, "drawing that takes clicks", "", || self.dialog_lines());
        for input in click_inputs(target, clicks) {
            let UiUserInput::Pointer(press) = input else { continue };
            self.send(UiUserInput::Pointer(UiPointerPress { cell: Some(cell), ..press }));
        }
    }

    /// The lines the dialog open draws dim round its fields, each whole.
    pub fn dialog_dim_lines(&self) -> Vec<String> {
        let Some(details) = self.subwindow_details() else { return Vec::new() };
        let grids = details.opening.iter().chain(&details.grid);
        let dim = grids.flat_map(|grid| {
            let lines = grid.drawing.runs_of(Role::Remark).map(|span| span.line as usize);
            lines.filter_map(|line| grid.drawing.lines.get(line).cloned()).collect::<Vec<_>>()
        });
        dim.collect()
    }

    #[track_caller]
    pub fn is_dialog_cursor_on(&self, label: &str) -> bool {
        let cursor = self.subwindow_details().and_then(|details| details.cursor);
        cursor == Some(self.dialog_field(label).target)
    }

    #[track_caller]
    pub fn click_dialog_field(&mut self, label: &str, clicks: UiClickCount) {
        self.click_target(self.dialog_field(label).target, clicks);
    }

    /// The status's text, whether it is a refusal, and the page's buttons.
    pub fn status(&self) -> Option<&StatusMessage> {
        self.status.as_ref()
    }

    #[track_caller]
    pub fn move_to(&mut self, name: &str) {
        let has_moved = self.move_along(name, Key::Down)
            || self.move_along(name, Key::Up)
            || self.move_across(name);
        expect_shown(has_moved.then_some(()), "row the arrows reach", name, || self.place_names());
    }

    /// From the page's top, first to the left end of a row of fields, Down until on a named row, else from each place that
    /// Down passes, Right a column at a time and down each column met; whether it got there.
    fn move_across(&mut self, name: &str) -> bool {
        let is_on_field = matches!(self.cursor(), Some(Focus::Field(_)));
        if is_on_field && self.move_along(name, Key::Left) {
            return true;
        }
        let mut line = Vec::new();
        while line.len() < MOST_ROWS && line.last() != Some(&self.cursor()) {
            if self.is_cursor_on(name) {
                return true;
            }
            line.push(self.cursor());
            self.press(Key::Down);
        }
        // Right on a tab would show another tab: only the fields' rows are walked.
        let mut fields =
            line.into_iter().flatten().filter(|place| matches!(place, Focus::Field(_)));
        fields.any(|place| self.move_along_row(name, &place))
    }

    /// From a place, Right a column at a time to the row's end, down each column met until on a named row.
    fn move_along_row(&mut self, name: &str, from: &Focus) -> bool {
        self.return_to(from);
        for _ in 0..MOST_ROWS {
            let before = self.cursor();
            self.press(Key::Right);
            let Some(top) = self.cursor().filter(|_| self.cursor() != before) else {
                return false;
            };
            if self.move_along(name, Key::Down) {
                return true;
            }
            self.return_to(&top);
        }
        false
    }

    /// The cursor put back on a place by a click, a picker the click opens closed.
    fn return_to(&mut self, place: &Focus) {
        self.click_place(place, UiClickCount::Single);
        if !self.subwindow_rows().is_empty() {
            self.press(Key::Escape);
        }
    }

    /// Press a key until the cursor is on a named row or stops moving; whether it got there.
    fn move_along(&mut self, name: &str, key: Key) -> bool {
        for _ in 0..MOST_ROWS {
            if self.is_cursor_on(name) {
                return true;
            }
            let before = self.page().cloned();
            self.step(key);
            // In a pattern's notes the cursor is on the drawing from step to step, which alone shows that it moved.
            if self.page() == before.as_ref() {
                break;
            }
        }
        self.is_cursor_on(name)
    }

    /// Move the cursor of the list of the open dialog or picker by the arrows to a row by its name.
    #[track_caller]
    pub fn move_to_subwindow_row(&mut self, name: &str) {
        let rows = self.subwindow_rows();
        self.move_in_list(&rows, name, UiDescriptionReader::list_cursor);
    }

    /// Move the cursor of the sidebar's list by the arrows to a row by its name, the keys being in the list.
    #[track_caller]
    pub fn move_to_sidebar_row(&mut self, name: &str) {
        let rows = self.sidebar_rows();
        self.move_in_list(&rows, name, UiDescriptionReader::sidebar_cursor_name);
    }

    #[track_caller]
    fn move_in_list(
        &mut self,
        rows: &[String],
        name: &str,
        cursor: fn(&UiDescriptionReader) -> Option<String>,
    ) {
        let place_of = |name: &str| rows.iter().position(|row| row == name);
        let place = expect_shown(place_of(name), "row of the list", name, || rows.to_vec());
        for _ in rows {
            let on = cursor(self);
            if on.as_deref() == Some(name) {
                return;
            }
            let is_past = on.and_then(|on| place_of(&on)).is_some_and(|at| at > place);
            self.press(if is_past { Key::Up } else { Key::Down });
        }
        let has_moved = cursor(self).filter(|on| on == name);
        expect_shown(has_moved, "row the arrows reach", name, || rows.to_vec());
    }

    /// Whether the page's cursor is on a named row.
    fn is_cursor_on(&self, name: &str) -> bool {
        self.cursor_name().as_deref() == Some(name)
    }

    /// The name of what the page's cursor is on, as the page shows it.
    pub fn cursor_name(&self) -> Option<String> {
        self.cursor().map(|place| self.place_name(&place))
    }

    /// The name a place is found by: a header's as Arrange shows it, a tab's, section's or row's name, a field's label, a
    /// button's title; none for the corner, a clip, a `+` cell, a drawing, or a group of settings, whose first field is
    /// found by its own.
    fn place_name(&self, place: &Focus) -> String {
        let shown = match place {
            Focus::TrackHeader(_) | Focus::SceneHeader(_) => self.header_name(place),
            Focus::Tab(name) => return self.tab_title(*name),
            Focus::BoxButton(section) => return section.label().to_string(),
            Focus::Row(row) => self.listed_words(row),
            Focus::NewItem => Some(MSG_WINDOW_ADD_PATTERN),
            Focus::Group(group) => return self.group_title(group),
            Focus::Button(command) => Some(crate::actions::title(*command)),
            Focus::Field(id) => {
                return self
                    .details()
                    .and_then(|details| Some(details.field(id)?.label.clone()))
                    .unwrap_or_default();
            }
            Focus::Corner
            | Focus::SettingsGroup(_)
            | Focus::Clip { .. }
            | Focus::AddTrack { .. }
            | Focus::AddScene
            | Focus::NewSceneCell(_)
            | Focus::GridCell => None,
        };
        shown.unwrap_or_default().to_string()
    }

    /// The words that a clip's row of patterns, a row of the page's list, or else one of the sidebar's, shows of its item.
    /// They are not always the item's name: the groove that plays straight is named none and shown as no groove.
    fn listed_words(&self, item: &ListRowId) -> Option<&str> {
        let in_row = self.placed_patterns().find(|pattern| pattern.row.as_ref() == Some(item));
        if let Some(pattern) = in_row {
            return Some(&pattern.name);
        }
        let of_page = match self.page() {
            Some(UiPageDescription::List(list)) => Some(list),
            _ => None,
        };
        let mut lists = of_page.into_iter().chain(self.sidebar().map(|sidebar| &sidebar.list));
        let row = lists.find_map(|list| {
            list.rows.iter().find(|row| row.is_item() && row.name() == item.name())
        });
        row.map(row_words)
    }

    /// The title of a tab of the page shown.
    fn tab_title(&self, name: TabName) -> String {
        let labels = self.details().into_iter().flat_map(|page| &page.tabs.labels);
        let mut named = labels.filter(|label| label.name == Some(name));
        named.next().map(|label| label.title.clone()).unwrap_or_default()
    }

    /// A group's heading in the sidebar's list as it shows, its open or folded mark included: "▾ chords".
    fn group_title(&self, group: &ListGroupKind) -> String {
        let rows = self.sidebar.iter().flat_map(|sidebar| &sidebar.list.rows);
        let mut headings = rows.filter(|row| row.group.as_ref() == Some(group));
        headings.next().map(|row| row_words(row).to_string()).unwrap_or_default()
    }

    /// Whether the window shows a thing by its words, for a test that something is not there: what else a test names is
    /// found by its finder, which fails where it is not shown.
    pub fn is_shown(&self, words: &str) -> bool {
        self.shown_words().iter().any(|shown| shown == words)
    }

    fn shown_words(&self) -> Vec<String> {
        let regions =
            [KeyRegion::TopBar, KeyRegion::ContextBar, KeyRegion::Foot, KeyRegion::PageButtons];
        let bars = regions.into_iter().flat_map(|region| self.buttons(region));
        let buttons = bars.chain(self.placed_buttons());
        let mut words = self.place_names();
        words.extend(buttons.map(|button| button.title.clone()));
        words.extend(self.legend_entries().into_iter().map(|(_, title)| title.to_string()));
        words.extend(self.subwindow_rows());
        words.extend(self.dialog_labels());
        words
    }

    /// The names of the places of the page, then those of the sidebar's list.
    fn place_names(&self) -> Vec<String> {
        let places = self.page_and_sidebar_places();
        let names = places.iter().map(|(_, place)| self.place_name(place));
        names.filter(|name| !name.is_empty()).collect()
    }

    fn dialog_labels(&self) -> Vec<String> {
        let fields = self.subwindow_details().into_iter().flat_map(UiDetailsDescription::fields);
        fields.map(|field| field.label.clone()).collect()
    }

    fn tab_field_labels(&self) -> Vec<String> {
        self.tab_fields_first().map(|field| field.label.clone()).collect()
    }

    /// The target of a thing by its name, on the page first, then in the sidebar's list.
    #[track_caller]
    fn named_target(&self, name: &str) -> UiTargetId {
        expect_shown(self.target(name), "thing to click", name, || self.place_names())
    }

    #[track_caller]
    fn place_target(&self, place: &Focus) -> UiTargetId {
        let places = self.page().map(UiPageDescription::places).unwrap_or_default();
        let target = UiTargetTable::of(places).target(place);
        expect_shown(target, "place to click", &format!("{place:?}"), || self.place_names())
    }

    /// The target of a thing by its name: on the page first, its fields in the order one is looked for by its label after
    /// the rest, then in the sidebar's list.
    fn target(&self, name: &str) -> Option<UiTargetId> {
        let mut page = self.page().map(UiPageDescription::places).unwrap_or_default();
        let fields = self.details().into_iter().flat_map(UiDetailsDescription::fields);
        let fields: Vec<UiTargetId> = fields.map(|field| field.target).collect();
        let in_order: Vec<UiTargetId> = self.tab_fields_first().map(|field| field.target).collect();
        let place_in_order = |target: &UiTargetId| {
            let is_field = fields.contains(target);
            is_field
                .then(|| in_order.iter().position(|each| each == target).unwrap_or(fields.len()))
        };
        page.sort_by_key(|(target, _)| place_in_order(target));
        let sidebar =
            self.sidebar.as_ref().map(|sidebar| sidebar.list.places()).unwrap_or_default();
        let mut places = page.into_iter().chain(sidebar);
        places.find(|(_, place)| self.place_name(place) == name).map(|(target, _)| target)
    }
}

impl Default for UiDescriptionReader {
    fn default() -> UiDescriptionReader {
        UiDescriptionReader::new()
    }
}

/// The areas of the boxes and bars a drawing draws in a role.
pub fn box_areas(drawing: &Drawing, role: Role) -> Vec<DotArea> {
    let in_role = drawing.primitives.iter().filter(|shape| shape.role() == role);
    in_role.filter_map(Primitive::filled_area).collect()
}

/// The line of a drawing's text the middle of its cursor's outline is on; none where the cursor is not in it.
pub fn cursor_line(drawing: &Drawing) -> Option<u32> {
    let outline = box_areas(drawing, Role::Cursor).into_iter().next()?;
    Some((outline.top + outline.height / 2) / DOTS_DOWN)
}

/// The choices' list open in the dropdown under the cell a drawing's cursor outlines, such as a pattern's row of
/// choices': its rows' cells; none where no such dropdown is open.
pub fn cell_dropdown(window: &UiWindow) -> Option<Vec<Vec<String>>> {
    let cursor = window.describe_page().cursor();
    match window.subwindow() {
        UiSubwindowDescription::Dropdown { anchor, list, .. }
            if Some(anchor) == cursor.map(|target| UiDropdownAnchor::DrawingCursor { target }) =>
        {
            Some(list.rows.iter().map(|row| row.cells.clone()).collect())
        }
        _ => None,
    }
}

/// The rows of the list a subwindow shows, by their first cell's words; none where it shows no list.
pub fn subwindow_rows(subwindow: &UiSubwindowDescription) -> Vec<String> {
    let rows = subwindow_list(subwindow).map(|list| &list.rows);
    rows.map(|rows| rows.iter().map(|row| row_words(row).to_string()).collect()).unwrap_or_default()
}

fn row_words(row: &UiListRow) -> &str {
    row.cells.first().map_or("", String::as_str)
}

/// The titles of a subwindow's tabs, and of the one shown; none where it shows no tabs.
pub fn subwindow_tabs(subwindow: &UiSubwindowDescription) -> (Vec<String>, Option<String>) {
    let UiSubwindowDescription::Open { tabs, .. } = subwindow else { return (Vec::new(), None) };
    let titles = tabs.labels.iter().map(|label| label.title.clone()).collect();
    let shown = tabs.labels.iter().find(|label| label.is_chosen).map(|label| label.title.clone());
    (titles, shown)
}

/// The target of a subwindow's tab of a title, where it shows one.
pub fn subwindow_tab_target(subwindow: &UiSubwindowDescription, title: &str) -> Option<UiTargetId> {
    let UiSubwindowDescription::Open { tabs, .. } = subwindow else { return None };
    tabs.labels.iter().find(|label| label.title == title).map(|label| label.target)
}

/// The words of a subwindow's list's cursor row and of its row marked as chosen now, where it has them.
pub fn subwindow_marks(subwindow: &UiSubwindowDescription) -> (Option<String>, Option<String>) {
    let Some(list) = subwindow_list(subwindow) else {
        return (None, None);
    };
    let name = |target: Option<UiTargetId>| {
        let row = list.rows.iter().find(|row| Some(row.target) == target);
        row.map(|row| row_words(row).to_string())
    };
    (name(list.cursor), name(list.chosen))
}

/// The list a subwindow shows, that of the dropdown open from a dialog's field first, where one is open with a list.
pub fn subwindow_list(subwindow: &UiSubwindowDescription) -> Option<&UiListDescription> {
    match subwindow {
        UiSubwindowDescription::Dropdown { list, .. } => Some(list),
        UiSubwindowDescription::Open { dropdown: Some(dropdown), .. } => subwindow_list(dropdown),
        UiSubwindowDescription::Open { look, .. } => match look.as_ref() {
            UiPageDescription::List(list) => Some(list),
            _ => None,
        },
        UiSubwindowDescription::Closed => None,
    }
}

/// Each switch of a page's tab that turns other fields off: the tab's Enabled or a modulator's On, then that in the
/// heading of each box, which the first may turn off too.
pub fn switches_of(details: &UiDetailsDescription) -> impl Iterator<Item = &UiFieldDescription> {
    let columns = || details.groups.iter().flat_map(|group| &group.columns);
    let of_tab = columns().flat_map(|column| &column.fields);
    let of_tab = of_tab
        .filter(|field| [MSG_ENABLED_LABEL, MODULATOR_SWITCH].contains(&field.label.as_str()));
    of_tab.chain(columns().filter_map(|column| column.switch.as_ref()))
}

/// The name of a page's tab of a title, as a person reads it.
pub fn tab_named(details: &UiDetailsDescription, title: &str) -> Option<TabName> {
    details.tabs.labels.iter().filter(|label| label.title == title).find_map(|label| label.name)
}

/// Each field of a page's columns with the heading over it as a person reads it: the last one over it in its column; in the
/// panel under a page's tiles, whose groups go on from column to column, the last one before it, and the panel's own name
/// over the first.
pub fn headed_fields(details: &UiDetailsDescription) -> Vec<(Option<&str>, &UiFieldDescription)> {
    let mut headed = Vec::new();
    for column in details.header.iter().chain(&details.above_tabs) {
        headed.extend(column.fields.iter().map(|field| (column.heading.as_deref(), field)));
    }
    let panel = details.panel.as_ref().map(|panel| panel.title.as_str());
    let mut above = panel;
    for column in details.groups.iter().flat_map(|group| &group.columns) {
        above = column.heading.as_deref().or(above.filter(|_| panel.is_some()));
        headed.extend(column.switch.iter().map(|switch| (above, switch)));
        for field in &column.fields {
            above = field.heading_above.as_deref().or(above);
            headed.push((above, field));
        }
    }
    headed
}

/// The field a page shows under a heading, where it is under one, and a label, as a person reads them, a table's column's
/// heading over its cells; none where it shows no such field.
pub fn field_named(
    details: &UiDetailsDescription,
    heading: Option<&str>,
    label: &str,
) -> Option<FieldId> {
    let is_named = |(over, field): &(Option<&str>, &UiFieldDescription)| {
        *over == heading && field.label == label
    };
    let in_columns = headed_fields(details).into_iter().find(is_named).map(|(_, field)| field);
    let in_table = || {
        let table = details.table.as_ref()?;
        let column = table.columns.iter().position(|each| Some(each.title.as_str()) == heading)?;
        let mut cells = table.rows.iter().filter_map(|row| row.cells.get(column)?.as_ref());
        cells.find(|field| field.label == label)
    };
    in_columns.or_else(in_table)?.id().cloned()
}

/// The names of a field's choices, in its dropdown's order; none for a field that is no choice.
#[cfg(test)]
pub(crate) fn choices_of(field: &UiFieldDescription) -> Vec<String> {
    match &field.control {
        UiFieldControl::Choice { choices: Some(shown) } => {
            shown.choices.iter().map(|choice| choice.name.clone()).collect()
        }
        _ => Vec::new(),
    }
}

/// A press of the main button on a target, once or twice.
pub fn press_on(target: UiTargetId, clicks: UiClickCount) -> UiUserInput {
    UiUserInput::Pointer(UiPointerPress {
        target,
        button: UiPointerButton::Main,
        clicks,
        cell: None,
    })
}

/// A button that stands in the page or the sidebar clicked, by its command, as the page sends it: its region, which
/// takes the keys, then the command.
pub fn click_button(window: &mut UiWindow, region: KeyRegion, command: Command) {
    window.perform(UiUserInput::ButtonRegion(UiRegionClick { region }));
    window.perform(UiUserInput::Action(UiChosenAction { action: command }));
}

/// A target clicked with the main button, once or twice, as the page sends it: one click let go where it was pressed;
/// the second of two pressed alone, as the page starts no drag from it.
pub fn click_on(window: &mut UiWindow, target: UiTargetId, clicks: UiClickCount) {
    for input in click_inputs(target, clicks) {
        window.perform(input);
    }
}

/// Keys pressed in turn on a window.
pub fn press_keys(window: &mut UiWindow, keys: &[Key]) {
    for key in keys {
        window.perform(UiUserInput::Key(key_stroke(*key)));
    }
}

/// The subwindow that the keys go to: the question over a dialog, where one is asked there, else the dialog itself.
pub fn topmost(subwindow: &UiSubwindowDescription) -> &UiSubwindowDescription {
    match subwindow {
        UiSubwindowDescription::Open { question: Some(question), .. } => question,
        _ => subwindow,
    }
}

/// Choose a path in the dialog of a window that asks for a file, as `UiDescriptionReader::choose_path` does; what the
/// engine is asked for; nothing where no dialog asks for one.
pub fn choose_path(window: &mut UiWindow, path: &Path) -> Vec<UiEngineRequest> {
    let Some(typed) = box_input(&window.subwindow(), &path.display().to_string()) else {
        return Vec::new();
    };
    window.perform(typed);
    window.perform(UiUserInput::Key(key_stroke(Key::Enter)))
}

/// The input that types a text whole into the box of a dialog, as the page sends it; None where the dialog has no box.
pub fn box_input(subwindow: &UiSubwindowDescription, text: &str) -> Option<UiUserInput> {
    let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = topmost(subwindow) else {
        return None;
    };
    Some(UiUserInput::Text(UiTextEntry { target: text_box.target, text: text.to_string() }))
}

fn row_at(list: &UiListDescription, target: Option<UiTargetId>) -> Option<String> {
    let row = list.rows.iter().find(|row| Some(row.target) == target)?;
    Some(row_words(row).to_string())
}

/// The words of a list's rows that show an item, in order: its groups' headings and the row that adds an item left out.
pub fn item_names(list: &UiListDescription) -> Vec<String> {
    let items = list.rows.iter().filter(|row| row.is_item());
    items.map(|row| row_words(row).to_string()).collect()
}

/// A click on the sidebar's row of a name, once, as a person clicks it.
#[expect(clippy::expect_used, reason = "a test names a row the sidebar's list shows")]
pub fn click_sidebar_row(window: &mut UiWindow, name: &str) {
    let sidebar = window.sidebar();
    let row = sidebar.list.rows.iter().find(|row| row_words(row) == name);
    let target = row.expect("the sidebar's list shows the row").target;
    click_on(window, target, UiClickCount::Single);
}

/// The inputs the page sends for a click on a target, once or twice: one click pressed and let go where it was
/// pressed; two, the first click whole and then the second pressed alone, as the page starts no drag from it.
pub fn click_inputs(target: UiTargetId, clicks: UiClickCount) -> Vec<UiUserInput> {
    let single =
        [press_on(target, UiClickCount::Single), drag_step(target, UiDragPhase::End, target)];
    match clicks {
        UiClickCount::Single => single.to_vec(),
        UiClickCount::Double => single.into_iter().chain([press_on(target, clicks)]).collect(),
    }
}

/// The inputs the page sends for a drag along a gauge's track: pressed on it, then the pointer at each place along it,
/// as a share of its width, the drag starting at the first and let go at the last.
pub fn gauge_drag_inputs(
    target: UiTargetId,
    places: &[f64],
    modifiers: UiModifiers,
) -> Vec<UiUserInput> {
    let last = places.len().saturating_sub(1);
    let phase = |at: usize| match at {
        0 => UiDragPhase::Start,
        at if at == last => UiDragPhase::End,
        _ => UiDragPhase::Move,
    };
    let step = |(at, fraction): (usize, &f64)| {
        let phase = phase(at);
        let fraction = *fraction;
        UiUserInput::Drag(UiDragStep { target, phase, fraction, over: None, modifiers, cell: None })
    };
    let steps = places.iter().enumerate().map(step);
    std::iter::once(press_on(target, UiClickCount::Single)).chain(steps).collect()
}

/// A step of a drag begun on a target, the pointer over another.
pub(crate) fn drag_step(target: UiTargetId, phase: UiDragPhase, over: UiTargetId) -> UiUserInput {
    let modifiers = UiModifiers::default();
    UiUserInput::Drag(UiDragStep {
        target,
        phase,
        fraction: 0.0,
        over: Some(over),
        modifiers,
        cell: None,
    })
}

/// llamatron's own items of the menu bar, in its order.
pub fn menu_items() -> impl Iterator<Item = UiMenuItem> {
    MENU_BAR.iter().flat_map(|menu| menu.entries).filter_map(|entry| match entry {
        MenuEntry::Item(command) => Some(UiMenuItem::of(*command)),
        MenuEntry::System(_) => None,
    })
}

/// The key the web engine sends for a key the session names, held down.
pub fn held_stroke(key: Key) -> UiKeyStroke {
    UiKeyStroke { is_held: true, ..key_stroke(key) }
}

/// The key the web engine sends for a key: by its name for it, with the modifiers held.
pub fn key_stroke(key: Key) -> UiKeyStroke {
    let mut modifiers = UiModifiers::default();
    let named = NAMED_KEYS.iter().find(|(_, alone, shifted)| *alone == key || *shifted == key);
    let name = match key {
        Key::Space => SPACE_BAR.to_string(),
        Key::Character(character) => character.to_string(),
        Key::Control(character) => {
            modifiers.control = true;
            character.to_string()
        }
        Key::Command(character) | Key::ShiftCommand(character) => {
            modifiers.command = true;
            modifiers.shift = matches!(key, Key::ShiftCommand(_));
            character.to_string()
        }
        _ => {
            let (web, alone) = named.map_or(("", key), |(web, alone, _)| (*web, *alone));
            modifiers.shift = alone != key;
            web.to_string()
        }
    };
    UiKeyStroke { key: name, modifiers, is_held: false }
}
