// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The spike's captured pages, read from the files of `fixtures/` into the description types, with their few moves. The
//! objects' pages and the sidebar's lists are made from the tracker's own screens on duck_blur; a capture stands in for
//! its page until the page is described from the model; then its file and this module go.

pub mod capture_file;
pub mod capture_start;
pub mod constants;
pub mod field_arrows;
pub mod moves;
pub mod page_capture;
pub mod sidebar_capture;
pub mod stress;
pub mod top_bar_capture;

#[cfg(test)]
mod tests;

use crate::captured_pages::capture_file::UiCaptureFile;
use crate::captured_pages::capture_start::{UiCaptureOpening, UiCaptureStart};
use crate::captured_pages::constants::{ABOUT, MADE};
use crate::captured_pages::moves::{arrange_step, is_button_cell, opened, UiCaptureMove};
use crate::captured_pages::page_capture::{UiPageCapture, UiPageFile};
use crate::captured_pages::sidebar_capture::UiSidebarCapture;
use crate::captured_pages::stress::UiStressTable;
use crate::captured_pages::top_bar_capture::UiTopBarCapture;
use crate::description::arrange::UiArrangeDescription;
use crate::description::info_bar::UiInfoBarDescription;
use crate::description::page::UiPageDescription;
use crate::description::sidebar::UiSidebarDescription;
use crate::keys::constants::ENTER;
use crate::lights::UiLightReport;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::UiClickCount;
use crate::window::page_address::UiPageAddress;
use crate::window::page_trail::UiPageVisit;
use crate::window::sidebar_state::UiSidebarState;
use crate::window::targets::UiTargetTable;
use crate::window::UiPageInput;

/// Every capture, as read from its file and changed by the captures' moves.
pub struct UiCapturedPages {
    top_bar: UiTopBarCapture,
    refusal: UiInfoBarDescription,
    pages: Vec<UiPageCapture>,
    sidebar: UiSidebarCapture,
    lights: UiLightReport,
    about: Vec<String>,
    stress: UiStressTable,
    is_playing: bool,
}

/// The tracker's About dialog's lines, from the captures made from its screens; none where they are not made yet.
fn about_lines() -> Vec<String> {
    let text = std::fs::read_to_string(std::path::Path::new(MADE).join(ABOUT));
    text.ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
}

impl UiCapturedPages {
    /// Every capture of the window as a whole read from its file; an object's page is read as it is opened.
    pub fn read() -> UiCapturedPages {
        UiCapturedPages {
            top_bar: UiCaptureFile::TopBar.read(),
            refusal: UiCaptureFile::InfoBarRefusal.read(),
            pages: Vec::new(),
            sidebar: UiCaptureFile::Sidebar.read(),
            lights: UiCaptureFile::Lights.read(),
            about: about_lines(),
            stress: UiStressTable::default(),
            is_playing: false,
        }
    }

    /// The tracker's About dialog's lines, which Help's About tab shows.
    pub fn about(&self) -> &[String] {
        &self.about
    }

    pub fn top_bar(&self) -> &UiTopBarCapture {
        &self.top_bar
    }

    /// The current song's settings page.
    pub fn current_song(&self) -> Option<UiPageAddress> {
        let name = self.sidebar.current_song()?.to_string();
        Some(UiPageAddress::Song { name })
    }

    pub fn is_playing(&self) -> bool {
        self.is_playing
    }

    /// Play pressed: until the window plays, only the lights of Play and Listen change.
    pub fn play(&mut self) {
        self.is_playing = true;
    }

    pub fn stop(&mut self) {
        self.is_playing = false;
    }

    pub fn refusal(&self) -> &UiInfoBarDescription {
        &self.refusal
    }

    pub fn lights(&self) -> &UiLightReport {
        &self.lights
    }

    /// The sidebar's capture, whose modes and lists the sidebar shows.
    pub fn sidebar_capture(&self) -> &UiSidebarCapture {
        &self.sidebar
    }

    /// The sidebar as it shows where the person is in it.
    pub fn sidebar(&self, state: &UiSidebarState) -> UiSidebarDescription {
        self.sidebar.describe(state)
    }

    /// Make ready a page to open on its first tab, its capture read from its file the first time; false where it has
    /// none.
    pub fn open_page(&mut self, address: &UiPageAddress) -> bool {
        if *address == UiPageAddress::StressTable {
            return true;
        }
        if let Some(page) = self.page_mut(address) {
            page.show_first_tab();
            return true;
        }
        let Some(file) = UiPageFile::of(address) else {
            return false;
        };
        self.pages.push(UiPageCapture::of(file.clone()));
        true
    }

    /// The name of the view a page is in, where it has views.
    pub fn view_name(&self, address: &UiPageAddress) -> Option<&str> {
        self.page(address)?.view_name()
    }

    /// Show a page's next view; false where it has none.
    pub fn show_next_view(&mut self, address: &UiPageAddress) -> bool {
        self.page_mut(address).is_some_and(UiPageCapture::show_next_view)
    }

    /// Open or close a section of a page, by its title; false where the page has none by that title.
    pub fn open_or_close(&mut self, address: &UiPageAddress, title: &str) -> bool {
        self.page_mut(address).is_some_and(|page| page.open_or_close(title))
    }

    /// A page's capture, its cursor on a place where one is given, else where its capture puts it; Arrange for a page
    /// with no capture.
    pub fn describe(
        &self,
        arrange: &UiArrangeDescription,
        address: &UiPageAddress,
        cursor: Option<&UiCursorPlace>,
    ) -> UiPageDescription {
        let details = self.page(address).and_then(UiPageCapture::describe);
        let mut page = match (address, details) {
            (UiPageAddress::StressTable, _) => UiPageDescription::List(self.stress.describe()),
            (_, Some(details)) => UiPageDescription::Details(details),
            (_, None) => UiPageDescription::Arrange(arrange.clone()),
        };
        if let Some(place) = cursor {
            page.set_cursor(UiTargetTable::of(page.places()).target(place));
        }
        page
    }

    /// The page J opens from a page with its cursor on a place, as the tracker's J does: from a clip's cell on
    /// Arrange, its one pattern, or the clip where it has several; from a clip's page, the pattern under the cursor
    /// in its list of patterns, else its first. None from any other place.
    pub fn jump_target(
        &self,
        address: &UiPageAddress,
        cursor: Option<&UiCursorPlace>,
    ) -> Option<UiPageAddress> {
        match (address, cursor) {
            (UiPageAddress::Arrange, Some(UiCursorPlace::Clip { track, scene })) => {
                let clip = UiPageAddress::Clip { track: track.clone(), scene: scene.clone() };
                match UiPageFile::of(&clip)?.list_names().as_slice() {
                    [only] => Some(UiPageAddress::pattern(only)),
                    _ => Some(clip),
                }
            }
            (UiPageAddress::Clip { .. }, _) => {
                let patterns = UiPageFile::of(address)?.list_names();
                let under = match cursor {
                    Some(UiCursorPlace::Row(name)) if patterns.contains(name) => Some(name),
                    _ => patterns.first(),
                };
                under.map(|name| UiPageAddress::pattern(name))
            }
            _ => None,
        }
    }

    /// What an input does on a page's capture.
    pub fn perform(
        &mut self,
        arrange: &UiArrangeDescription,
        visit: &UiPageVisit,
        input: &UiPageInput,
    ) -> UiCaptureMove {
        let address = &visit.address;
        let page = self.describe(arrange, address, visit.cursor.as_ref());
        let current = page.cursor_place();
        match page {
            UiPageDescription::Arrange(arrange) => {
                let song = self.current_song();
                perform_on_arrange(&arrange, current.as_ref(), input, song)
            }
            UiPageDescription::Details(details) => {
                let capture = self.page_mut(address);
                capture.map_or(UiCaptureMove::Nothing, |capture| {
                    capture.perform(&details, current.as_ref(), input)
                })
            }
            UiPageDescription::List(_) => {
                self.stress.press();
                UiCaptureMove::Nothing
            }
        }
    }

    /// Where a window opened on a capture stands.
    pub fn open(&self, capture: &UiCaptureStart) -> UiCaptureOpening {
        match capture {
            UiCaptureStart::File(UiCaptureFile::InfoBarRefusal) => UiCaptureOpening::ValueError,
            UiCaptureStart::File(UiCaptureFile::Sidebar) => UiCaptureOpening::Sidebar,
            UiCaptureStart::File(_) => UiCaptureOpening::Arrange,
            UiCaptureStart::Page(_) => {
                capture.address().map_or(UiCaptureOpening::Arrange, UiCaptureOpening::Page)
            }
            UiCaptureStart::StressTable => UiCaptureOpening::Page(UiPageAddress::StressTable),
        }
    }

    /// The title of the tab a page shows, while its tabs are still moved between on its capture.
    pub fn shown_tab(&self, address: &UiPageAddress) -> Option<&str> {
        self.page(address).map(UiPageCapture::shown_tab)
    }

    fn page(&self, address: &UiPageAddress) -> Option<&UiPageCapture> {
        self.pages.iter().find(|page| page.address() == address)
    }

    fn page_mut(&mut self, address: &UiPageAddress) -> Option<&mut UiPageCapture> {
        self.pages.iter_mut().find(|page| page.address() == address)
    }
}

/// What an input does on Arrange's capture: the arrows move the cursor, ENTER or a double-click opens the song's (from
/// the corner), a track's, a scene's or a clip's page, a click puts the cursor on what was clicked, and one click on
/// the corner's gear or a `+` cell does what ENTER does there.
fn perform_on_arrange(
    arrange: &UiArrangeDescription,
    current: Option<&UiCursorPlace>,
    input: &UiPageInput,
    song: Option<UiPageAddress>,
) -> UiCaptureMove {
    match (input, current) {
        (UiPageInput::Key(key), Some(current)) if key == ENTER => opened(arrange, current, song),
        (UiPageInput::Key(key), Some(current)) => arrange_step(arrange, current, key),
        (UiPageInput::Click(place, _), _) if is_button_cell(place) => opened(arrange, place, song),
        (UiPageInput::Click(place, UiClickCount::Double), _) => opened(arrange, place, song),
        (UiPageInput::Click(place, UiClickCount::Single), _) => {
            UiCaptureMove::Cursor(place.clone())
        }
        _ => UiCaptureMove::Nothing,
    }
}
