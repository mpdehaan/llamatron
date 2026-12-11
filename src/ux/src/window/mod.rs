// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! `UxWindow`, the whole of one window, and the three calls a display engine makes of it: what an input does, what
//! the window shows now, and what moves at the screen's rate.

pub mod cursor_place;
pub mod engine_request;
pub mod input;
pub mod page_address;
pub mod page_trail;
pub mod targets;

#[cfg(test)]
mod tests;

use crate::description::info_bar::InfoBarDescription;
use crate::description::page::PageDescription;
use crate::description::sidebar::SidebarDescription;
use crate::description::subwindow::SubwindowDescription;
use crate::description::top_bar::TopBarDescription;
use crate::description::window::WindowDescription;
use crate::keys::constants::ESCAPE;
use crate::keys::key_names::tracker_key;
use crate::lights::LightReport;
use crate::sample_pages::moves::SampleMove;
use crate::sample_pages::sample_start::{SampleOpening, SampleStart};
use crate::sample_pages::SamplePages;
use crate::window::cursor_place::CursorPlace;
use crate::window::engine_request::EngineRequest;
use crate::window::input::{
    ClickCount, DragPhase, DragStep, PointerButton, PointerPress, UserInput,
};
use crate::window::page_address::PageAddress;
use crate::window::page_trail::PageTrail;
use crate::window::targets::{TargetId, TargetTable};

/// What reaches a page: a key by the tracker's name for it, a click on a place, or a drag on a place to a point along
/// its track (0 to 1).
pub enum PageInput {
    Key(String),
    Click(CursorPlace, ClickCount),
    Drag(CursorPlace, f64),
}

/// One window: the pages open with where each one's cursor is, the sidebar's cursor and whether keys go to it, what the
/// info bar tells until the next input, and what was last described of each region.
pub struct UxWindow {
    samples: SamplePages,
    trail: PageTrail,
    sidebar_cursor: Option<CursorPlace>,
    is_in_sidebar: bool,
    notice: InfoBarDescription,
    described: DescribedRegions,
    revision: u64,
}

/// What the window last described of each region, so that a region the same as then is left out.
#[derive(Default)]
struct DescribedRegions {
    top_bar: Option<TopBarDescription>,
    sidebar: Option<SidebarDescription>,
    page: Option<PageDescription>,
    subwindow: Option<SubwindowDescription>,
    info_bar: Option<InfoBarDescription>,
}

/// The window as it starts: in the spike, Arrange's sample with the sidebar's beside it.
impl Default for UxWindow {
    fn default() -> UxWindow {
        UxWindow {
            samples: SamplePages::read(),
            trail: PageTrail::at_arrange(),
            sidebar_cursor: None,
            is_in_sidebar: false,
            notice: InfoBarDescription::default(),
            described: DescribedRegions::default(),
            revision: 0,
        }
    }
}

impl UxWindow {
    /// The window opened on a sample, where a person reaches it from Arrange; on Arrange where none is named. Fixture
    /// only: it goes in stage 1 with the samples.
    pub fn on_sample(sample: Option<SampleStart>) -> UxWindow {
        let mut window = UxWindow::default();
        let Some(sample) = sample else {
            return window;
        };
        match window.samples.open(sample) {
            SampleOpening::Arrange => {}
            SampleOpening::Page(address) => window.open_page(address),
            SampleOpening::Sidebar => window.is_in_sidebar = true,
            SampleOpening::Refusal => window.notice = window.samples.refusal().clone(),
        }
        window
    }

    /// What an input does: the window changes, and the engine is asked for what only it can do. A refusal shows until
    /// the next input.
    pub fn perform(&mut self, input: UserInput) -> Vec<EngineRequest> {
        self.notice = InfoBarDescription::default();
        match input {
            UserInput::Key(stroke) => {
                if let Some(key) = tracker_key(&stroke) {
                    self.press(&key);
                }
            }
            UserInput::Pointer(press) => self.point(&press),
            UserInput::Drag(step) => self.drag(&step),
            UserInput::Text(_)
            | UserInput::Dropped(_)
            | UserInput::Chosen(_)
            | UserInput::Closing => {}
        }
        Vec::new()
    }

    /// What the window shows now, region by region; a region the same as when last described is left out.
    pub fn description(&mut self) -> WindowDescription {
        self.revision += 1;
        let page = self.describe_page();
        let sidebar = self.samples.sidebar(self.sidebar_cursor.as_ref());
        let mut top_bar = self.samples.top_bar_on(&self.trail.top().address);
        top_bar.breadcrumbs = self.trail.breadcrumbs();
        let described = &mut self.described;
        WindowDescription {
            revision: self.revision,
            top_bar: changed(&mut described.top_bar, top_bar),
            sidebar: changed(&mut described.sidebar, sidebar),
            page: changed(&mut described.page, page),
            subwindow: changed(&mut described.subwindow, SubwindowDescription::Closed),
            info_bar: changed(&mut described.info_bar, self.notice.clone()),
        }
    }

    /// What moves at the screen's rate: each light's state and the clock.
    pub fn lights(&self) -> LightReport {
        self.samples.lights().clone()
    }

    /// Show what went wrong where the window failed, lit in the info bar as a refusal is, until the next input.
    pub fn show_failure(&mut self, text: String) {
        self.notice = InfoBarDescription { text, is_refusal: true };
    }

    /// Open a page over the others.
    fn open_page(&mut self, address: PageAddress) {
        self.trail.open(address);
    }

    /// A key: `ESC` closes the page on top, never Arrange; any other goes to the sidebar or the page.
    fn press(&mut self, key: &str) {
        if key == ESCAPE {
            self.trail.close();
        } else if self.is_in_sidebar {
            if let SampleMove::Cursor(place) =
                self.samples.perform_on_sidebar(self.sidebar_cursor.as_ref(), key)
            {
                self.sidebar_cursor = Some(place);
            }
        } else {
            self.perform_on_page(&PageInput::Key(key.to_string()));
        }
    }

    /// A click with the main button: on the program's name it goes home to Arrange; on Play or Stop it plays or stops;
    /// on the sidebar's list it moves the sidebar's cursor and sends keys there; on the page it reaches the page, and
    /// sends keys there.
    fn point(&mut self, press: &PointerPress) {
        if press.button != PointerButton::Main {
            return;
        }
        let bar = self.samples.top_bar();
        let (home, play, stop) = (bar.home.target, bar.play.target, bar.stop.target);
        if press.target == home {
            self.trail.close_all();
        } else if press.target == play || press.target == stop {
            self.samples.set_playing(press.target == play);
        } else if let Some(place) = self.sidebar_place(press.target) {
            self.is_in_sidebar = true;
            self.sidebar_cursor = Some(place);
        } else if let Some(place) = self.page_place(press.target) {
            self.is_in_sidebar = false;
            self.perform_on_page(&PageInput::Click(place, press.clicks));
        }
    }

    /// A step of a drag on the page; a drag called off does nothing.
    fn drag(&mut self, step: &DragStep) {
        let place = self.page_place(step.target);
        if let (Some(place), false) = (place, step.phase == DragPhase::Cancel) {
            self.is_in_sidebar = false;
            self.perform_on_page(&PageInput::Drag(place, step.fraction));
        }
    }

    /// The one place a page's description comes from.
    fn describe_page(&self) -> PageDescription {
        let visit = self.trail.top();
        self.samples.describe(&visit.address, visit.cursor.as_ref())
    }

    /// The one place an input reaches a page.
    fn perform_on_page(&mut self, input: &PageInput) {
        let visit = self.trail.top_mut();
        match self.samples.perform(&visit.address, visit.cursor.as_ref(), input) {
            SampleMove::Cursor(place) => visit.cursor = Some(place),
            SampleMove::TabShown => visit.cursor = None,
            SampleMove::Open(address) => self.open_page(address),
            SampleMove::Refused => self.notice = self.samples.refusal().clone(),
            SampleMove::Nothing => {}
        }
    }

    /// The place a target of the page stands for.
    fn page_place(&self, target: TargetId) -> Option<CursorPlace> {
        TargetTable::of(self.describe_page().places()).place(target).cloned()
    }

    /// The row of the sidebar's list a target stands for.
    fn sidebar_place(&self, target: TargetId) -> Option<CursorPlace> {
        TargetTable::of(self.samples.sidebar(None).list.places()).place(target).cloned()
    }
}

/// A region's description where it differs from the one last described, which it then becomes.
fn changed<T: Clone + PartialEq>(last: &mut Option<T>, now: T) -> Option<T> {
    if last.as_ref() == Some(&now) {
        return None;
    }
    *last = Some(now.clone());
    Some(now)
}
