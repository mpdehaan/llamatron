// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The spike's sample pages, read from the files of `fixtures/` into the description types, with their few moves. A
//! sample stands in for every page of its look until that look is described from the model; then its file and this
//! module go.

pub mod constants;
pub mod moves;
pub mod sample_file;
pub mod sample_start;
pub mod stress;

#[cfg(test)]
mod tests;

use llamatron_strings::text::window::MSG_WINDOW_SAMPLE_LISTEN;

use crate::description::arrange::ArrangeDescription;
use crate::description::details::DetailsDescription;
use crate::description::info_bar::InfoBarDescription;
use crate::description::page::PageDescription;
use crate::description::sidebar::SidebarDescription;
use crate::description::top_bar::TopBarDescription;
use crate::keys::constants::{DOWN, ENTER, LEFT_BRACKET, PAGEDOWN, PAGEUP, RIGHT_BRACKET, UP};
use crate::lights::LightReport;
use crate::sample_pages::moves::{
    arrange_step, details_stops, flip_toggle, opened, set_gauge, step_along, step_gauge, SampleMove,
};
use crate::sample_pages::sample_file::SampleFile;
use crate::sample_pages::sample_start::{SampleOpening, SampleStart};
use crate::sample_pages::stress::StressTable;
use crate::window::cursor_place::CursorPlace;
use crate::window::input::ClickCount;
use crate::window::page_address::PageAddress;
use crate::window::targets::TargetTable;
use crate::window::PageInput;

/// Every sample, as read from its file and changed by the samples' moves.
pub struct SamplePages {
    top_bar: TopBarDescription,
    refusal: InfoBarDescription,
    arrange: ArrangeDescription,
    track_tabs: Vec<DetailsDescription>,
    shown_track_tab: usize,
    clip: DetailsDescription,
    sidebar: SidebarDescription,
    lights: LightReport,
    stress: StressTable,
}

impl SamplePages {
    /// Every sample read from its file.
    pub fn read() -> SamplePages {
        SamplePages {
            top_bar: SampleFile::TopBar.read(),
            refusal: SampleFile::InfoBarRefusal.read(),
            arrange: SampleFile::Arrange.read(),
            track_tabs: SampleFile::TRACK_TABS.iter().map(|file| file.read()).collect(),
            shown_track_tab: 0,
            clip: SampleFile::ClipSettings.read(),
            sidebar: SampleFile::SidebarPatterns.read(),
            lights: SampleFile::Lights.read(),
            stress: StressTable::default(),
        }
    }

    pub fn top_bar(&self) -> &TopBarDescription {
        &self.top_bar
    }

    /// The top bar as a page shows it: Play says Listen, with its key, where the page has something to listen to.
    pub fn top_bar_on(&self, address: &PageAddress) -> TopBarDescription {
        let mut bar = self.top_bar.clone();
        if address.is_listened_to() {
            bar.play.title = MSG_WINDOW_SAMPLE_LISTEN.to_string();
        }
        bar
    }

    /// Play or Stop pressed: until the window plays, only Play's light changes.
    pub fn set_playing(&mut self, is_playing: bool) {
        self.top_bar.is_playing = is_playing;
    }

    pub fn refusal(&self) -> &InfoBarDescription {
        &self.refusal
    }

    pub fn lights(&self) -> &LightReport {
        &self.lights
    }

    /// The sidebar, its cursor on a row where one is given, else where its sample puts it.
    pub fn sidebar(&self, cursor: Option<&CursorPlace>) -> SidebarDescription {
        let mut sidebar = self.sidebar.clone();
        if let Some(place) = cursor {
            sidebar.list.cursor = TargetTable::of(sidebar.list.places()).target(place);
        }
        sidebar
    }

    /// A page's sample, its cursor on a place where one is given, else where its sample puts it.
    pub fn describe(&self, address: &PageAddress, cursor: Option<&CursorPlace>) -> PageDescription {
        let mut page = match address {
            PageAddress::Arrange => PageDescription::Arrange(self.arrange.clone()),
            PageAddress::Track { .. } => {
                PageDescription::Details(self.track_tabs[self.shown_track_tab].clone())
            }
            PageAddress::Clip { .. } => PageDescription::Details(self.clip.clone()),
            PageAddress::StressTable => PageDescription::List(self.stress.describe()),
        };
        if let Some(place) = cursor {
            page.set_cursor(TargetTable::of(page.places()).target(place));
        }
        page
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
                perform_on_arrange(&arrange, current.as_ref(), input)
            }
            PageDescription::Details(_) => {
                self.perform_on_details(address, current.as_ref(), input)
            }
            PageDescription::List(_) => {
                self.stress.press();
                SampleMove::Nothing
            }
        }
    }

    /// Where a window opened on a sample stands; a track's tab is shown on the track's page.
    pub fn open(&mut self, sample: SampleStart) -> SampleOpening {
        let SampleStart::File(file) = sample else {
            return SampleOpening::Page(PageAddress::StressTable);
        };
        if let Some(tab) = SampleFile::TRACK_TABS.iter().position(|track_tab| *track_tab == file) {
            self.shown_track_tab = tab;
            return self.first_page(|address| matches!(address, PageAddress::Track { .. }));
        }
        match file {
            SampleFile::ClipSettings => {
                self.first_page(|address| matches!(address, PageAddress::Clip { .. }))
            }
            SampleFile::InfoBarRefusal => SampleOpening::Refusal,
            SampleFile::SidebarPatterns => SampleOpening::Sidebar,
            _ => SampleOpening::Arrange,
        }
    }

    /// The first page of a kind that Arrange's sample opens, header by header and cell by cell.
    fn first_page(&self, is_kind: fn(&PageAddress) -> bool) -> SampleOpening {
        let mut pages = self.arrange.places().into_iter().filter_map(|(_, place)| {
            match opened(&self.arrange, &place) {
                SampleMove::Open(address) => Some(address),
                _ => None,
            }
        });
        pages.find(is_kind).map_or(SampleOpening::Arrange, SampleOpening::Page)
    }

    /// Where Up or Down moves the cursor in the sidebar's list.
    pub fn perform_on_sidebar(&self, cursor: Option<&CursorPlace>, key: &str) -> SampleMove {
        let list = self.sidebar(cursor).list;
        let rows: Vec<CursorPlace> = list.places().into_iter().map(|(_, place)| place).collect();
        step_along(&rows, list.cursor_place().as_ref(), key)
    }

    /// What an input does on a details sample: keys as `press_on_details` says, a click on a tab shows it, a click
    /// elsewhere puts the cursor there, a drag on a gauge sets it.
    fn perform_on_details(
        &mut self,
        address: &PageAddress,
        current: Option<&CursorPlace>,
        input: &PageInput,
    ) -> SampleMove {
        match input {
            PageInput::Key(key) => self.press_on_details(address, current, key),
            PageInput::Click(CursorPlace::Tab(title), _) => self.show_tab(address, title),
            PageInput::Click(place, _) => SampleMove::Cursor(place.clone()),
            PageInput::Drag(place @ CursorPlace::Field(label), fraction) => {
                if let Some(field) =
                    self.details_mut(address).and_then(|shown| shown.field_mut(label))
                {
                    set_gauge(field, *fraction);
                }
                SampleMove::Cursor(place.clone())
            }
            PageInput::Drag(..) => SampleMove::Nothing,
        }
    }

    /// What a key does on a details sample: Up and Down move along its places, PgUp and PgDn show the tab before or
    /// after, `[` and `]` step the gauge under the cursor, ENTER flips the toggle under it.
    fn press_on_details(
        &mut self,
        address: &PageAddress,
        current: Option<&CursorPlace>,
        key: &str,
    ) -> SampleMove {
        match key {
            UP | DOWN => {
                let stops =
                    self.details_mut(address).map(|shown| details_stops(shown)).unwrap_or_default();
                return step_along(&stops, current, key);
            }
            PAGEUP => return self.step_tab(address, -1),
            PAGEDOWN => return self.step_tab(address, 1),
            _ => {}
        }
        let Some(CursorPlace::Field(label)) = current else {
            return SampleMove::Nothing;
        };
        let Some(field) = self.details_mut(address).and_then(|shown| shown.field_mut(label)) else {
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

    /// The details sample shown at an address, to change a value of.
    fn details_mut(&mut self, address: &PageAddress) -> Option<&mut DetailsDescription> {
        match address {
            PageAddress::Track { .. } => self.track_tabs.get_mut(self.shown_track_tab),
            PageAddress::Clip { .. } => Some(&mut self.clip),
            PageAddress::Arrange | PageAddress::StressTable => None,
        }
    }

    /// Show the track's tab before or after the one shown; only the track's page has a sample for each tab.
    fn step_tab(&mut self, address: &PageAddress, by: isize) -> SampleMove {
        let shown =
            self.shown_track_tab.checked_add_signed(by).filter(|tab| *tab < self.track_tabs.len());
        match (address, shown) {
            (PageAddress::Track { .. }, Some(tab)) => {
                self.shown_track_tab = tab;
                SampleMove::TabShown
            }
            _ => SampleMove::Nothing,
        }
    }

    /// Show the track's tab with a title, where it has a sample.
    fn show_tab(&mut self, address: &PageAddress, title: &str) -> SampleMove {
        let has_title = |details: &DetailsDescription| {
            details.chosen_tab().is_some_and(|tab| tab.title == title)
        };
        let shown = self.track_tabs.iter().position(has_title);
        match (address, shown) {
            (PageAddress::Track { .. }, Some(tab)) => {
                self.shown_track_tab = tab;
                SampleMove::TabShown
            }
            _ => SampleMove::Nothing,
        }
    }
}

/// What an input does on Arrange's sample: the arrows move the cursor, ENTER or a double-click opens a track's or a
/// clip's page, a click puts the cursor on what was clicked.
fn perform_on_arrange(
    arrange: &ArrangeDescription,
    current: Option<&CursorPlace>,
    input: &PageInput,
) -> SampleMove {
    match (input, current) {
        (PageInput::Key(key), Some(current)) if key == ENTER => opened(arrange, current),
        (PageInput::Key(key), Some(current)) => arrange_step(arrange, current, key),
        (PageInput::Click(place, ClickCount::Double), _) => opened(arrange, place),
        (PageInput::Click(place, ClickCount::Single), _) => SampleMove::Cursor(place.clone()),
        _ => SampleMove::Nothing,
    }
}
