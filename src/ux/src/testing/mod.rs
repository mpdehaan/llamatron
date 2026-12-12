// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tests' one reader of the window, as the screen reader is the tracker's: it says what a person would see, by
//! the words on the page, and presses keys and clicks and drags named things through `UxWindow::perform`, moving the
//! cursor to a named row by what is under it, never by counting presses. A question it cannot answer is added here.

pub mod constants;
#[cfg(test)]
mod tests;

use crate::description::arrange::ClipSummary;
use crate::description::details::{DetailsDescription, FieldDescription};
use crate::description::info_bar::InfoBarDescription;
use crate::description::list::ListDescription;
use crate::description::page::PageDescription;
use crate::description::sidebar::SidebarDescription;
use crate::description::subwindow::SubwindowDescription;
use crate::description::top_bar::TopBarDescription;
use crate::keys::constants::{
    CONTROL_LETTERS, DOWN, ESCAPE, NAMED_KEYS, RIGHT, SPACE, SPACE_BAR, UP,
};
use crate::sample_pages::sample_start::SampleStart;
use crate::window::cursor_place::{CursorPlace, FieldName};
use crate::window::engine_request::EngineRequest;
use crate::window::input::{
    ClickCount, DragPhase, DragStep, KeyStroke, Modifiers, PointerButton, PointerPress, UserInput,
};
use crate::window::targets::{TargetId, TargetTable};
use crate::window::UxWindow;

/// The most rows a move to a named row passes before it gives up.
const MOST_ROWS: usize = 200;

/// A window, and what it shows: the last description of each region.
pub struct DescriptionReader {
    window: UxWindow,
    top_bar: Option<TopBarDescription>,
    sidebar: Option<SidebarDescription>,
    page: Option<PageDescription>,
    subwindow: Option<SubwindowDescription>,
    info_bar: Option<InfoBarDescription>,
}

impl DescriptionReader {
    /// The window as it starts, on Arrange.
    pub fn new() -> DescriptionReader {
        DescriptionReader::opened_on(None)
    }

    /// The window opened on a sample, as its command line opens it.
    pub fn opened_on(sample: Option<SampleStart>) -> DescriptionReader {
        let window = UxWindow::on_sample(sample);
        let mut reader = DescriptionReader {
            window,
            top_bar: None,
            sidebar: None,
            page: None,
            subwindow: None,
            info_bar: None,
        };
        reader.read();
        reader
    }

    /// Ask the window what it shows now, keeping each region it gives.
    pub fn read(&mut self) {
        let described = self.window.description();
        self.top_bar = described.top_bar.or(self.top_bar.take());
        self.sidebar = described.sidebar.or(self.sidebar.take());
        self.page = described.page.or(self.page.take());
        self.subwindow = described.subwindow.or(self.subwindow.take());
        self.info_bar = described.info_bar.or(self.info_bar.take());
    }

    /// Send an input and read what the window then shows; what the engine is asked for.
    pub fn send(&mut self, input: UserInput) -> Vec<EngineRequest> {
        let asked = self.window.perform(input);
        self.read();
        asked
    }

    /// Press a key, named as the tracker's key tables name it.
    pub fn press(&mut self, key: &str) -> Vec<EngineRequest> {
        self.send(UserInput::Key(stroke(key)))
    }

    /// An arrow on the page, the cursor staying at the page's edge: Up past the page's top gives the keys to the top
    /// bar, and Down brings them back.
    pub fn step(&mut self, key: &str) {
        self.press(key);
        if self.top_bar.as_ref().is_some_and(|bar| bar.cursor.is_some()) {
            self.press(DOWN);
        }
    }

    /// Click a named thing once or twice; false where nothing of that name is shown.
    pub fn click(&mut self, name: &str, clicks: ClickCount) -> bool {
        let target = self.target(name);
        self.click_target(target, clicks)
    }

    /// Click the cell in a track's column on a scene's row of Arrange, once or twice; false where Arrange is not shown.
    pub fn click_cell(&mut self, track: &str, scene: &str, clicks: ClickCount) -> bool {
        let cell = CursorPlace::Clip { track: track.to_string(), scene: scene.to_string() };
        self.click_place(&cell, clicks)
    }

    /// Click a place of the page once or twice; false where the page does not show it.
    pub fn click_place(&mut self, place: &CursorPlace, clicks: ClickCount) -> bool {
        let places = self.page().map(PageDescription::places).unwrap_or_default();
        let target = TargetTable::of(places).target(place);
        self.click_target(target, clicks)
    }

    /// Click a target with the main button; false where there is none.
    fn click_target(&mut self, target: Option<TargetId>, clicks: ClickCount) -> bool {
        let Some(target) = target else {
            return false;
        };
        let modifiers = Modifiers::default();
        self.send(UserInput::Pointer(PointerPress {
            target,
            button: PointerButton::Main,
            clicks,
            modifiers,
        }));
        true
    }

    /// Drag along a named field's track to a point (0 to 1), let go there; false where no field has the label.
    pub fn drag(&mut self, label: &str, fraction: f64) -> bool {
        let Some(target) = self.field(label).map(|field| field.target) else {
            return false;
        };
        for phase in [DragPhase::Start, DragPhase::Move, DragPhase::End] {
            let modifiers = Modifiers::default();
            self.send(UserInput::Drag(DragStep {
                target,
                phase,
                fraction,
                rows: 0,
                over: None,
                modifiers,
            }));
        }
        true
    }

    /// Click one of the sidebar's modes by its title; false where the sidebar has no such mode.
    pub fn click_mode(&mut self, title: &str) -> bool {
        let modes = self.sidebar.iter().flat_map(|sidebar| &sidebar.modes);
        let target = modes.into_iter().find(|mode| mode.title == title).map(|mode| mode.target);
        self.click_target(target, ClickCount::Single)
    }

    /// Click the name of the group the sidebar's list shows; false where it shows none.
    pub fn click_group(&mut self) -> bool {
        let target = self
            .sidebar
            .as_ref()
            .and_then(|sidebar| sidebar.group.as_ref())
            .map(|group| group.target);
        self.click_target(target, ClickCount::Single)
    }

    /// The rows of the list the subwindow shows, by their first cell's words; none where no list is open.
    pub fn subwindow_rows(&self) -> Vec<String> {
        self.subwindow_list()
            .map(|list| list.rows.iter().map(|row| row.name().to_string()).collect())
            .unwrap_or_default()
    }

    /// The words of the subwindow's list's cursor row and of its row marked as chosen now, where it has them.
    pub fn subwindow_marks(&self) -> (Option<String>, Option<String>) {
        let Some(list) = self.subwindow_list() else {
            return (None, None);
        };
        let name = |target: Option<TargetId>| {
            let row = list.rows.iter().find(|row| Some(row.target) == target);
            row.map(|row| row.name().to_string())
        };
        (name(list.cursor), name(list.chosen))
    }

    /// Click a row of the list the subwindow shows, by its words; false where no such row is shown.
    pub fn click_subwindow_row(&mut self, name: &str) -> bool {
        let rows = self.subwindow_list().map(|list| list.rows.clone()).unwrap_or_default();
        let target = rows.iter().find(|row| row.name() == name).map(|row| row.target);
        self.click_target(target, ClickCount::Single)
    }

    /// The list the subwindow shows, where one is open with a list.
    fn subwindow_list(&self) -> Option<&ListDescription> {
        match self.subwindow.as_ref()? {
            SubwindowDescription::Dropdown { list, .. } => Some(list),
            SubwindowDescription::Open { look, .. } => match look.as_ref() {
                PageDescription::List(list) => Some(list),
                _ => None,
            },
            SubwindowDescription::Closed => None,
        }
    }

    /// The sidebar as last shown.
    pub fn sidebar(&self) -> Option<&SidebarDescription> {
        self.sidebar.as_ref()
    }

    /// The page as last shown.
    pub fn page(&self) -> Option<&PageDescription> {
        self.page.as_ref()
    }

    /// The details page shown, where the page is one.
    pub fn details(&self) -> Option<&DetailsDescription> {
        match self.page()? {
            PageDescription::Details(details) => Some(details),
            _ => None,
        }
    }

    /// Every word the details page shows, a line each: its caption, its sides' and tabs' titles, its list's rows, its
    /// fields' labels and values, its drawing's lines, and its sections' titles, each open one's lines after it.
    pub fn details_text(&self) -> String {
        let Some(details) = self.details() else {
            return String::new();
        };
        let mut lines = vec![details.stripe.caption.clone()];
        lines.extend(details.sides.iter().chain(&details.tabs).map(|tab| tab.title.clone()));
        let rows = details.list.iter().flat_map(|list| &list.rows);
        lines.extend(rows.map(|row| row.name().to_string()));
        lines.extend(details.fields().map(|field| format!("{} {}", field.label, field.value_text)));
        lines.extend(details.grid.iter().flat_map(|grid| grid.lines.iter().cloned()));
        for section in &details.sections {
            lines.push(section.title.clone());
            if section.is_open {
                lines.extend(section.grid.lines.iter().cloned());
            }
        }
        lines.join("\n")
    }

    /// The field with a label on the details page shown.
    pub fn field(&self, label: &str) -> Option<&FieldDescription> {
        self.details()?.fields().find(|field| field.label == label)
    }

    /// The text of a field's value.
    pub fn value(&self, label: &str) -> Option<&str> {
        self.field(label).map(|field| field.value_text.as_str())
    }

    /// The tab shown.
    pub fn chosen_tab(&self) -> Option<&str> {
        self.details()?.chosen_tab().map(|tab| tab.title.as_str())
    }

    /// The clip in a track's column on a scene's row of Arrange.
    pub fn clip(&self, track: &str, scene: &str) -> Option<&ClipSummary> {
        match self.page()? {
            PageDescription::Arrange(arrange) => arrange.clip_at(track, scene),
            _ => None,
        }
    }

    /// What the page's cursor is on.
    pub fn cursor(&self) -> Option<CursorPlace> {
        self.page()?.cursor_place()
    }

    /// The row the sidebar's cursor is on.
    pub fn sidebar_cursor(&self) -> Option<CursorPlace> {
        self.sidebar.as_ref()?.list.cursor_place()
    }

    /// The subwindow over the page, as last shown.
    pub fn subwindow(&self) -> Option<&SubwindowDescription> {
        self.subwindow.as_ref()
    }

    /// The info bar's text, whether it is a refusal, and the page's buttons.
    pub fn info_bar(&self) -> Option<&InfoBarDescription> {
        self.info_bar.as_ref()
    }

    /// Move the page's cursor down, or else up, until it is on a named row; else, from each place Down passes from the
    /// top, Right a column at a time and down each column met; false where it never gets there.
    pub fn move_to(&mut self, name: &str) -> bool {
        if self.move_along(name, DOWN) || self.move_along(name, UP) {
            return true;
        }
        let mut line = Vec::new();
        while line.len() < MOST_ROWS && line.last() != Some(&self.cursor()) {
            line.push(self.cursor());
            self.press(DOWN);
        }
        // Right on a tab would show another tab: only the fields' rows are walked.
        let mut fields =
            line.into_iter().flatten().filter(|place| matches!(place, CursorPlace::Field(_)));
        fields.any(|place| self.move_along_row(name, &place))
    }

    /// From a place, Right a column at a time to the row's end, down each column met until on a named row.
    fn move_along_row(&mut self, name: &str, from: &CursorPlace) -> bool {
        self.return_to(from);
        for _ in 0..MOST_ROWS {
            let before = self.cursor();
            self.press(RIGHT);
            let Some(top) = self.cursor().filter(|_| self.cursor() != before) else {
                return false;
            };
            if self.move_along(name, DOWN) {
                return true;
            }
            self.return_to(&top);
        }
        false
    }

    /// The cursor put back on a place by a click, a picker the click opens closed.
    fn return_to(&mut self, place: &CursorPlace) {
        self.click_place(place, ClickCount::Single);
        if !self.subwindow_rows().is_empty() {
            self.press(ESCAPE);
        }
    }

    /// Press a key until the cursor is on a named row or stops moving; whether it got there.
    fn move_along(&mut self, name: &str, key: &str) -> bool {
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
        self.cursor().as_ref().map(place_name) == Some(name)
    }

    /// The target of a thing by its name: on the page first, then in the sidebar's list.
    fn target(&self, name: &str) -> Option<TargetId> {
        let page = self.page().map(PageDescription::places).unwrap_or_default();
        let sidebar =
            self.sidebar.as_ref().map(|sidebar| sidebar.list.places()).unwrap_or_default();
        let mut places = page.into_iter().chain(sidebar);
        places.find(|(_, place)| place_name(place) == name).map(|(target, _)| target)
    }
}

impl Default for DescriptionReader {
    fn default() -> DescriptionReader {
        DescriptionReader::new()
    }
}

/// A field's place by its column's heading, where the column has one, and its label.
pub fn field_place(heading: Option<&str>, label: &str) -> CursorPlace {
    let heading = heading.map(str::to_string);
    CursorPlace::Field(FieldName { heading, label: label.to_string() })
}

/// The name a place is found by: a header's, tab's, section's or row's name, a field's label; none for the corner or a
/// clip or a `+` cell.
fn place_name(place: &CursorPlace) -> &str {
    match place {
        CursorPlace::TrackHeader(name)
        | CursorPlace::SceneHeader(name)
        | CursorPlace::Tab(name)
        | CursorPlace::Section(name)
        | CursorPlace::Row(name) => name,
        CursorPlace::Field(field) => &field.label,
        CursorPlace::Corner
        | CursorPlace::Clip { .. }
        | CursorPlace::AddTrack { .. }
        | CursorPlace::AddScene => "",
    }
}

/// The key the web engine sends for a key the tracker names.
fn stroke(name: &str) -> KeyStroke {
    let mut modifiers = Modifiers::default();
    let control = CONTROL_LETTERS.iter().find(|(_, tracker)| *tracker == name);
    let named = NAMED_KEYS.iter().find(|(_, plain, shifted)| *plain == name || *shifted == name);
    let key = match (control, named) {
        (Some((letter, _)), _) => {
            modifiers.control = true;
            (*letter).to_string()
        }
        (None, Some((web, plain, _))) => {
            modifiers.shift = *plain != name;
            (*web).to_string()
        }
        (None, None) if name == SPACE => SPACE_BAR.to_string(),
        (None, None) => name.to_string(),
    };
    KeyStroke { key, code: String::new(), modifiers }
}
