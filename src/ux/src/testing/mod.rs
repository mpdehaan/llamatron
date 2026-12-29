// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tests' one reader of the window: it says what a person would see, by
//! the words on the page, and presses keys and clicks and drags named things through `UiWindow::perform`, moving the
//! cursor to a named row by what is under it, never by counting presses. A question it cannot answer is added here.

pub mod constants;
pub mod live_pages;
#[cfg(test)]
pub(crate) mod record;
pub mod roll;

use std::collections::BTreeMap;
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

use llamatron_core::editing::icon::Icon;
use llamatron_core::editing::tab_name::TabName;
use llamatron_document::testing::fixtures::with_fixed_random;
use llamatron_document::Document;
use llamatron_drawing::clip_picture::ClipPicture;
use llamatron_drawing::drawn::{DotArea, Drawing, Primitive, Role, DOTS_DOWN};
use llamatron_drawing::part_drawing::PartDrawing;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::lists::{ListGroupKind, ListRowId};
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_session::dragging::LandingKind;
use llamatron_session::input::key::Key;
use llamatron_session::launch::LaunchOptions;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::KeyRegion;
use llamatron_session::set_session::SetSession;
use llamatron_session::status::StatusMessage;
use llamatron_strings::text::window::MSG_WINDOW_ADD_ROW;

use crate::description::arrange::UiClipSummary;
use crate::description::button_bar::UiBarButton;
use crate::description::context_bar::{UiContextBarDescription, UiContextCell};
use crate::description::details::{UiDetailsDescription, UiFieldControl, UiFieldDescription};
use crate::description::drag::UiDragDescription;
use crate::description::legend::UiLegendDescription;
use crate::description::list::{UiListDescription, UiRowTint};
use crate::description::menu_bar::{MenuEntry, UiMenuItem, UiShortcut, MENU_BAR};
use crate::description::page::UiPageDescription;
use crate::description::sidebar::UiSidebarDescription;
use crate::description::subwindow::{UiDropdownAnchor, UiSearchLine, UiSubwindowDescription};
use crate::description::top_bar::UiTopBarDescription;
use crate::description::window::{UiCursorRegion, UiScroll};
use crate::keys::key_names::{NAMED_KEYS, SPACE_BAR};
use crate::lights::UiLightReport;
use crate::testing::constants::TEST_SET;
use crate::window::engine_request::UiEngineRequest;
use crate::window::input::{
    UiChosenAction, UiClickCount, UiDragPhase, UiDragStep, UiGridCell, UiKeyStroke, UiModifiers,
    UiPointerButton, UiPointerPress, UiRegionClick, UiTextEntry, UiUserInput,
};
use crate::window::keyboard_keys::KeyMessage;
use crate::window::targets::{UiTargetId, UiTargetTable};
use crate::window::UiWindow;

/// What stands between the values of a field's line as it reads.
const LINE_GAP: &str = "  ";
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
    top_bar: Option<UiTopBarDescription>,
    sidebar: Option<UiSidebarDescription>,
    context_bar: Option<UiContextBarDescription>,
    page: Option<UiPageDescription>,
    legend: Option<UiLegendDescription>,
    subwindow: Option<UiSubwindowDescription>,
    status: Option<StatusMessage>,
    drag: Option<UiDragDescription>,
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
            top_bar: None,
            sidebar: None,
            context_bar: None,
            page: None,
            legend: None,
            subwindow: None,
            status: None,
            drag: None,
            scroll: None,
            clip_pictures: BTreeMap::new(),
            brought_pictures: Vec::new(),
            part_pictures: BTreeMap::new(),
        };
        reader.read();
        reader
    }

    /// Ask the window what it shows now, keeping each region it gives.
    pub fn read(&mut self) {
        let described = self.window.description();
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
    /// arrive, and what it then shows read; false where that takes too long.
    pub fn wait_for_pictures(&mut self) -> bool {
        for _ in 0..MOST_FRAMES {
            let report = self.window.frame();
            if report.is_page_changed {
                self.read();
            }
            if !report.is_moving {
                return true;
            }
            sleep(FRAME);
        }
        false
    }

    /// The way the page is told to scroll by the last description, where it is told to.
    pub fn scrolled(&self) -> Option<UiScroll> {
        self.scroll
    }

    /// The window read, for what the set then holds.
    pub fn window(&self) -> &UiWindow {
        &self.window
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
    /// sidebar; Up past the page's top gives the keys to the line over the page, and Down brings them back.
    pub fn step(&mut self, key: Key) {
        self.send(UiUserInput::Key(held_stroke(key)));
        if self.context_bar().is_some_and(|bar| bar.cursor.is_some()) {
            self.press(Key::Down);
        }
    }

    /// Click a named thing once or twice; false where nothing of that name is shown.
    pub fn click(&mut self, name: &str, clicks: UiClickCount) -> bool {
        let target = self.target(name);
        self.click_target(target, clicks)
    }

    /// Click the mark of a group's heading in the sidebar's list, by the heading as it shows, once or twice; false
    /// where the list shows no such heading.
    pub fn click_group_mark(&mut self, heading: &str, clicks: UiClickCount) -> bool {
        let rows =
            self.sidebar.as_ref().map(|sidebar| sidebar.list.rows.as_slice()).unwrap_or_default();
        let row = rows.iter().find(|row| row.group.is_some() && row.name() == heading);
        let target = row.and_then(|row| row.mark.as_ref()).map(|mark| mark.target);
        self.click_target(target, clicks)
    }

    /// Click the cell in a track's column on a scene's row of Arrange, once or twice; false where Arrange is not shown.
    pub fn click_cell(&mut self, track: &str, scene: &str, clicks: UiClickCount) -> bool {
        let Some(cell) = self.cell(track, scene) else { return false };
        self.click_place(&cell, clicks)
    }

    /// The cell in a track's column on a scene's row of Arrange, each by the name Arrange shows it by; none where
    /// Arrange is not shown or shows no such track or scene.
    pub fn cell(&self, track: &str, scene: &str) -> Option<Focus> {
        let Some(Focus::TrackHeader { track, .. }) = self.track_header(track) else { return None };
        let Some(Focus::SceneHeader(scene)) = self.scene_header(scene) else { return None };
        Some(Focus::Clip { track, scene })
    }

    /// The upper half of the header of a track of Arrange, by the name Arrange shows it by; none where Arrange shows no
    /// such track.
    pub fn track_header(&self, name: &str) -> Option<Focus> {
        self.header_half(name, TrackHalf::Track)
    }

    /// The lower half of the header of a track of Arrange, its instrument's, by the name Arrange shows the track by;
    /// none where Arrange shows no such track.
    pub fn instrument_header(&self, name: &str) -> Option<Focus> {
        self.header_half(name, TrackHalf::Instrument)
    }

    /// A half of the header of a track of Arrange, by the name Arrange shows the track by; none where Arrange shows no
    /// such track.
    pub fn header_half(&self, name: &str, half: TrackHalf) -> Option<Focus> {
        let Some(UiPageDescription::Arrange(arrange)) = self.page() else { return None };
        let header = arrange.tracks().find(|header| header.name == name)?;
        Some(Focus::TrackHeader { track: header.id, half })
    }

    /// Open a track's Instrument page from Arrange, by a double click on the lower half of its header; false where
    /// Arrange shows no such track.
    pub fn open_instrument(&mut self, track: &str) -> bool {
        let Some(lower) = self.instrument_header(track) else { return false };
        self.click_place(&lower, UiClickCount::Double)
    }

    /// The names of the tracks Arrange shows, in its order; none on another page.
    pub fn track_names(&self) -> Vec<String> {
        let Some(UiPageDescription::Arrange(arrange)) = self.page() else { return Vec::new() };
        arrange.tracks().map(|track| track.name.clone()).collect()
    }

    /// The names of the scenes Arrange shows, in its order; none on another page.
    pub fn scene_names(&self) -> Vec<String> {
        let Some(UiPageDescription::Arrange(arrange)) = self.page() else { return Vec::new() };
        arrange.scenes.iter().map(|row| row.header.name.clone()).collect()
    }

    /// The header of a scene of Arrange, by the name Arrange shows it by; none where Arrange shows no such scene.
    pub fn scene_header(&self, name: &str) -> Option<Focus> {
        let Some(UiPageDescription::Arrange(arrange)) = self.page() else { return None };
        let row = arrange.scenes.iter().find(|row| row.header.name == name)?;
        Some(Focus::SceneHeader(row.header.id))
    }

    /// Click a place of the page once or twice; false where the page does not show it.
    pub fn click_place(&mut self, place: &Focus, clicks: UiClickCount) -> bool {
        let places = self.page().map(UiPageDescription::places).unwrap_or_default();
        let target = UiTargetTable::of(places).target(place);
        self.click_target(target, clicks)
    }

    /// Press a place of the page, not yet moving or letting go; false where the page does not show it.
    pub fn press_place(&mut self, place: &Focus) -> bool {
        let places = self.page().map(UiPageDescription::places).unwrap_or_default();
        let target = UiTargetTable::of(places).target(place);
        target.map(|target| self.send(press_on(target, UiClickCount::Single))).is_some()
    }

    /// Click a target with the main button, once or twice, as the page sends it (`click_inputs`); false where there is
    /// none.
    fn click_target(&mut self, target: Option<UiTargetId>, clicks: UiClickCount) -> bool {
        let Some(target) = target else {
            return false;
        };
        click_on(&mut self.window, target, clicks);
        self.read();
        true
    }

    /// Press a thing by its name, on the page first, then in the sidebar's list, and move it over a place of the page,
    /// else of the sidebar's list, as a person drags it, not yet letting go; the step that lets go there, none where
    /// either is not shown.
    pub fn carry(&mut self, name: &str, onto: &Focus) -> Option<UiUserInput> {
        let from = self.target(name)?;
        self.carry_from(from, onto)
    }

    /// Press a place of the page and move it over another place of the page, else of the sidebar's list, as a person
    /// drags it, not yet letting go; the step that lets go there, none where either is not shown.
    pub fn carry_place(&mut self, from: &Focus, onto: &Focus) -> Option<UiUserInput> {
        let places = self.page().map(UiPageDescription::places).unwrap_or_default();
        let from = UiTargetTable::of(places).target(from)?;
        self.carry_from(from, onto)
    }

    /// Press a row of the sidebar's list by its name, whatever the page shows, and move it over a place of the page,
    /// else of the sidebar's list, not yet letting go; the step that lets go there, none where either is not shown.
    pub fn carry_sidebar_row(&mut self, name: &str, onto: &Focus) -> Option<UiUserInput> {
        let places = self.sidebar().map(|sidebar| sidebar.list.places()).unwrap_or_default();
        let from = UiTargetTable::of(places).target(&Focus::Row(ListRowId::new(name)))?;
        self.carry_from(from, onto)
    }

    /// Press a target and move it over a place of the page, else of the sidebar's list, as a person drags it, not yet
    /// letting go; the step that lets go there, none where the place is not shown.
    fn carry_from(&mut self, from: UiTargetId, onto: &Focus) -> Option<UiUserInput> {
        let over = UiTargetTable::of(self.page_and_sidebar_places()).target(onto)?;
        Some(self.carry_over(from, over))
    }

    /// Press a target and move it over another, as a person drags it, not yet letting go; the step that lets go there.
    fn carry_over(&mut self, from: UiTargetId, over: UiTargetId) -> UiUserInput {
        self.send(press_on(from, UiClickCount::Single));
        self.send(drag_step(from, UiDragPhase::Start, from));
        self.send(drag_step(from, UiDragPhase::Move, over));
        drag_step(from, UiDragPhase::End, over)
    }

    /// Press a thing by its name, as `carry` does, and move it over the play button of a clip of Arrange, not yet
    /// letting go; the step that lets go there, none where either is not shown.
    pub fn carry_onto_play_button(
        &mut self,
        name: &str,
        track: &str,
        scene: &str,
    ) -> Option<UiUserInput> {
        let from = self.target(name)?;
        let over = self.clip(track, scene)?.play;
        Some(self.carry_over(from, over))
    }

    /// Drag a thing by its name, on the page first, then in the sidebar's list, onto a place of the page and let go
    /// there; false where either is not shown.
    pub fn drag_onto(&mut self, name: &str, onto: &Focus) -> bool {
        let Some(letting_go) = self.carry(name, onto) else {
            return false;
        };
        self.send(letting_go);
        true
    }

    /// Drag along a named field's track through places along it (shares of its width, 0 to 1, or past either end), let
    /// go at the last; false where no field has the label.
    pub fn drag(&mut self, label: &str, places: &[f64]) -> bool {
        let Some(target) = self.field(label).map(|field| field.target) else {
            return false;
        };
        for input in gauge_drag_inputs(target, places, UiModifiers::default()) {
            self.send(input);
        }
        true
    }

    /// Press on a character of the page's drawing and drag through more of them, let go on the last; false where the
    /// page has no drawing.
    pub fn drag_in_drawing(&mut self, from: UiGridCell, through: &[UiGridCell]) -> bool {
        let Some(target) = self.details().and_then(|page| page.grid.as_ref()?.target) else {
            return false;
        };
        let (button, clicks) = (UiPointerButton::Main, UiClickCount::Single);
        self.send(UiUserInput::Pointer(UiPointerPress {
            target,
            button,
            clicks,
            cell: Some(from),
        }));
        let mut steps = vec![(UiDragPhase::Start, from)];
        steps.extend(through.iter().map(|cell| (UiDragPhase::Move, *cell)));
        steps.push((UiDragPhase::End, *through.last().unwrap_or(&from)));
        for (phase, cell) in steps {
            let modifiers = UiModifiers::default();
            let (fraction, over, cell) = (0.0, Some(target), Some(cell));
            self.send(UiUserInput::Drag(UiDragStep {
                target,
                phase,
                fraction,
                over,
                modifiers,
                cell,
            }));
        }
        true
    }

    /// The top bar's button of the list of one of the sidebar's modes, by the mode's title.
    fn mode_button(&self, title: &str) -> Option<&UiBarButton> {
        let buttons = self.top_bar().into_iter().flat_map(|bar| &bar.list_buttons);
        buttons.into_iter().find(|button| button.title == title)
    }

    /// Click the button of the list of one of the sidebar's modes by its title, which opens the list, or closes it where
    /// it is open; false where the top bar has no such button.
    pub fn click_mode(&mut self, title: &str) -> bool {
        let action = self.mode_button(title).map(|button| button.action);
        if let Some(action) = action {
            self.send(UiUserInput::Action(UiChosenAction { action }));
        }
        action.is_some()
    }

    /// Show the list of one of the sidebar's modes by its title, by a click on its button where another list is open or
    /// none is; false where the top bar has no such button.
    pub fn show_mode(&mut self, title: &str) -> bool {
        let is_lit = |button: &UiBarButton| button.availability == Availability::Active;
        self.mode_button(title).is_some_and(is_lit) || self.click_mode(title)
    }

    /// The entries of the page's legend, each its keys and its title as they show.
    pub fn legend_entries(&self) -> Vec<(&str, &str)> {
        let keys = self.legend.iter().flat_map(|legend| &legend.keys);
        keys.map(|key| (key.keys.as_str(), key.title.as_str())).collect()
    }

    /// The squares at the bottom right of the glass, from the left.
    pub fn legend_squares(&self) -> &[UiBarButton] {
        self.legend.as_ref().map_or(&[], |legend| &legend.squares)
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

    /// Whether the song plays, by the clock, which names what else plays under the time.
    pub fn is_song_playing(&mut self) -> bool {
        self.frame().clock.is_some_and(|clock| clock.what_text.is_empty())
    }

    /// The buttons of a region's bars: the top bar's, the llama on the line over the page, the sidebar's foot's or the
    /// page's own; none in any other region.
    pub fn buttons(&self, region: KeyRegion) -> Vec<&UiBarButton> {
        match region {
            KeyRegion::TopBar => self.top_bar().map(top_bar_buttons).unwrap_or_default(),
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

    /// The button of a command at the foot of the chosen tab's settings, as a plugin's Open; none where the tab has no
    /// such button.
    pub fn tab_button(&self, command: Command) -> Option<&UiBarButton> {
        let placed = self.details().into_iter().flat_map(|page| &page.tab_buttons);
        placed.map(|placed| &placed.button).find(|button| button.action == command)
    }

    /// The place of a command's button among the fields; none where the page shows no such button.
    pub fn field_button(&self, command: Command) -> Option<FieldId> {
        let is_its =
            |id: &&FieldId| matches!(id, FieldId::Button { command: each, .. } if *each == command);
        self.tab_fields_first().filter_map(UiFieldDescription::id).find(is_its).cloned()
    }

    /// Click a button among the fields as the page sends it, its place first and then its action; false where the
    /// page shows no such button.
    pub fn click_field_button(&mut self, id: &FieldId) -> bool {
        let FieldId::Button { command, .. } = id else { return false };
        let command = *command;
        if !self.click_place(&Focus::Field(id.clone()), UiClickCount::Single) {
            return false;
        }
        self.window.perform(UiUserInput::Action(UiChosenAction { action: command }));
        self.read();
        true
    }

    /// Click the button of a command at the foot of the chosen tab's settings as the page sends it, its place first and
    /// then its action; false where the tab has no such button.
    pub fn click_tab_button(&mut self, command: Command) -> bool {
        if !self.click_place(&Focus::Button(command), UiClickCount::Single) {
            return false;
        }
        self.window.perform(UiUserInput::Action(UiChosenAction { action: command }));
        self.read();
        true
    }

    /// Click an entry of the page's legend by its title; false where the legend shows no such entry.
    pub fn click_legend(&mut self, title: &str) -> bool {
        let legend = self.legend.iter().flat_map(|legend| &legend.keys);
        let Some(command) =
            legend.into_iter().find(|key| key.title == title).map(|key| key.command)
        else {
            return false;
        };
        self.click_button(KeyRegion::Page, command);
        true
    }

    /// The marks at the upper right of the page, each by its face's picture and word, in order; none where the page
    /// shows none.
    pub fn marks(&self) -> Vec<(Icon, String)> {
        let marks = self.details().into_iter().flat_map(|details| &details.marks);
        let faces = marks.filter_map(|mark| mark.face.as_deref());
        faces.map(|face| (face.icon, face.text.clone())).collect()
    }

    /// The cells of room a mark of a command keeps for its word, the widest it can show; none where the page shows no
    /// such mark.
    pub fn mark_room(&self, command: Command) -> Option<u32> {
        let marks = self.details().into_iter().flat_map(|details| &details.marks);
        let mut marks = marks.filter(|mark| mark.action == command);
        marks.find_map(|mark| mark.face.as_ref().map(|face| face.widest_cells))
    }

    /// Whether the page shows a mark of a command dim, as what it shows is off.
    pub fn is_mark_dim(&self, command: Command) -> bool {
        let marks = self.details().into_iter().flat_map(|details| &details.marks);
        let mut marks = marks.filter(|mark| mark.action == command);
        marks.any(|mark| mark.availability == Availability::Idle)
    }

    /// Click a mark at the upper right of the page by its command; false where the page shows no such mark.
    pub fn click_mark(&mut self, command: Command) -> bool {
        let marks = self.details().into_iter().flat_map(|details| &details.marks);
        if !marks.into_iter().any(|mark| mark.action == command) {
            return false;
        }
        self.click_button(KeyRegion::Page, command);
        true
    }

    /// The rows of the list the subwindow shows, by their first cell's words; none where no list is open.
    pub fn subwindow_rows(&self) -> Vec<String> {
        self.subwindow.as_ref().map(subwindow_rows).unwrap_or_default()
    }

    /// The row the cursor is on in the list the subwindow shows, by its first cell's words.
    pub fn list_cursor(&self) -> Option<String> {
        subwindow_marks(self.subwindow()?).0
    }

    /// The rows of the list the subwindow shows, each by all its cells' words.
    pub fn subwindow_cells(&self) -> Vec<Vec<String>> {
        let list = self.subwindow.as_ref().and_then(subwindow_list);
        list.map(|list| list.rows.iter().map(|row| row.cells.clone()).collect()).unwrap_or_default()
    }

    /// The rows of the list the subwindow shows that cannot be chosen, by their first cell's words.
    pub fn unavailable_rows(&self) -> Vec<String> {
        let list = self.subwindow.as_ref().and_then(subwindow_list);
        let rows = list.into_iter().flat_map(|list| &list.rows);
        let unavailable = rows.filter(|row| row.tint == Some(UiRowTint::Unavailable));
        unavailable.map(|row| row.name().to_string()).collect()
    }

    /// The title over the list of the dropdown open, where it has one.
    pub fn list_title(&self) -> Option<&str> {
        match self.subwindow()? {
            UiSubwindowDescription::Dropdown { title, .. } => title.as_deref(),
            _ => None,
        }
    }

    /// The text at the foot of the dropdown open, of the choice the cursor is on, where its choices have one.
    pub fn list_foot(&self) -> Option<&str> {
        match self.subwindow()? {
            UiSubwindowDescription::Dropdown { foot, .. } => Some(&foot.as_ref()?.text),
            _ => None,
        }
    }

    /// Click a row of the list the subwindow shows, by all its cells' words; false where no such row is shown.
    pub fn click_subwindow_cells(&mut self, cells: &[&str]) -> bool {
        let list = self.subwindow.as_ref().and_then(subwindow_list);
        let row = list.and_then(|list| list.rows.iter().find(|row| row.cells == cells));
        let target = row.map(|row| row.target);
        self.click_target(target, UiClickCount::Single)
    }

    /// The line over the list the subwindow shows that its search is typed on; none where typing searches no list.
    pub fn search_line(&self) -> Option<&UiSearchLine> {
        match self.subwindow()? {
            UiSubwindowDescription::Open { search, .. }
            | UiSubwindowDescription::Dropdown { search, .. } => search.as_ref(),
            UiSubwindowDescription::Closed => None,
        }
    }

    /// Text typed into the box of the dialog open, as a person types it whole; false where no dialog with a box is open.
    pub fn type_in_box(&mut self, text: &str) -> bool {
        let Some(input) = self.subwindow.as_ref().and_then(|open| box_input(open, text)) else {
            return false;
        };
        self.send(input);
        true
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

    /// The sidebar's filter box's text replaced by a text, as a person types it whole or clears it; false where no
    /// sidebar is shown.
    pub fn type_in_filter(&mut self, text: &str) -> bool {
        let Some(target) = self.sidebar().map(|sidebar| sidebar.filter) else {
            return false;
        };
        self.send(UiUserInput::Text(UiTextEntry { target, text: text.to_string() }));
        true
    }

    /// Click a row of the list the subwindow shows, by its words; false where no such row is shown.
    pub fn click_subwindow_row(&mut self, name: &str) -> bool {
        let rows = self.subwindow.as_ref().and_then(subwindow_list);
        let rows = rows.map(|list| list.rows.clone()).unwrap_or_default();
        let target = rows.iter().find(|row| row.name() == name).map(|row| row.target);
        self.click_target(target, UiClickCount::Single)
    }

    /// Click a tab of the subwindow by its title; false where it shows no such tab.
    pub fn click_subwindow_tab(&mut self, title: &str) -> bool {
        let target = self.subwindow.as_ref().and_then(|open| subwindow_tab_target(open, title));
        self.click_target(target, UiClickCount::Single)
    }

    /// The top bar as last shown.
    pub fn top_bar(&self) -> Option<&UiTopBarDescription> {
        self.top_bar.as_ref()
    }

    /// The sidebar as last shown.
    pub fn sidebar(&self) -> Option<&UiSidebarDescription> {
        self.sidebar.as_ref()
    }

    /// The line over the page as last shown.
    pub fn context_bar(&self) -> Option<&UiContextBarDescription> {
        self.context_bar.as_ref()
    }

    /// The places of the line over the page that are not blank, from the left.
    fn context_cells(&self) -> impl Iterator<Item = &UiContextCell> {
        self.context_bar.iter().flat_map(|bar| bar.places.iter().flatten())
    }

    /// The words of each place of the line over the page that is not blank, from the left: its kind, then its name.
    pub fn context(&self) -> Vec<(&str, &str)> {
        self.context_cells().map(|cell| (cell.kind.as_str(), cell.name.as_str())).collect()
    }

    /// The words of the place of the page shown on the line over the page, its kind and its name; none where the page
    /// has none, as Arrange.
    pub fn shown_place(&self) -> Option<(&str, &str)> {
        let shown = self.context_cells().find(|cell| cell.is_shown);
        shown.map(|cell| (cell.kind.as_str(), cell.name.as_str()))
    }

    /// Click the place of a kind of thing on the line over the page, by the kind's word; false where it is blank.
    pub fn click_context(&mut self, kind: &str) -> bool {
        let target = self.context_cells().find(|cell| cell.kind == kind).map(|cell| cell.target);
        self.click_target(target, UiClickCount::Single)
    }

    /// The page as last shown.
    pub fn page(&self) -> Option<&UiPageDescription> {
        self.page.as_ref()
    }

    /// The details page shown, where the page is one.
    pub fn details(&self) -> Option<&UiDetailsDescription> {
        match self.page()? {
            UiPageDescription::Details(details) => Some(details),
            _ => None,
        }
    }

    /// The rows of the page's list by name, the one that adds a row left out.
    pub fn listed_rows(&self) -> Vec<String> {
        let rows = self.details().and_then(UiDetailsDescription::list).map(|list| &list.rows);
        let rows = rows.into_iter().flatten().filter(|row| !row.is_new_item);
        rows.map(|row| row.name().to_string()).collect()
    }

    /// The commands of the buttons under the details page shown, in order; none where it has none.
    pub fn page_buttons(&self) -> Vec<Command> {
        self.buttons(KeyRegion::PageButtons).into_iter().map(|button| button.action).collect()
    }

    /// The info text of the tab shown.
    pub fn info_text(&self) -> Option<&str> {
        let mut columns = self.details()?.groups.iter().flat_map(|group| &group.columns);
        columns.find_map(|column| column.info.as_ref()).map(|info| info.text.as_str())
    }

    /// Every word the details page shows, a line each: the places on the line over it, its tabs' titles, its info text,
    /// its list's rows, its fields' labels and values, its drawing's lines, its sections' titles, each open one's lines
    /// after it, and its remarks.
    pub fn details_text(&self) -> String {
        let Some(details) = self.details() else {
            return String::new();
        };
        let places = self.context().into_iter().map(|(kind, name)| format!("{kind} {name}"));
        let mut lines: Vec<String> = places.collect();
        lines.extend(details.tabs.labels.iter().map(|tab| tab.title.clone()));
        lines.extend(self.info_text().map(str::to_string));
        let rows = details.list().into_iter().flat_map(|list| &list.rows);
        lines.extend(rows.map(|row| row.name().to_string()));
        lines.extend(details.fields().map(|field| format!("{} {}", field.label, field.value_text)));
        lines.extend(details.grid.iter().flat_map(|grid| grid.drawing.lines.iter().cloned()));
        for section in &details.sections {
            lines.push(section.title.clone());
            if section.is_open {
                lines.extend(section.grid.drawing.lines.iter().cloned());
            }
        }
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

    /// The details page's drawings on screen: its one drawing, or on a pattern's Grid the one above its sections, then each
    /// open section's.
    pub fn drawings(&self) -> Vec<&Drawing> {
        let Some(details) = self.details() else { return Vec::new() };
        let open = details.sections.iter().filter(|section| section.is_open);
        let grids = details.grid.iter().chain(open.map(|section| &section.grid));
        grids.map(|grid| &grid.drawing).collect()
    }

    /// The shapes the details page's drawing draws in a role, such as the piano roll's notes or its cursor's outline.
    pub fn drawn_shapes(&self, role: Role) -> Vec<&Primitive> {
        let grid = self.details().and_then(|details| details.grid.as_ref());
        let primitives = grid.into_iter().flat_map(|grid| &grid.drawing.primitives);
        primitives.filter(|primitive| primitive.role() == role).collect()
    }

    /// Every field of the details page shown but the types of the tiles not chosen, those of the chosen tab first, then
    /// the type of its part: the order in which one is looked for by its label, which a field above the tabs may share,
    /// such as Type.
    pub fn tab_fields_first(&self) -> impl Iterator<Item = &UiFieldDescription> {
        self.details().into_iter().flat_map(|page| {
            let of_part = page.chosen_tab().and_then(|tab| tab.type_field.as_ref());
            page.tab_fields().chain(of_part).chain(page.fields_above_tabs())
        })
    }

    /// The type of the part on a tile, by the title of the part's tab; none where the tile shows no type to choose.
    pub fn type_on_tile(&self, tab: &str) -> Option<&UiFieldDescription> {
        let labels = self.details().into_iter().flat_map(|page| &page.tabs.labels);
        labels.into_iter().find(|label| label.title == tab)?.type_field.as_ref()
    }

    /// Click the type of the part on a tile once, by the title of the part's tab; false where the tile shows none.
    pub fn click_type_on_tile(&mut self, tab: &str) -> bool {
        let target = self.type_on_tile(tab).map(|field| field.target);
        self.click_target(target, UiClickCount::Single)
    }

    /// The field with a label on the details page shown: the tab's, the type of its part, or else one above the tabs.
    pub fn field(&self, label: &str) -> Option<&UiFieldDescription> {
        self.tab_fields_first().find(|field| field.label == label)
    }

    /// Click the field with a label on the details page shown once with the secondary button; false where the page
    /// shows no such field.
    pub fn click_field_with_secondary(&mut self, label: &str) -> bool {
        let Some(target) = self.field(label).map(|field| field.target) else {
            return false;
        };
        let button = UiPointerButton::Secondary;
        let clicks = UiClickCount::Single;
        self.send(UiUserInput::Pointer(UiPointerPress { target, button, clicks, cell: None }));
        true
    }

    /// The text of a field's value.
    pub fn value(&self, label: &str) -> Option<&str> {
        self.field(label).map(|field| field.value_text.as_str())
    }

    /// The text of the value of a field above the tabs, which a field of the tab may share its label with.
    pub fn value_above_tabs(&self, label: &str) -> Option<&str> {
        let mut above = self.details()?.fields_above_tabs();
        above.find(|field| field.label == label).map(|field| field.value_text.as_str())
    }

    /// The second field of the line with a label, where the line has two.
    pub fn second_field(&self, label: &str) -> Option<&UiFieldDescription> {
        self.field(label)?.second.as_ref()?.field.as_deref()
    }

    /// The line under a field.
    pub fn remark(&self, label: &str) -> Option<&str> {
        self.field(label)?.remark.as_deref()
    }

    /// A field's line as it reads: its value, its second field's and where it comes from, two spaces between them.
    pub fn line(&self, label: &str) -> Option<String> {
        let field = self.field(label)?;
        let second = self.second_field(label).map(|second| second.value_text.as_str());
        let words = [Some(field.value_text.as_str()), second, field.source_text.as_deref()];
        Some(words.into_iter().flatten().collect::<Vec<_>>().join(LINE_GAP))
    }

    /// Whether a toggle is on; None where the page shows no toggle of that label.
    pub fn is_on(&self, label: &str) -> Option<bool> {
        match self.field(label)?.control {
            UiFieldControl::Toggle { is_on } => Some(is_on),
            _ => None,
        }
    }

    /// Whether the switch of a tab, by the tab's title, is on; None where the page shows no such tab or it has none.
    pub fn is_tab_on(&self, title: &str) -> Option<bool> {
        let labels = self.details().into_iter().flat_map(|page| &page.tabs.labels);
        labels.into_iter().find(|tab| tab.title == title)?.is_on
    }

    /// Click the switch of a tab, by the tab's title, as the page sends it: a press on the tab, then the switch's own.
    pub fn click_tab_switch(&mut self, title: &str) {
        self.press_place(&self.tab_place(title));
        self.send(UiUserInput::Action(UiChosenAction { action: Command::Toggle }));
    }

    /// The titles of the tabs of the page shown, in order.
    pub fn tab_titles(&self) -> Vec<String> {
        let labels = self.details().into_iter().flat_map(|page| &page.tabs.labels);
        labels.map(|tab| tab.title.clone()).collect()
    }

    /// The titles of the tabs of the page shown, in order, in their groups, a small gap drawn before each but the first.
    pub fn tab_groups(&self) -> Vec<Vec<String>> {
        let labels = self.details().into_iter().flat_map(|page| &page.tabs.labels);
        let mut groups: Vec<Vec<String>> = Vec::new();
        for tab in labels {
            match groups.last_mut() {
                Some(group) if !tab.is_group_start => group.push(tab.title.clone()),
                _ => groups.push(vec![tab.title.clone()]),
            }
        }
        groups
    }

    /// The tab shown.
    pub fn chosen_tab(&self) -> Option<&str> {
        self.details()?.chosen_tab().map(|tab| tab.title.as_str())
    }

    /// The place of the page's tab of a title, as a person reads it.
    #[expect(clippy::expect_used, reason = "a test names a tab its page shows")]
    pub fn tab_place(&self, title: &str) -> Focus {
        let name = self.details().and_then(|details| tab_named(details, title));
        Focus::Tab(name.expect("the page shows a tab of that title"))
    }

    /// The place of the field the page shows under a column's heading, where the column has one, and a label, as a
    /// person reads them.
    #[expect(clippy::expect_used, reason = "a test names a field its page shows")]
    pub fn field_place(&self, heading: Option<&str>, label: &str) -> Focus {
        let id = self.details().and_then(|details| field_named(details, heading, label));
        Focus::Field(id.expect("the page shows a field of that heading and label"))
    }

    /// The names of the items the tab shown lists, such as a kit's voices, in order; none on a tab that lists none.
    pub fn tab_items(&self) -> Vec<String> {
        let fields = self.details().into_iter().flat_map(UiDetailsDescription::fields);
        let items = fields.filter(|field| matches!(field.id(), Some(FieldId::Item(_))));
        items.map(|field| field.label.clone()).collect()
    }

    /// Click the name of an item the tab shown lists, which shows its columns beside; false where it lists no such item.
    pub fn click_tab_item(&mut self, name: &str) -> bool {
        let id = self.field(name).and_then(|field| field.id().cloned());
        let item = id.filter(|id| matches!(id, FieldId::Item(_)));
        item.is_some_and(|item| self.click_place(&Focus::Field(item), UiClickCount::Single))
    }

    /// The clip in a track's column on a scene's row of Arrange.
    pub fn clip(&self, track: &str, scene: &str) -> Option<&UiClipSummary> {
        let Some(Focus::Clip { track, scene }) = self.cell(track, scene) else {
            return None;
        };
        match self.page()? {
            UiPageDescription::Arrange(arrange) => arrange.clip_at(track, scene),
            _ => None,
        }
    }

    /// What the page's cursor is on.
    pub fn cursor(&self) -> Option<Focus> {
        self.page()?.cursor_place()
    }

    /// The names of the sidebar's list's rows as they show, headings by their marked titles.
    pub fn sidebar_rows(&self) -> Vec<String> {
        let rows = self.sidebar().into_iter().flat_map(|sidebar| &sidebar.list.rows);
        rows.map(|row| row.name().to_string()).collect()
    }

    /// The row the sidebar's cursor is on.
    pub fn sidebar_cursor(&self) -> Option<Focus> {
        self.sidebar.as_ref()?.list.cursor_place()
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

    /// The subwindow over the page, as last shown.
    pub fn subwindow(&self) -> Option<&UiSubwindowDescription> {
        self.subwindow.as_ref()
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

    /// The field with a label in the dialog open.
    pub fn dialog_field(&self, label: &str) -> Option<&UiFieldDescription> {
        self.subwindow_details()?.fields().find(|field| field.label == label)
    }

    /// The lines the dialog open shows round its fields: its drawing above them, then its drawing below them.
    pub fn dialog_lines(&self) -> Vec<String> {
        let Some(details) = self.subwindow_details() else { return Vec::new() };
        let grids = details.opening.iter().chain(&details.grid);
        grids.flat_map(|grid| grid.drawing.lines.iter().cloned()).collect()
    }

    /// Click the drawing of the dialog open where it draws a text, by the text's place from 0 among those it draws alike,
    /// once, or twice as a person does, a click then a second one; false where it draws no such text.
    pub fn click_in_dialog(&mut self, text: &str, place: usize, clicks: UiClickCount) -> bool {
        let grid = self.subwindow_details().and_then(|details| details.grid.as_ref());
        let target = grid.and_then(|grid| grid.target);
        let lines = grid.map(|grid| grid.drawing.lines.clone()).unwrap_or_default();
        let mut places = (0..).zip(&lines).flat_map(|(line, drawn)| {
            let columns = drawn.match_indices(text).map(|(at, _)| drawn[..at].chars().count());
            columns.map(move |column| UiGridCell::new(line, column as u32)).collect::<Vec<_>>()
        });
        let cell = places.nth(place);
        let (Some(target), Some(_)) = (target, cell) else { return false };
        for input in click_inputs(target, clicks) {
            let UiUserInput::Pointer(press) = input else { continue };
            self.send(UiUserInput::Pointer(UiPointerPress { cell, ..press }));
        }
        true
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

    /// Whether the dialog open has its cursor on the field with a label.
    pub fn is_dialog_cursor_on(&self, label: &str) -> bool {
        let cursor = self.subwindow_details().and_then(|details| details.cursor);
        cursor.is_some() && self.dialog_field(label).map(|field| field.target) == cursor
    }

    /// Click the field with a label in the dialog open, once or twice; false where it shows no such field.
    pub fn click_dialog_field(&mut self, label: &str, clicks: UiClickCount) -> bool {
        let target = self.dialog_field(label).map(|field| field.target);
        self.click_target(target, clicks)
    }

    /// The status's text, whether it is a refusal, and the page's buttons.
    pub fn status(&self) -> Option<&StatusMessage> {
        self.status.as_ref()
    }

    /// Move the page's cursor down, or else up, until it is on a named row; else, from each place Down passes from the
    /// top, Right a column at a time and down each column met; false where it never gets there.
    pub fn move_to(&mut self, name: &str) -> bool {
        if self.move_along(name, Key::Down) || self.move_along(name, Key::Up) {
            return true;
        }
        let mut line = Vec::new();
        while line.len() < MOST_ROWS && line.last() != Some(&self.cursor()) {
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
            let before = self.cursor();
            self.step(key);
            if self.cursor() == before {
                break;
            }
        }
        self.is_cursor_on(name)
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
        let arrange = match self.page() {
            Some(UiPageDescription::Arrange(arrange)) => Some(arrange),
            _ => None,
        };
        let shown = match place {
            Focus::TrackHeader { track, .. } => arrange
                .and_then(|arrange| arrange.tracks().find(|header| header.id == *track))
                .map(|header| header.name.as_str()),
            Focus::SceneHeader(id) => arrange
                .and_then(|arrange| arrange.scenes.iter().find(|row| row.header.id == *id))
                .map(|row| row.header.name.as_str()),
            Focus::Tab(name) => return self.tab_title(*name),
            Focus::Section(section) => Some(section.shown_name()),
            Focus::Row(row) => Some(row.name()),
            Focus::NewItem => Some(MSG_WINDOW_ADD_ROW),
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
        headings.next().map(|row| row.name().to_string()).unwrap_or_default()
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

/// The areas of the boxes a drawing draws in a role.
pub fn box_areas(drawing: &Drawing, role: Role) -> Vec<DotArea> {
    let boxes = drawing.primitives.iter().filter_map(|shape| match shape {
        Primitive::Box { area, role: drawn } if *drawn == role => Some(*area),
        _ => None,
    });
    boxes.collect()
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
    rows.map(|rows| rows.iter().map(|row| row.name().to_string()).collect()).unwrap_or_default()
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
        row.map(|row| row.name().to_string())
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

/// The name of a page's tab of a title, as a person reads it.
pub fn tab_named(details: &UiDetailsDescription, title: &str) -> Option<TabName> {
    details.tabs.labels.iter().filter(|label| label.title == title).find_map(|label| label.name)
}

/// Each field of a page's columns with the heading over it as a person reads it: the last one over it in its column; in the
/// panel under a page's tiles, whose groups go on from column to column, the last one before it, and the panel's own name
/// over the first.
pub fn headed_fields(details: &UiDetailsDescription) -> Vec<(Option<&str>, &UiFieldDescription)> {
    let mut headed = Vec::new();
    for column in &details.above_tabs {
        headed.extend(column.fields.iter().map(|field| (column.heading.as_deref(), field)));
    }
    let panel = details.panel.as_ref().map(|panel| panel.title.as_str());
    let mut above = panel;
    for column in details.groups.iter().flat_map(|group| &group.columns) {
        above = column.heading.as_deref().or(above.filter(|_| panel.is_some()));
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

/// The input that types a text whole into the box of a dialog, as the page sends it; None where the dialog has no box.
pub fn box_input(subwindow: &UiSubwindowDescription, text: &str) -> Option<UiUserInput> {
    let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = subwindow else {
        return None;
    };
    Some(UiUserInput::Text(UiTextEntry { target: text_box.target, text: text.to_string() }))
}

/// The names of a list's rows that stand for an item, in order: its groups' headings and the row that adds an item
/// left out.
pub fn item_names(list: &UiListDescription) -> Vec<String> {
    let items = list.rows.iter().filter(|row| !row.is_new_item && row.group.is_none());
    items.map(|row| row.name().to_string()).collect()
}

/// A click on the sidebar's row of a name, once, as a person clicks it.
#[expect(clippy::expect_used, reason = "a test names a row the sidebar's list shows")]
pub fn click_sidebar_row(window: &mut UiWindow, name: &str) {
    let sidebar = window.sidebar();
    let row = sidebar.list.rows.iter().find(|row| row.name() == name);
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

/// The inputs the page sends for one click whose pointer moves a little before it is let go, never leaving the target,
/// as a hand clicking quickly moves it.
pub fn click_moving_on(target: UiTargetId) -> Vec<UiUserInput> {
    let moves = [UiDragPhase::Start, UiDragPhase::Move, UiDragPhase::End];
    let steps = moves.into_iter().map(|phase| drag_step(target, phase, target));
    std::iter::once(press_on(target, UiClickCount::Single)).chain(steps).collect()
}

/// A step of a drag begun on a target, the pointer over another.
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

/// Every button of the top bar, from its left.
fn top_bar_buttons(bar: &UiTopBarDescription) -> Vec<&UiBarButton> {
    [&bar.set_buttons, &bar.list_buttons, &bar.buttons].into_iter().flatten().collect()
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
