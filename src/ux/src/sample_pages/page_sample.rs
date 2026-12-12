// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One object's page as samples, made from the tracker's own screens: a sample a tab, each with its own tab chosen,
//! or a sample a view, such as a pattern's piano roll and steps; and the tab or view shown. A tab or a side is chosen by
//! its title, the tab beside it by its place in its row; a tab with no sample of its own is shown chosen and empty.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use crate::description::details::DetailsDescription;
use crate::keys::constants::{
    DOWN, ENTER, LEFT, LEFT_BRACKET, PAGEDOWN, PAGEUP, RIGHT, RIGHT_BRACKET, UP,
};
use crate::sample_pages::constants::{FIXTURE_EXTENSION, PAGES};
use crate::sample_pages::field_arrows::field_toward;
use crate::sample_pages::moves::{
    details_stops, flip_toggle, picked, set_gauge, step_along, step_gauge, tab_shown, SampleMove,
};
use crate::window::cursor_place::{CursorPlace, FieldName};
use crate::window::input::ClickCount;
use crate::window::page_address::PageAddress;
use crate::window::PageInput;

/// A page's file: the page it is, and its samples, a tab each or a view each.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PageFile {
    pub address: PageAddress,
    pub tabs: Vec<DetailsDescription>,
    pub views: Vec<PageView>,
}

/// The page files as read: those that read, and those that do not.
#[derive(Default)]
struct PageFiles {
    read: Vec<PageFile>,
    unreadable: Vec<UnreadablePage>,
}

/// A page file that does not read: its name, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct UnreadablePage {
    pub name: String,
    pub reason: String,
}

/// One view of a page that has more than one, and its name.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PageView {
    pub name: String,
    pub page: DetailsDescription,
}

impl PageFile {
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
    pub fn read(name: &str) -> Result<PageFile, String> {
        let text = PageFile::text(name).map_err(|error| error.to_string())?;
        serde_json::from_str(&text).map_err(|error| error.to_string())
    }

    /// Every page file, read once while the program runs.
    fn read_all() -> &'static PageFiles {
        static FILES: OnceLock<PageFiles> = OnceLock::new();
        FILES.get_or_init(|| {
            let mut files = PageFiles::default();
            for name in PageFile::names() {
                match PageFile::read(&name) {
                    Ok(file) => files.read.push(file),
                    Err(reason) => files.unreadable.push(UnreadablePage { name, reason }),
                }
            }
            files
        })
    }

    /// Every page file that reads.
    pub fn all() -> &'static [PageFile] {
        &PageFile::read_all().read
    }

    /// Every page file that does not read, with why: a window built before its pages' descriptions changed.
    pub fn unreadable() -> &'static [UnreadablePage] {
        &PageFile::read_all().unreadable
    }

    /// The names of the rows of its tabs' lists, a clip's patterns, the row that adds one left out.
    pub fn list_names(&self) -> Vec<String> {
        let lists = self.tabs.iter().filter_map(|tab| tab.list.as_ref());
        let rows = lists.flat_map(|list| &list.rows).filter(|row| !row.is_new_item);
        rows.map(|row| row.name().to_string()).collect()
    }

    /// The file of a page; none for a page with no file.
    pub fn of(address: &PageAddress) -> Option<&'static PageFile> {
        PageFile::all().iter().find(|file| file.address == *address)
    }
}

/// A page's samples and the tab or view shown.
pub struct PageSample {
    file: PageFile,
    shown_tab: String,
    shown_view: usize,
}

impl PageSample {
    /// The page from its file, on its first tab or view.
    pub fn of(file: PageFile) -> PageSample {
        let mut page = PageSample { file, shown_tab: String::new(), shown_view: 0 };
        page.show_first_tab();
        page
    }

    /// Show the page's first tab.
    pub fn show_first_tab(&mut self) {
        let first = self.file.tabs.first().and_then(DetailsDescription::chosen_tab);
        self.shown_tab = first.map(|tab| tab.title.clone()).unwrap_or_default();
    }

    pub fn address(&self) -> &PageAddress {
        &self.file.address
    }

    /// The page as shown: its view, or its tab's sample, or else the first sample's tabs with the tab shown chosen and
    /// nothing on it, the cursor on the tab.
    pub fn describe(&self) -> Option<DetailsDescription> {
        if let Some(view) = self.file.views.get(self.shown_view) {
            return Some(view.page.clone());
        }
        if let Some(sample) = self.file.tabs.iter().find(|tab| self.is_shown(tab)) {
            return Some(sample.clone());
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

    /// The sample shown, to change a value of; none for a tab with no sample.
    fn shown_mut(&mut self) -> Option<&mut DetailsDescription> {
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
        let shown = match side.and_then(DetailsDescription::chosen_tab) {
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
        details: &DetailsDescription,
        current: Option<&CursorPlace>,
        input: &PageInput,
    ) -> SampleMove {
        match input {
            PageInput::Key(key) => self.press(details, current, key),
            PageInput::Click(place @ CursorPlace::Tab(title), _) => {
                if self.show(title) {
                    SampleMove::Cursor(place.clone())
                } else {
                    SampleMove::Nothing
                }
            }
            PageInput::Click(place @ CursorPlace::Section(title), _) => {
                self.open_or_close(title);
                SampleMove::Cursor(place.clone())
            }
            PageInput::Click(place, ClickCount::Double) => opened_from_list(details, place),
            PageInput::Click(place @ CursorPlace::Field(name), ClickCount::Single) => {
                picked(details, name).unwrap_or_else(|| SampleMove::Cursor(place.clone()))
            }
            PageInput::Click(place, ClickCount::Single) => SampleMove::Cursor(place.clone()),
            PageInput::Drag(place @ CursorPlace::Field(name), fraction) => {
                if let Some(field) = self.shown_mut().and_then(|shown| shown.field_mut(name)) {
                    set_gauge(field, *fraction);
                }
                SampleMove::Cursor(place.clone())
            }
            PageInput::Drag(..) => SampleMove::Nothing,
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
        details: &DetailsDescription,
        current: Option<&CursorPlace>,
        key: &str,
    ) -> SampleMove {
        let by = if matches!(key, LEFT | PAGEUP) { -1 } else { 1 };
        match (key, current) {
            (UP | DOWN | LEFT | RIGHT, Some(CursorPlace::Field(name))) => {
                match field_toward(details, name, key) {
                    Some(reached) => SampleMove::Cursor(CursorPlace::Field(reached)),
                    None if key == UP => tab_shown(details),
                    None => SampleMove::Nothing,
                }
            }
            (UP | DOWN, _) => step_along(&details_stops(details), current, key),
            (LEFT | RIGHT, Some(CursorPlace::Tab(title))) => self
                .beside(title, by)
                .map_or(SampleMove::Nothing, |title| SampleMove::Cursor(CursorPlace::Tab(title))),
            (PAGEUP | PAGEDOWN, _) => {
                let shown = self.shown_tab.clone();
                self.beside(&shown, by).map_or(SampleMove::Nothing, |_| SampleMove::TabShown)
            }
            (ENTER, Some(place @ CursorPlace::Row(_))) => opened_from_list(details, place),
            (ENTER, Some(CursorPlace::Field(name))) => {
                picked(details, name).unwrap_or_else(|| self.change_field(name, key))
            }
            (_, Some(CursorPlace::Field(name))) => self.change_field(name, key),
            _ => SampleMove::Nothing,
        }
    }

    /// What `[`, `]` and ENTER do to the named field: step its gauge, or flip its toggle.
    fn change_field(&mut self, name: &FieldName, key: &str) -> SampleMove {
        let Some(field) = self.shown_mut().and_then(|shown| shown.field_mut(name)) else {
            return SampleMove::Nothing;
        };
        match key {
            LEFT_BRACKET => step_gauge(field, -1.0),
            RIGHT_BRACKET => step_gauge(field, 1.0),
            ENTER => {
                flip_toggle(field);
                SampleMove::Nothing
            }
            _ => SampleMove::Nothing,
        }
    }

    fn is_shown(&self, tab: &DetailsDescription) -> bool {
        is_tab_shown(tab, &self.shown_tab)
    }
}

/// Whether a tab's sample is the one shown, by the title of the tab shown; a page with no tabs has one sample, shown.
fn is_tab_shown(tab: &DetailsDescription, shown_tab: &str) -> bool {
    tab.chosen_tab().map_or("", |chosen| chosen.title.as_str()) == shown_tab
}

/// The pattern a row of a page's list opens, as a clip's list of patterns does; nothing for the row that adds one or
/// for any other place.
fn opened_from_list(details: &DetailsDescription, place: &CursorPlace) -> SampleMove {
    let CursorPlace::Row(name) = place else {
        return SampleMove::Nothing;
    };
    let rows = details.list.iter().flat_map(|list| &list.rows);
    let is_pattern = rows.into_iter().any(|row| row.name() == name && !row.is_new_item);
    if is_pattern {
        SampleMove::Open(PageAddress::pattern(name))
    } else {
        SampleMove::Nothing
    }
}
