// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One object's page as captures, made from the tracker's own screens: a capture a tab, each with its own tab chosen,
//! or a capture a view, such as a pattern's piano roll and steps; and the tab or view shown. A tab or a side is chosen by
//! its title, the tab beside it by its place in its row; a tab with no capture of its own is shown chosen and empty.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::captured_pages::constants::{FIXTURE_EXTENSION, PAGES};
use crate::captured_pages::field_arrows::field_toward;
use crate::captured_pages::moves::{
    details_stops, flip_toggle, picked, set_gauge, step_along, step_gauge, tab_shown, UiCaptureMove,
};
use crate::description::details::UiDetailsDescription;
use crate::keys::constants::{
    DOWN, ENTER, LEFT, LEFT_BRACKET, PAGEDOWN, PAGEUP, RIGHT, RIGHT_BRACKET, UP,
};
use crate::window::cursor_place::{UiCursorPlace, UiFieldName};
use crate::window::input::UiClickCount;
use crate::window::page_address::UiPageAddress;
use crate::window::UiPageInput;

/// A page's file: the page it is, and its captures, a tab each or a view each.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPageFile {
    pub address: UiPageAddress,
    pub tabs: Vec<UiDetailsDescription>,
    pub views: Vec<UiPageView>,
}

/// The page files as read: those that read, and those that do not.
#[derive(Default)]
struct UiPageFiles {
    read: Vec<UiPageFile>,
    unreadable: Vec<UiUnreadablePage>,
}

/// A page file that does not read: its name, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct UiUnreadablePage {
    pub name: String,
    pub reason: String,
}

/// One view of a page that has more than one, and its name.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct UiPageView {
    pub name: String,
    pub page: UiDetailsDescription,
}

impl UiPageFile {
    /// Every page file, by its name without its extension, in the names' order.
    pub fn names() -> Vec<String> {
        let entries = std::fs::read_dir(PAGES).into_iter().flatten().flatten();
        let mut names: Vec<String> = entries
            .filter_map(|entry| {
                entry.file_name().to_str()?.strip_suffix(FIXTURE_EXTENSION).map(str::to_string)
            })
            .collect();
        names.sort();
        names
    }

    /// The file's text.
    pub fn text(name: &str) -> std::io::Result<String> {
        std::fs::read_to_string(
            std::path::Path::new(PAGES).join(format!("{name}{FIXTURE_EXTENSION}")),
        )
    }

    /// The file read; why not where it is not there or does not read.
    pub fn read(name: &str) -> Result<UiPageFile, String> {
        let text = UiPageFile::text(name).map_err(|error| error.to_string())?;
        serde_json::from_str(&text).map_err(|error| error.to_string())
    }

    /// Every page file, read once while the program runs.
    fn read_all() -> &'static UiPageFiles {
        static FILES: OnceLock<UiPageFiles> = OnceLock::new();
        FILES.get_or_init(|| {
            let mut files = UiPageFiles::default();
            for name in UiPageFile::names() {
                match UiPageFile::read(&name) {
                    Ok(file) => files.read.push(file),
                    Err(reason) => files.unreadable.push(UiUnreadablePage { name, reason }),
                }
            }
            files
        })
    }

    /// Every page file that reads.
    pub fn all() -> &'static [UiPageFile] {
        &UiPageFile::read_all().read
    }

    /// Every page file that does not read, with why: a window built before its pages' descriptions changed.
    pub fn unreadable() -> &'static [UiUnreadablePage] {
        &UiPageFile::read_all().unreadable
    }

    /// The names of the rows of its tabs' lists, a clip's patterns, the row that adds one left out.
    pub fn list_names(&self) -> Vec<String> {
        let lists = self.tabs.iter().filter_map(|tab| tab.list.as_ref());
        let rows = lists.flat_map(|list| &list.rows).filter(|row| !row.is_new_item);
        rows.map(|row| row.name().to_string()).collect()
    }

    /// The file of a page; none for a page with no file.
    pub fn of(address: &UiPageAddress) -> Option<&'static UiPageFile> {
        UiPageFile::all().iter().find(|file| file.address == *address)
    }
}

/// A page's captures and the tab or view shown.
pub struct UiPageCapture {
    file: UiPageFile,
    shown_tab: String,
    shown_view: usize,
}

impl UiPageCapture {
    /// The page from its file, on its first tab or view.
    pub fn of(file: UiPageFile) -> UiPageCapture {
        let mut page = UiPageCapture { file, shown_tab: String::new(), shown_view: 0 };
        page.show_first_tab();
        page
    }

    /// Show the page's first tab.
    pub fn show_first_tab(&mut self) {
        let first = self.file.tabs.first().and_then(UiDetailsDescription::chosen_tab);
        self.shown_tab = first.map(|tab| tab.title.clone()).unwrap_or_default();
    }

    pub fn address(&self) -> &UiPageAddress {
        &self.file.address
    }

    /// The page as shown: its view, or its tab's capture, or else the first capture's tabs with the tab shown chosen and
    /// nothing on it, the cursor on the tab.
    pub fn describe(&self) -> Option<UiDetailsDescription> {
        if let Some(view) = self.file.views.get(self.shown_view) {
            return Some(view.page.clone());
        }
        if let Some(capture) = self.file.tabs.iter().find(|tab| self.is_shown(tab)) {
            return Some(capture.clone());
        }
        let mut empty = self.file.tabs.first()?.clone();
        for tab in &mut empty.tabs {
            tab.is_chosen = tab.title == self.shown_tab;
        }
        empty.groups.clear();
        empty.list = None;
        empty.grid = None;
        empty.cursor = empty.chosen_tab().map(|tab| tab.target);
        Some(empty)
    }

    /// The title of the tab shown.
    pub fn shown_tab(&self) -> &str {
        &self.shown_tab
    }

    /// The name of the view shown, where the page has views.
    pub fn view_name(&self) -> Option<&str> {
        self.file.views.get(self.shown_view).map(|view| view.name.as_str())
    }

    /// Show the next view, the first after the last; false where the page has no views.
    pub fn show_next_view(&mut self) -> bool {
        let count = self.file.views.len();
        self.shown_view = (self.shown_view + 1) % count.max(1);
        count > 0
    }

    /// The capture shown, to change a value of; none for a tab with no capture.
    fn shown_mut(&mut self) -> Option<&mut UiDetailsDescription> {
        let (view, shown_tab) = (self.shown_view, self.shown_tab.clone());
        if !self.file.views.is_empty() {
            return self.file.views.get_mut(view).map(|view| &mut view.page);
        }
        self.file.tabs.iter_mut().find(|tab| is_tab_shown(tab, &shown_tab))
    }

    /// Show a tab, or the first tab of a side, by its title; false where the page has neither by that title.
    fn show(&mut self, title: &str) -> bool {
        let page = self.describe();
        let is_tab =
            page.as_ref().is_some_and(|page| page.tabs.iter().any(|tab| tab.title == title));
        let side = self
            .file
            .tabs
            .iter()
            .find(|tab| tab.sides.iter().any(|side| side.is_chosen && side.title == title));
        let shown = match side.and_then(UiDetailsDescription::chosen_tab) {
            Some(first) if !is_tab => first.title.clone(),
            _ if is_tab => title.to_string(),
            _ => return false,
        };
        self.shown_tab = shown;
        true
    }

    /// Show the tab or side a number of places before or after a tab or side in its row, and say its title; none past
    /// either end.
    fn beside(&mut self, title: &str, by: isize) -> Option<String> {
        let page = self.describe()?;
        let is_side = page.sides.iter().any(|side| side.title == title);
        let row = if is_side { page.sides } else { page.tabs };
        let at = row.iter().position(|label| label.title == title)?;
        let next = row.get(at.checked_add_signed(by)?)?.title.clone();
        self.show(&next).then_some(next)
    }

    /// What an input does on the page as shown, with what its cursor is on: keys as `press` says; a click on a tab or
    /// a side shows it, a double-click on a pattern of a clip's list opens the pattern, a click on a choice field puts
    /// the cursor there and opens its picker, a click elsewhere puts the cursor there, a click on a section opening or
    /// closing it; a drag along a gauge sets it.
    pub fn perform(
        &mut self,
        details: &UiDetailsDescription,
        current: Option<&UiCursorPlace>,
        input: &UiPageInput,
    ) -> UiCaptureMove {
        match input {
            UiPageInput::Key(key) => self.press(details, current, key),
            UiPageInput::Click(place @ UiCursorPlace::Tab(title), _) => {
                if self.show(title) {
                    UiCaptureMove::Cursor(place.clone())
                } else {
                    UiCaptureMove::Nothing
                }
            }
            UiPageInput::Click(place @ UiCursorPlace::Section(title), _) => {
                self.open_or_close(title);
                UiCaptureMove::Cursor(place.clone())
            }
            UiPageInput::Click(place, UiClickCount::Double) => opened_from_list(details, place),
            UiPageInput::Click(place @ UiCursorPlace::Field(name), UiClickCount::Single) => {
                picked(details, name).unwrap_or_else(|| UiCaptureMove::Cursor(place.clone()))
            }
            UiPageInput::Click(place, UiClickCount::Single) => UiCaptureMove::Cursor(place.clone()),
            UiPageInput::Drag(place @ UiCursorPlace::Field(name), fraction) => {
                if let Some(field) = self.shown_mut().and_then(|shown| shown.field_mut(name)) {
                    set_gauge(field, *fraction);
                }
                UiCaptureMove::Cursor(place.clone())
            }
            UiPageInput::Drag(..) => UiCaptureMove::Nothing,
        }
    }

    /// Open or close a section of the page shown, by its title; false where it has none by that title.
    pub fn open_or_close(&mut self, title: &str) -> bool {
        self.shown_mut().is_some_and(|shown| shown.open_or_close(title))
    }

    /// What a key does: from a field the arrows move by where the fields stand (`field_arrows`), Up from one with
    /// nothing above it going to the tab shown; elsewhere Up and Down move along the page's places, and Left and Right
    /// along a row of tabs or sides, choosing each; PgUp and PgDn show the tab before or after;
    /// ENTER opens a pattern of a clip's list, opens the picker of the choice field under the cursor, or flips the
    /// toggle under it; `[` and `]` step the gauge under it.
    fn press(
        &mut self,
        details: &UiDetailsDescription,
        current: Option<&UiCursorPlace>,
        key: &str,
    ) -> UiCaptureMove {
        let by = if matches!(key, LEFT | PAGEUP) { -1 } else { 1 };
        match (key, current) {
            (UP | DOWN | LEFT | RIGHT, Some(UiCursorPlace::Field(name))) => {
                match field_toward(details, name, key) {
                    Some(reached) => UiCaptureMove::Cursor(UiCursorPlace::Field(reached)),
                    None if key == UP => tab_shown(details),
                    None => UiCaptureMove::Nothing,
                }
            }
            (UP | DOWN, _) => step_along(&details_stops(details), current, key),
            (LEFT | RIGHT, Some(UiCursorPlace::Tab(title))) => {
                self.beside(title, by).map_or(UiCaptureMove::Nothing, |title| {
                    UiCaptureMove::Cursor(UiCursorPlace::Tab(title))
                })
            }
            (PAGEUP | PAGEDOWN, _) => {
                let shown = self.shown_tab.clone();
                self.beside(&shown, by).map_or(UiCaptureMove::Nothing, |_| UiCaptureMove::TabShown)
            }
            (ENTER, Some(place @ UiCursorPlace::Row(_))) => opened_from_list(details, place),
            (ENTER, Some(UiCursorPlace::Field(name))) => {
                picked(details, name).unwrap_or_else(|| self.change_field(name, key))
            }
            (_, Some(UiCursorPlace::Field(name))) => self.change_field(name, key),
            _ => UiCaptureMove::Nothing,
        }
    }

    /// What `[`, `]` and ENTER do to the named field: step its gauge, or flip its toggle.
    fn change_field(&mut self, name: &UiFieldName, key: &str) -> UiCaptureMove {
        let Some(field) = self.shown_mut().and_then(|shown| shown.field_mut(name)) else {
            return UiCaptureMove::Nothing;
        };
        match key {
            LEFT_BRACKET => step_gauge(field, -1.0),
            RIGHT_BRACKET => step_gauge(field, 1.0),
            ENTER => {
                flip_toggle(field);
                UiCaptureMove::Nothing
            }
            _ => UiCaptureMove::Nothing,
        }
    }

    fn is_shown(&self, tab: &UiDetailsDescription) -> bool {
        is_tab_shown(tab, &self.shown_tab)
    }
}

/// Whether a tab's capture is the one shown, by the title of the tab shown; a page with no tabs has one capture, shown.
fn is_tab_shown(tab: &UiDetailsDescription, shown_tab: &str) -> bool {
    tab.chosen_tab().map_or("", |chosen| chosen.title.as_str()) == shown_tab
}

/// The pattern a row of a page's list opens, as a clip's list of patterns does; nothing for the row that adds one or
/// for any other place.
fn opened_from_list(details: &UiDetailsDescription, place: &UiCursorPlace) -> UiCaptureMove {
    let UiCursorPlace::Row(name) = place else {
        return UiCaptureMove::Nothing;
    };
    let rows = details.list.iter().flat_map(|list| &list.rows);
    let is_pattern = rows.into_iter().any(|row| row.name() == name && !row.is_new_item);
    if is_pattern {
        UiCaptureMove::Open(UiPageAddress::pattern(name))
    } else {
        UiCaptureMove::Nothing
    }
}
