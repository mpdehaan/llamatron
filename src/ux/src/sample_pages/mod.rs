// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The spike's sample pages, read from the files of `fixtures/` into the description types, with their few moves. The
//! objects' pages and the sidebar's lists are made from the tracker's own screens on duck_blur; a sample stands in for
//! its page until the page is described from the model; then its file and this module go.

pub mod constants;
pub mod field_arrows;
pub mod moves;
pub mod page_sample;
pub mod sample_file;
pub mod sample_start;
pub mod sidebar_sample;
pub mod stress;
pub mod top_bar_sample;

#[cfg(test)]
mod tests;

use crate::description::arrange::ArrangeDescription;
use crate::description::info_bar::InfoBarDescription;
use crate::description::page::PageDescription;
use crate::description::sidebar::SidebarDescription;
use crate::keys::constants::ENTER;
use crate::lights::LightReport;
use crate::sample_pages::constants::{ABOUT, MADE};
use crate::sample_pages::moves::{arrange_step, is_button_cell, opened, SampleMove};
use crate::sample_pages::page_sample::{PageFile, PageSample};
use crate::sample_pages::sample_file::SampleFile;
use crate::sample_pages::sample_start::{SampleOpening, SampleStart};
use crate::sample_pages::sidebar_sample::SidebarSample;
use crate::sample_pages::stress::StressTable;
use crate::sample_pages::top_bar_sample::TopBarSample;
use crate::window::cursor_place::CursorPlace;
use crate::window::input::ClickCount;
use crate::window::page_address::PageAddress;
use crate::window::sidebar_state::SidebarState;
use crate::window::targets::TargetTable;
use crate::window::PageInput;

/// Every sample, as read from its file and changed by the samples' moves.
pub struct SamplePages {
    top_bar: TopBarSample,
    refusal: InfoBarDescription,
    arrange: ArrangeDescription,
    pages: Vec<PageSample>,
    sidebar: SidebarSample,
    lights: LightReport,
    about: Vec<String>,
    stress: StressTable,
    is_playing: bool,
}

/// The tracker's About dialog's lines, from the samples made from its screens; none where they are not made yet.
fn about_lines() -> Vec<String> {
    let text = std::fs::read_to_string(std::path::Path::new(MADE).join(ABOUT));
    text.ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
}

impl SamplePages {
    /// Every sample of the window as a whole read from its file; an object's page is read as it is opened.
    pub fn read() -> SamplePages {
        SamplePages {
            top_bar: SampleFile::TopBar.read(),
            refusal: SampleFile::InfoBarRefusal.read(),
            arrange: SampleFile::Arrange.read(),
            pages: Vec::new(),
            sidebar: SampleFile::Sidebar.read(),
            lights: SampleFile::Lights.read(),
            about: about_lines(),
            stress: StressTable::default(),
            is_playing: false,
        }
    }

    /// The tracker's About dialog's lines, which Help's About tab shows.
    pub fn about(&self) -> &[String] {
        &self.about
    }

    pub fn top_bar(&self) -> &TopBarSample {
        &self.top_bar
    }

    /// The current song's settings page.
    pub fn current_song(&self) -> Option<PageAddress> {
        let name = self.sidebar.current_song()?.to_string();
        Some(PageAddress::Song { name })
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

    pub fn refusal(&self) -> &InfoBarDescription {
        &self.refusal
    }

    pub fn lights(&self) -> &LightReport {
        &self.lights
    }

    /// The sidebar's sample, whose modes and lists the sidebar shows.
    pub fn sidebar_sample(&self) -> &SidebarSample {
        &self.sidebar
    }

    /// The sidebar as it shows where the person is in it.
    pub fn sidebar(&self, state: &SidebarState) -> SidebarDescription {
        self.sidebar.describe(state)
    }

    /// Make ready a page to open on its first tab, its sample read from its file the first time; false where it has
    /// none.
    pub fn open_page(&mut self, address: &PageAddress) -> bool {
        if *address == PageAddress::StressTable {
            return true;
        }
        if let Some(page) = self.page_mut(address) {
            page.show_first_tab();
            return true;
        }
        let Some(file) = PageFile::of(address) else {
            return false;
        };
        self.pages.push(PageSample::of(file.clone()));
        true
    }

    /// The name of the view a page is in, where it has views.
    pub fn view_name(&self, address: &PageAddress) -> Option<&str> {
        self.page(address)?.view_name()
    }

    /// Show a page's next view; false where it has none.
    pub fn show_next_view(&mut self, address: &PageAddress) -> bool {
        self.page_mut(address).is_some_and(PageSample::show_next_view)
    }

    /// Open or close a section of a page, by its title; false where the page has none by that title.
    pub fn open_or_close(&mut self, address: &PageAddress, title: &str) -> bool {
        self.page_mut(address).is_some_and(|page| page.open_or_close(title))
    }

    /// A page's sample, its cursor on a place where one is given, else where its sample puts it; Arrange for a page
    /// with no sample.
    pub fn describe(&self, address: &PageAddress, cursor: Option<&CursorPlace>) -> PageDescription {
        let details = self.page(address).and_then(PageSample::describe);
        let mut page = match (address, details) {
            (PageAddress::StressTable, _) => PageDescription::List(self.stress.describe()),
            (_, Some(details)) => PageDescription::Details(details),
            (_, None) => PageDescription::Arrange(self.arrange.clone()),
        };
        if let Some(place) = cursor {
            page.set_cursor(TargetTable::of(page.places()).target(place));
        }
        page
    }

    /// The page J opens from a page with its cursor on a place, as the tracker's J does: from a clip's cell on
    /// Arrange, its one pattern, or the clip where it has several; from a clip's page, the pattern under the cursor
    /// in its list of patterns, else its first. None from any other place.
    pub fn jump_target(
        &self,
        address: &PageAddress,
        cursor: Option<&CursorPlace>,
    ) -> Option<PageAddress> {
        match (address, cursor) {
            (PageAddress::Arrange, Some(CursorPlace::Clip { track, scene })) => {
                let clip = PageAddress::Clip { track: track.clone(), scene: scene.clone() };
                match PageFile::of(&clip)?.list_names().as_slice() {
                    [only] => Some(PageAddress::pattern(only)),
                    _ => Some(clip),
                }
            }
            (PageAddress::Clip { .. }, _) => {
                let patterns = PageFile::of(address)?.list_names();
                let under = match cursor {
                    Some(CursorPlace::Row(name)) if patterns.contains(name) => Some(name),
                    _ => patterns.first(),
                };
                under.map(|name| PageAddress::pattern(name))
            }
            _ => None,
        }
    }

    /// What an input does on a page's sample.
    pub fn perform(
        &mut self,
        address: &PageAddress,
        cursor: Option<&CursorPlace>,
        input: &PageInput,
    ) -> SampleMove {
        let page = self.describe(address, cursor);
        let current = page.cursor_place();
        match page {
            PageDescription::Arrange(arrange) => {
                let song = self.current_song();
                perform_on_arrange(&arrange, current.as_ref(), input, song)
            }
            PageDescription::Details(details) => {
                let sample = self.page_mut(address);
                sample.map_or(SampleMove::Nothing, |sample| {
                    sample.perform(&details, current.as_ref(), input)
                })
            }
            PageDescription::List(_) => {
                self.stress.press();
                SampleMove::Nothing
            }
        }
    }

    /// Where a window opened on a sample stands.
    pub fn open(&self, sample: &SampleStart) -> SampleOpening {
        match sample {
            SampleStart::File(SampleFile::InfoBarRefusal) => SampleOpening::Refusal,
            SampleStart::File(SampleFile::Sidebar) => SampleOpening::Sidebar,
            SampleStart::File(_) => SampleOpening::Arrange,
            SampleStart::Page(_) => {
                sample.address().map_or(SampleOpening::Arrange, SampleOpening::Page)
            }
            SampleStart::StressTable => SampleOpening::Page(PageAddress::StressTable),
        }
    }

    fn page(&self, address: &PageAddress) -> Option<&PageSample> {
        self.pages.iter().find(|page| page.address() == address)
    }

    fn page_mut(&mut self, address: &PageAddress) -> Option<&mut PageSample> {
        self.pages.iter_mut().find(|page| page.address() == address)
    }
}

/// What an input does on Arrange's sample: the arrows move the cursor, ENTER or a double-click opens the song's (from
/// the corner), a track's, a scene's or a clip's page, a click puts the cursor on what was clicked, and one click on
/// the corner's gear or a `+` cell does what ENTER does there.
fn perform_on_arrange(
    arrange: &ArrangeDescription,
    current: Option<&CursorPlace>,
    input: &PageInput,
    song: Option<PageAddress>,
) -> SampleMove {
    match (input, current) {
        (PageInput::Key(key), Some(current)) if key == ENTER => opened(arrange, current, song),
        (PageInput::Key(key), Some(current)) => arrange_step(arrange, current, key),
        (PageInput::Click(place, _), _) if is_button_cell(place) => opened(arrange, place, song),
        (PageInput::Click(place, ClickCount::Double), _) => opened(arrange, place, song),
        (PageInput::Click(place, ClickCount::Single), _) => SampleMove::Cursor(place.clone()),
        _ => SampleMove::Nothing,
    }
}
