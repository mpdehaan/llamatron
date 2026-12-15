// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! `UiWindow`, the whole of one window, and the three calls a display engine makes of it: what an input does, what
//! the window shows now, and what moves at the screen's rate.

pub mod arrange_clipboard;
pub mod arrange_edits;
pub mod constants;
pub mod cursor_place;
pub mod description_cache;
pub mod dragging;
pub mod engine_request;
pub mod field_arrows;
pub mod field_edit;
pub mod glass;
pub mod history;
pub mod input;
pub mod instrument_side;
pub mod kit_keys;
pub mod list_edits;
pub mod live_page;
mod opening;
pub mod page_address;
pub mod page_lists;
pub mod page_moves;
pub mod page_trail;
pub mod pattern_edits;
pub mod pattern_keys;
pub mod pattern_mouse;
pub mod picker;
pub mod playing;
mod prompts;
pub mod questions;
pub mod roll_keys;
mod saving;
pub mod sidebar_state;
pub mod start_request;
pub mod targets;

#[cfg(test)]
mod arrange_edits_tests;
#[cfg(test)]
mod dragging_tests;
#[cfg(test)]
mod kit_keys_tests;
#[cfg(test)]
mod page_lists_tests;
#[cfg(test)]
mod pattern_edits_tests;
#[cfg(test)]
mod pattern_keys_tests;
#[cfg(test)]
mod roll_keys_tests;
#[cfg(test)]
mod step_dialog_tests;
#[cfg(test)]
mod tests;

use std::sync::Arc;

use llamatron_session::document::LoadedDocument;
use llamatron_session::input::key::Key;
use llamatron_session::program_start::{choose_sound_output, open_at_start};
use llamatron_session::set_session::SetSession;
use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{self, PageName, MSG_NO_FILE_CRUMB};
use llamatron_strings::text::window::{
    ActionTitle, MSG_WINDOW_ADD_ROW, MSG_WINDOW_NOT_BUILT, MSG_WINDOW_SONG_CORNER,
};

use crate::actions::bars::{
    UiBarGroups, LISTEN_BUTTONS, SET_PAGE_BUTTONS, SIDEBAR_FOOT, TOP_BAR, TOP_BAR_ARRANGE,
    TOP_BAR_ORDER, TOP_BAR_SET, TOP_BAR_SONG, TOP_BAR_WIZARD,
};
use crate::actions::menus::{exports, system_items_taken};
use crate::actions::{
    action_for, find, standing, UiActionId, UiActionScope, UiActionStanding, UiUserAction,
};
use crate::description::boot::{UiBootDescription, UiSplashFrames, BOOT_TIMES, SHUTDOWN_TIMES};
use crate::description::button_bar::{action_button, bar_buttons};
use crate::description::details::{UiDetailsDescription, UiTabId};
use crate::description::page::UiPageDescription;
use crate::description::sidebar::{UiModeId, UiSidebarDescription, MODES_A_ROW};
use crate::description::status::UiStatus;
use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription};
use crate::description::top_bar::{UiSongButton, UiTopBarDescription};
use crate::description::window::UiWindowDescription;
use crate::keys::key_names::{chord_keys, key_of};
use crate::lights::{playing_step, UiLightReport};
use crate::looks::arrange::{describe_arrange, UiArrangement};
use crate::looks::bespoke::pattern::{self, UiPatternTab};
use crate::looks::clip_page::jump_target;
use crate::looks::lists::{
    describe_sidebar, group_picker, group_target, mode_of, place_cursors, row_columns,
    songs_by_name,
};
use crate::looks::pages::describe_live_page;
use crate::looks::stress_table::describe_stress_table;
use crate::subwindows::confirmation::{UiAnswer, UiConfirmation};
use crate::subwindows::help::UiHelpDialog;
use crate::subwindows::step_dialog::UiStepDialog;
use crate::window::arrange_clipboard::UiArrangeClipboard;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::description_cache::UiDescriptionCache;
use crate::window::dragging::{sidebar_origin, UiClickedPlace, UiPress, UiPressOrigin};
use crate::window::engine_request::{UiEngineRequest, UiFileChoice};
use crate::window::glass::{UiGlassColor, UiTypeSize};
use crate::window::input::{
    UiChosenPath, UiClickCount, UiDragPhase, UiDragStep, UiDroppedFile, UiEdgeCrossing,
    UiKeyRegion, UiPointerButton, UiPointerPress, UiRegionClick, UiTextEntry, UiUserInput,
};
use crate::window::live_page::perform_on_live;
use crate::window::page_address::UiPageAddress;
use crate::window::page_moves::{perform_on_arrange, sidebar_step, UiPageMove};
use crate::window::page_trail::{UiPageTrail, UiPageVisit};
use crate::window::picker::{UiPicker, UiPickerFrame, UiPickerSubject};
use crate::window::questions::UiReply;
use crate::window::sidebar_state::{UiSidebarShown, UiSidebarState};
use crate::window::targets::{UiTargetId, UiTargetTable};

/// A step to the sidebar's region above, or below.
const UPWARD: isize = -1;
const DOWNWARD: isize = 1;

/// What reaches a page: a key by the tracker's name for it, a click on a place, or a step of a drag on a place.
pub enum UiPageInput {
    Key(Key),
    Click(UiCursorPlace, UiClickCount),
    Drag(UiCursorPlace, UiDragStep),
}

/// One window: the pages open with where each one's cursor is, where the person is in the sidebar, the region the keys
/// go to, which of the top bar's buttons the keys' cursor is on there (counted from its left), the subwindow open over
/// the page and, while it is a picker, the picker; which of the page's own buttons the keys' cursor is on there; what
/// the status tells until the next input, what was last described of each region, the boot, until it is described,
/// and whether the box's look is switched off; what the system's chooser was last asked for, what an input asks of the
/// display engine besides its action's own requests, and whether it quits once the set is saved.
pub struct UiWindow {
    session: SetSession,
    trail: UiPageTrail,
    sidebar: UiSidebarState,
    key_region: UiKeyRegion,
    top_bar_cursor: usize,
    page_button_cursor: usize,
    subwindow: UiSubwindowDescription,
    picker: Option<UiPicker>,
    help: Option<UiHelpDialog>,
    confirmation: Option<UiConfirmation>,
    step_dialog: Option<UiStepDialog>,
    notice: UiStatus,
    described: UiDescribedRegions,
    revision: u64,
    boot: Option<UiBootDescription>,
    is_off: bool,
    clipboard: UiArrangeClipboard,
    choosing: Option<UiFileChoice>,
    asked: Vec<UiEngineRequest>,
    is_quitting: bool,
    glass_color: UiGlassColor,
    type_size: UiTypeSize,
    page_cache: UiDescriptionCache<UiPageVisit, UiPageDescription>,
    sidebar_cache: UiDescriptionCache<UiSidebarShown, UiSidebarDescription>,
    arrangement_cache: UiDescriptionCache<(), UiArrangement>,
    press: Option<UiPress>,
    first_click: Option<UiClickedPlace>,
}

/// What the window last described of each region, so that a region the same as then is left out.
#[derive(Default)]
struct UiDescribedRegions {
    top_bar: Option<UiTopBarDescription>,
    sidebar: Option<UiSidebarDescription>,
    page: Option<UiPageDescription>,
    subwindow: Option<UiSubwindowDescription>,
    status: Option<UiStatus>,
}

impl UiWindow {
    /// The window on an open set, at Arrange.
    pub fn new(session: SetSession) -> UiWindow {
        UiWindow {
            session,
            trail: UiPageTrail::at_arrange(),
            sidebar: UiSidebarState::default(),
            key_region: UiKeyRegion::Page,
            // The keys reach the top bar past the power button, which only Left reaches.
            top_bar_cursor: 0,
            page_button_cursor: 0,
            subwindow: UiSubwindowDescription::Closed,
            picker: None,
            help: None,
            confirmation: None,
            step_dialog: None,
            notice: UiStatus::default(),
            described: UiDescribedRegions::default(),
            revision: 0,
            boot: Some(UiBootDescription {
                times: BOOT_TIMES,
                shutdown: SHUTDOWN_TIMES,
                splash: UiSplashFrames::default(),
            }),
            is_off: false,
            clipboard: UiArrangeClipboard::default(),
            choosing: None,
            asked: Vec::new(),
            is_quitting: false,
            glass_color: UiGlassColor::default(),
            type_size: UiTypeSize::default(),
            page_cache: UiDescriptionCache::default(),
            sidebar_cache: UiDescriptionCache::default(),
            arrangement_cache: UiDescriptionCache::default(),
            press: None,
            first_click: None,
        }
    }

    /// What an input does: the window changes, and the engine is asked for what only it can do. A refusal, or a file
    /// chosen or dropped, shows until the next input. While the box is switched off, a key or a click only switches it
    /// back on.
    pub fn perform(&mut self, input: UiUserInput) -> Vec<UiEngineRequest> {
        self.perform_input(input);
        self.go_on_quitting();
        let requests = std::mem::take(&mut self.asked);
        #[cfg(test)]
        crate::testing::record::record_requests(&requests);
        requests
    }

    /// What an input does.
    fn perform_input(&mut self, input: UiUserInput) {
        if self.is_off {
            if input == UiUserInput::Closing {
                self.quit();
            }
            return;
        }
        // A press let go and the glass measured leave the status as the press before set it, so that a refusal of a row
        // clicked in a picker stays in sight.
        let is_let_go = matches!(&input, UiUserInput::Drag(step) if step.phase == UiDragPhase::End);
        if !is_let_go && !matches!(input, UiUserInput::Room(_)) {
            self.notice = UiStatus::default();
        }
        // A second click follows its first's letting go at once; any other input between them makes it a click alone.
        if !is_let_go && !matches!(input, UiUserInput::Pointer(_)) {
            self.first_click = None;
        }
        match input {
            UiUserInput::Key(stroke) => {
                if let Some(key) = key_of(&stroke) {
                    self.press(key, stroke.crossing());
                }
            }
            UiUserInput::Action(chosen) => self.act(chosen.action),
            UiUserInput::Pointer(press) => self.point(&press),
            UiUserInput::Region(_) if self.picker.is_some() => self.go_back(),
            UiUserInput::Region(UiRegionClick { region }) if region.is_in_sidebar() => {
                self.click_sidebar(region);
            }
            UiUserInput::Region(UiRegionClick { region }) => self.give_keys(region),
            UiUserInput::Drag(step) => self.drag(&step),
            UiUserInput::Text(entry) => self.type_into(entry),
            UiUserInput::Dropped(UiDroppedFile { path }) => self.open_set_file(path),
            UiUserInput::Chosen(UiChosenPath { path }) => self.take_chosen(path),
            UiUserInput::Room(room) => self.trail.set_room(room),
            UiUserInput::Closing => self.quit(),
        }
    }

    /// What the window shows now, region by region; a region the same as when last described is left out, and the
    /// boot is described once, in the first.
    pub fn description(&mut self) -> UiWindowDescription {
        self.revision += 1;
        let pattern = self.page_address().pattern_name();
        let sounding = pattern.and_then(|pattern| playing_step(&self.session, pattern));
        self.trail.top_mut().sounding = sounding;
        pattern::lay_out_roll(&self.session.document, self.trail.top_mut());
        let mut page = UiPageDescription::clone(&self.describe_page());
        match &mut page {
            UiPageDescription::Details(details) => {
                details.buttons = bar_buttons(self, &self.page_bars());
                details.button_cursor = (self.key_region == UiKeyRegion::PageButtons)
                    .then(|| self.bar_action(UiKeyRegion::PageButtons))
                    .flatten();
                details.legend = self.pattern_legend();
            }
            UiPageDescription::Arrange(arrange) => {
                arrange.song_settings = action_button(self, UiActionId::SongSettings);
                arrange.title = Some(MSG_WINDOW_SONG_CORNER.to_string());
                arrange.play_hint = Some(ActionTitle::PLAY.to_string());
                arrange.is_carrying = self.is_carrying();
            }
            UiPageDescription::List(_) => {}
        }
        // One cursor in the whole window, where the keys are: the page's and the sidebar list's show only while the
        // keys are in their region, and under a subwindow what it opened from still shows its cursor; a drag from the
        // sidebar shows where it would land on the page.
        if self.key_region != UiKeyRegion::Page && !self.is_carrying() {
            page.set_cursor(None);
        }
        let sidebar = self.described_sidebar();
        let top_bar = self.top_bar();
        let status = self.status();
        let taken = system_items_taken(self);
        let described = &mut self.described;
        let description = UiWindowDescription {
            revision: self.revision,
            top_bar: changed(&mut described.top_bar, top_bar),
            sidebar: changed(&mut described.sidebar, sidebar),
            page: changed(&mut described.page, page),
            subwindow: changed(&mut described.subwindow, self.subwindow.clone()),
            status: changed(&mut described.status, status),
            system_items_taken: taken,
            chord_keys: chord_keys(),
            boot: self.boot.take(),
        };
        #[cfg(test)]
        crate::testing::record::record_description(&description, &self.lights());
        description
    }

    /// The sidebar as described: its foot's buttons, the region of it the keys are in, and its list's cursor only
    /// while the keys are on the list, the row whose page is shown having its dot.
    fn described_sidebar(&self) -> UiSidebarDescription {
        let mut sidebar = self.sidebar();
        sidebar.buttons = bar_buttons(self, &[SIDEBAR_FOOT]);
        sidebar.keys_in = self.key_region.is_in_sidebar().then_some(self.key_region);
        sidebar.foot_cursor = (self.key_region == UiKeyRegion::Foot)
            .then(|| self.bar_action(UiKeyRegion::Foot))
            .flatten();
        sidebar.list.chosen = sidebar.list.cursor.filter(|_| self.is_sidebar_row_shown());
        sidebar.list.cursor = sidebar.list.cursor.filter(|_| self.key_region == UiKeyRegion::List);
        sidebar
    }

    /// The tab of a pattern's page shown; none on any other page.
    pub(crate) fn pattern_tab(&self) -> Option<UiPatternTab> {
        pattern::shown_tab(&self.session.document, self.trail.top())
    }

    /// The pattern shown and how; none on any other page.
    pub(crate) fn shown_pattern(&self) -> Option<pattern::UiShownPattern> {
        pattern::shown_pattern(&self.session.document, self.trail.top())
    }

    /// The top bar as it shows now, with the buttons where the person is, the keys' cursor on one
    /// of them while the keys are on the bar.
    fn top_bar(&self) -> UiTopBarDescription {
        let song_parts = bar_buttons(self, &[TOP_BAR_SONG]);
        let song = UiSongButton {
            name: self.session.document.current_song_name().to_string(),
            settings: song_parts.first().cloned(),
            songs: song_parts.last().cloned(),
        };
        UiTopBarDescription {
            is_off: self.is_off,
            arrange_buttons: bar_buttons(self, &[TOP_BAR_ARRANGE]),
            set_name: self.set_name(),
            is_set_unsaved: self.session.document.is_dirty(),
            set_buttons: bar_buttons(self, &[TOP_BAR_SET]),
            song,
            wizard_buttons: bar_buttons(self, &[TOP_BAR_WIZARD]),
            buttons: bar_buttons(self, &[TOP_BAR]),
            clock_text: self.arrangement().length_text.clone(),
            cursor: (self.key_region == UiKeyRegion::TopBar)
                .then(|| self.top_bar_action())
                .flatten(),
            glass_color: self.glass_color,
            type_size_percent: self.type_size.percent(),
        }
    }

    /// Every button of the top bar, from its left.
    fn top_bar_actions(&self) -> Vec<UiActionId> {
        let buttons = bar_buttons(self, &TOP_BAR_ORDER);
        buttons.into_iter().map(|button| button.action).collect()
    }

    /// The action of the top bar's button the keys' cursor is on, the last where fewer buttons show than when it was
    /// put there.
    fn top_bar_action(&self) -> Option<UiActionId> {
        self.bar_action(UiKeyRegion::TopBar)
    }

    /// The bars of the page's own buttons under its tab box: Save and Save As on the set's page's Set tab, then Listen
    /// and Stop where the page has something of its own to listen to.
    fn page_bars(&self) -> Vec<UiBarGroups> {
        let listens = self.is_listened_to().then_some(LISTEN_BUTTONS);
        let saves = self.is_on_set_tab().then_some(SET_PAGE_BUTTONS);
        saves.into_iter().chain(listens).collect()
    }

    /// Every button of a bar of buttons the keys reach, from its left: the top bar's, the sidebar's foot's or the
    /// page's own; none in any other region.
    fn bar_actions(&self, region: UiKeyRegion) -> Vec<UiActionId> {
        let buttons = match region {
            UiKeyRegion::TopBar => return self.top_bar_actions(),
            UiKeyRegion::Foot => bar_buttons(self, &[SIDEBAR_FOOT]),
            UiKeyRegion::PageButtons => bar_buttons(self, &self.page_bars()),
            _ => Vec::new(),
        };
        buttons.into_iter().map(|button| button.action).collect()
    }

    /// Where the keys' cursor is along a bar of buttons, counted from its left.
    fn bar_cursor(&mut self, region: UiKeyRegion) -> &mut usize {
        match region {
            UiKeyRegion::Foot => &mut self.sidebar.foot_cursor,
            UiKeyRegion::PageButtons => &mut self.page_button_cursor,
            _ => &mut self.top_bar_cursor,
        }
    }

    /// The action of a bar's button the keys' cursor is on, the last where fewer buttons show than when it was put
    /// there.
    fn bar_action(&self, region: UiKeyRegion) -> Option<UiActionId> {
        let actions = self.bar_actions(region);
        let cursor = match region {
            UiKeyRegion::Foot => self.sidebar.foot_cursor,
            UiKeyRegion::PageButtons => self.page_button_cursor,
            _ => self.top_bar_cursor,
        };
        actions.get(cursor.min(actions.len().saturating_sub(1))).copied()
    }

    /// A key on a bar of buttons, the top bar, the sidebar's foot or the page's own: Left and Right move the cursor
    /// along its buttons, stopping at either end, but Left from the top bar's first going on to the sidebar's mode keys
    /// before it, at their last, and Right from the foot's last on to the page; Down from the top bar gives the keys to
    /// the page under it, Up from the foot back to the sidebar's list and Up from the page's buttons back to the page;
    /// ENTER presses the button under the cursor, as a click does.
    fn press_on_bar(&mut self, key: Key) {
        let region = self.key_region;
        let last = self.bar_actions(region).len().saturating_sub(1);
        let at = (*self.bar_cursor(region)).min(last);
        let is_top_bar = region == UiKeyRegion::TopBar;
        let is_foot = region == UiKeyRegion::Foot;
        match key {
            Key::Left if at == 0 && is_top_bar => {
                self.sidebar.mode_cursor = self.modes().len().saturating_sub(1);
                self.give_keys(UiKeyRegion::Modes);
            }
            Key::Left => *self.bar_cursor(region) = at.saturating_sub(1),
            Key::Right if at < last => *self.bar_cursor(region) = at + 1,
            Key::Right if is_foot => self.give_keys(UiKeyRegion::Page),
            Key::Up if is_foot => self.give_keys(UiKeyRegion::List),
            Key::Up if !is_top_bar => self.give_keys(UiKeyRegion::Page),
            Key::Down if is_top_bar => self.give_keys(UiKeyRegion::Page),
            Key::Enter => {
                if let Some(action) = self.bar_action(region) {
                    self.act(action);
                }
            }
            _ => {}
        }
    }

    /// What moves at the screen's rate: each light of Arrange as the session plays, the clock, and the playing step of
    /// the pattern shown.
    pub fn lights(&self) -> UiLightReport {
        let pattern = self.page_address().pattern_name();
        UiLightReport::of(&self.session, &self.arrangement(), pattern)
    }

    /// The page shown, as its look describes it: the one place a page's description comes from, built again only once
    /// the set or the visit changes; the stress table, which shows the window's revision, every time.
    pub(crate) fn describe_page(&self) -> Arc<UiPageDescription> {
        let visit = self.trail.top();
        if visit.address == UiPageAddress::StressTable {
            return Arc::new(self.build_page());
        }
        self.page_cache.description(self.session.document.revision(), visit, || self.build_page())
    }

    /// Arrange and the song's length, worked out again only once the set changes.
    fn arrangement(&self) -> Arc<UiArrangement> {
        let revision = self.session.document.revision();
        self.arrangement_cache
            .description(revision, &(), || describe_arrange(&self.session.document))
    }

    /// The page shown, described now.
    fn build_page(&self) -> UiPageDescription {
        let visit = self.trail.top();
        if let Some(mut live) = describe_live_page(&self.session.document, visit) {
            if let Some(place) = visit.cursor.as_ref() {
                live.cursor = UiTargetTable::of(live.places()).target(place);
            }
            return UiPageDescription::Details(Box::new(live));
        }
        let mut page = match visit.address {
            UiPageAddress::StressTable => {
                UiPageDescription::List(describe_stress_table(self.revision))
            }
            _ => UiPageDescription::Arrange(self.arrangement().arrange.clone()),
        };
        if let Some(place) = visit.cursor.as_ref() {
            page.set_cursor(UiTargetTable::of(page.places()).target(place));
        }
        page
    }

    /// The page shown where it is an object's page, on the tab its visit shows, its cursor where the visit puts it;
    /// None on Arrange and the stress table.
    fn live_page(&self) -> Option<UiDetailsDescription> {
        match &*self.describe_page() {
            UiPageDescription::Details(live) => Some(UiDetailsDescription::clone(live)),
            UiPageDescription::Arrange(_) | UiPageDescription::List(_) => None,
        }
    }

    /// The page shown, by what it shows.
    pub(crate) fn page_address(&self) -> &UiPageAddress {
        &self.trail.top().address
    }

    /// The sidebar as it shows now, filtered, its cursors on its row and its mode icon; its foot's buttons are the
    /// description's. Its rows are built again only once the set, the mode, the group or the filter changes.
    pub(crate) fn sidebar(&self) -> UiSidebarDescription {
        let state = &self.sidebar;
        let revision = self.session.document.revision();
        let rows = self.sidebar_cache.description(revision, &state.shown(), || {
            describe_sidebar(&self.session.document, state)
        });
        let mut sidebar = UiSidebarDescription::clone(&rows);
        place_cursors(&mut sidebar, state);
        sidebar
    }

    /// Show a pattern's page's next tab, after its last its first, the cursor where the tab opens; false on any other
    /// page.
    pub(crate) fn show_next_tab(&mut self) -> bool {
        let is_shown = pattern::show_next_tab(&self.session.document, self.trail.top_mut());
        if is_shown {
            self.open_cursor();
        }
        is_shown
    }

    /// The cursor put where the page shown opens, in a pattern's drawing where it opens on one.
    fn open_cursor(&mut self) {
        self.trail.top_mut().cursor = self.opening_place();
        self.land_in_drawing();
    }

    /// Where the cursor stands as the page shown opens: on its tab or its first field; else where its description puts
    /// it; else on its first section that opens and closes.
    fn opening_place(&self) -> Option<UiCursorPlace> {
        let page = self.describe_page();
        let places = page.places().into_iter().map(|(_, place)| place);
        let mut sections = places.filter(|place| matches!(place, UiCursorPlace::Section(_)));
        page.first_place().or_else(|| page.cursor_place()).or_else(|| sections.next())
    }

    /// Open or close the section of the page shown that the cursor is on; false where it is on none.
    pub(crate) fn open_or_close_section(&mut self) -> bool {
        let Some(UiCursorPlace::Section(title)) = self.describe_page().cursor_place() else {
            return false;
        };
        pattern::open_or_close_section(&self.session.document, self.trail.top_mut(), &title)
    }

    /// Where the keys go now: to the subwindow open, where only the window's own actions take them; else to the region
    /// the keys are in: the sidebar above its list (its mode icons, its group's name, its filter box), its list, the
    /// page or the top bar.
    pub(crate) fn key_scope(&self) -> UiActionScope {
        if self.has_subwindow() {
            return UiActionScope::Window;
        }
        match self.key_region {
            UiKeyRegion::Modes | UiKeyRegion::Group | UiKeyRegion::Filter => UiActionScope::Modes,
            UiKeyRegion::List => UiActionScope::Sidebar,
            UiKeyRegion::Page => UiActionScope::Page,
            UiKeyRegion::TopBar | UiKeyRegion::Foot | UiKeyRegion::PageButtons => {
                UiActionScope::Bar
            }
        }
    }

    /// Give the keys to a region; a region of the sidebar is where Left from the page's left edge brings them back to,
    /// and keys leaving the sidebar end its browsing.
    fn give_keys(&mut self, region: UiKeyRegion) {
        if region.is_in_sidebar() {
            self.sidebar.region = region;
        } else {
            self.sidebar.is_browsing = false;
        }
        self.key_region = region;
    }

    /// A click in the sidebar gives it the keys, and the arrows on its list then show each row's page until the keys
    /// leave the sidebar (the user, 2026-12-14).
    fn click_sidebar(&mut self, region: UiKeyRegion) {
        self.give_keys(region);
        self.sidebar.is_browsing = true;
    }

    /// Where Left from the page's left edge takes the keys: the sidebar's region they last left it from, but never the
    /// mode keys, which stand in the top bar and are reached only by Up (the user, 2026-12-14); there, its list.
    fn sidebar_return(&self) -> UiKeyRegion {
        match self.sidebar.region {
            UiKeyRegion::Modes => UiKeyRegion::List,
            region => region,
        }
    }

    /// The sidebar's regions from its top: its mode icons, its group's name where its mode has groups, its filter box
    /// and its list.
    fn sidebar_regions(&self) -> Vec<UiKeyRegion> {
        let has_group = self.sidebar().group.is_some();
        let regions =
            [UiKeyRegion::Modes, UiKeyRegion::Group, UiKeyRegion::Filter, UiKeyRegion::List];
        regions.into_iter().filter(|region| has_group || *region != UiKeyRegion::Group).collect()
    }

    /// Give the keys to the sidebar's region above or below the one they are in, where there is one.
    fn step_sidebar_region(&mut self, by: isize) {
        let regions = self.sidebar_regions();
        let at = regions.iter().position(|region| *region == self.key_region);
        let stepped = at.and_then(|at| at.checked_add_signed(by)).and_then(|at| regions.get(at));
        if let Some(region) = stepped.copied() {
            self.give_keys(region);
        }
    }

    /// The power button: the program quits, as Quit does, asking first where the set has unsaved changes; with nothing
    /// to ask, the box switches off, the page plays its shutdown, and the program quits as the page closes, nothing
    /// switching it back on.
    pub(crate) fn power_off(&mut self) {
        if self.session.document.is_dirty() {
            self.quit();
        } else {
            self.is_off = true;
        }
    }

    pub(crate) fn has_subwindow(&self) -> bool {
        self.subwindow != UiSubwindowDescription::Closed
    }

    /// Open a subwindow over the page, the only one.
    pub(crate) fn open_subwindow(&mut self, subwindow: UiSubwindowDescription) {
        self.subwindow = subwindow;
    }

    /// Whether there is anything to close: a subwindow, or a page over Arrange.
    pub(crate) fn can_go_back(&self) -> bool {
        self.has_subwindow() || *self.page_address() != UiPageAddress::Arrange
    }

    /// Close the topmost thing, one layer at a time: a subwindow, then the page on top, never Arrange.
    pub(crate) fn go_back(&mut self) {
        if let Some(dialog) = self.step_dialog.as_mut() {
            if dialog.close_flyout(&mut self.session.document) {
                self.subwindow = dialog.subwindow(&self.session.document);
                return;
            }
            return self.answer(UiAnswer::No);
        }
        if self.has_subwindow() {
            self.subwindow = UiSubwindowDescription::Closed;
            self.picker = None;
            self.help = None;
            self.confirmation = None;
        } else {
            self.trail.close();
            self.leave_page_buttons();
        }
    }

    /// Close every page over Arrange.
    pub(crate) fn show_arrange(&mut self) {
        self.trail.close_all();
        self.leave_page_buttons();
    }

    /// The keys given back to the page where they were on the buttons of a page just closed.
    fn leave_page_buttons(&mut self) {
        if self.key_region == UiKeyRegion::PageButtons {
            self.give_keys(UiKeyRegion::Page);
        }
    }

    /// A key: the action it does here, where one takes it; else, unless a subwindow is open, the sidebar's, a bar's or
    /// the page's own move, Up where the page's cursor has nothing above it giving the keys to the top bar and Down
    /// where it has nothing below it to the page's own buttons, where it has any, Down off the end of the sidebar's list
    /// to its foot's buttons;
    /// and, pressed fresh, Left where the page's cursor has nothing to its left giving the keys back to the sidebar
    /// where they were, Right where the sidebar's has nothing to its right giving them to the page (1454 A).
    fn press(&mut self, key: Key, crossing: UiEdgeCrossing) {
        if let Some(action) = action_for(self, key) {
            return self.perform_action(action, Some(key));
        }
        match self.key_scope() {
            UiActionScope::Window => self.press_in_subwindow(key),
            UiActionScope::Bar => self.press_on_bar(key),
            UiActionScope::Modes => self.press_above_list(key, crossing),
            UiActionScope::Sidebar if key == Key::Enter => self.open_sidebar_row(),
            UiActionScope::Sidebar => match sidebar_step(&self.sidebar().list, key) {
                UiPageMove::Cursor(place) => self.browse_sidebar(place),
                _ if key == Key::Up => self.step_sidebar_region(UPWARD),
                _ if key == Key::Down && !self.bar_actions(UiKeyRegion::Foot).is_empty() => {
                    self.give_keys(UiKeyRegion::Foot);
                }
                _ if key == Key::Right && crossing == UiEdgeCrossing::Crosses => {
                    self.give_keys(UiKeyRegion::Page);
                }
                _ => {}
            },
            UiActionScope::Page => {
                let is_moved =
                    self.press_on_pattern(key) || self.perform_on_page(&UiPageInput::Key(key));
                match key {
                    Key::Up if !is_moved => self.give_keys(UiKeyRegion::TopBar),
                    Key::Down
                        if !is_moved && !self.bar_actions(UiKeyRegion::PageButtons).is_empty() =>
                    {
                        self.page_button_cursor = 0;
                        self.give_keys(UiKeyRegion::PageButtons);
                    }
                    Key::Left if !is_moved && crossing == UiEdgeCrossing::Crosses => {
                        // A list whose mode was just chosen has no row chosen yet: its first is, so that the keys
                        // land on a row, the page worked on staying.
                        self.give_keys(self.sidebar_return());
                        self.enter_sidebar_list();
                    }
                    _ => {}
                }
            }
        }
    }

    /// A key on the sidebar's mode keys, at the top bar's left, or in the sidebar above its list: the arrows on the mode
    /// keys move their cursor, Down going on to the sidebar's list and Right from the last on to the top bar's first
    /// button; Up and Down on the
    /// group's name and the filter box go to the region above or below, and Right on the group's name, pressed fresh,
    /// to the page; ENTER on the group's name opens its picker.
    fn press_above_list(&mut self, key: Key, crossing: UiEdgeCrossing) {
        let crosses = crossing == UiEdgeCrossing::Crosses;
        match (self.key_region, key) {
            (UiKeyRegion::Modes, Key::Right) if self.is_at_row_end() => {
                self.top_bar_cursor = 0;
                self.give_keys(UiKeyRegion::TopBar);
            }
            (UiKeyRegion::Group, Key::Right) if crosses => self.give_keys(UiKeyRegion::Page),
            (UiKeyRegion::Modes, _) => self.move_mode_cursor(key),
            (UiKeyRegion::Group, Key::Enter) => self.open_group_picker(),
            (_, Key::Up) => self.step_sidebar_region(UPWARD),
            (_, Key::Down) => {
                self.step_sidebar_region(DOWNWARD);
                self.enter_sidebar_list();
            }
            _ => {}
        }
    }

    /// An action chosen from the menu bar or pressed as a button, done where it applies.
    fn act(&mut self, id: UiActionId) {
        if let Some((_, action)) =
            find(id).filter(|_| standing(self, id) == UiActionStanding::Applies)
        {
            self.perform_action(action, None);
        }
    }

    /// Do an action, pressed with a key or chosen without one; where it is not built yet, the status says so.
    fn perform_action(&mut self, action: &UiUserAction, key: Option<Key>) {
        if action.does.is_none() {
            self.say_not_built(action.title);
        }
        action.perform(self, key);
    }

    /// Say in the status that what a title names is not built yet.
    fn say_not_built(&mut self, title: &str) {
        let text = named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, title.into())]);
        self.notice = UiStatus::new(text);
    }

    /// A click with the main button: while a picker is open, on one of its rows it chooses that row, anywhere else it
    /// closes the picker and does nothing more; on a mode of the sidebar it shows that mode, the keys going to the icons there; on the group's name
    /// it opens the picker of groups, the keys going there; on the sidebar's list it moves the sidebar's cursor,
    /// showing the row's page as Up and Down there do, a double-click doing what ENTER does, and sends keys there; on the page it reaches the
    /// page, and sends keys there, as the arrows had moved the cursor to what was clicked.
    fn point(&mut self, press: &UiPointerPress) {
        if press.button != UiPointerButton::Main || self.is_second_click_let_be(press) {
            return;
        }
        if let Some(dialog) = self.step_dialog.as_mut() {
            if dialog.click(&mut self.session.document, press.target, press.cell) {
                self.subwindow = dialog.subwindow(&self.session.document);
            }
            return;
        }
        if let Some(help) = self.help.as_mut() {
            if help.click(press.target) {
                self.subwindow = help.subwindow();
            }
            return;
        }
        if let Some(picker) = &self.picker {
            match picker.row_of(press.target) {
                Some(row) => self.choose_in_picker(row),
                None => self.go_back(),
            }
        } else if let Some(mode) = mode_of(press.target) {
            self.give_keys(UiKeyRegion::Modes);
            self.show_mode(mode);
        } else if press.target == group_target() {
            self.click_sidebar(UiKeyRegion::Group);
            self.open_group_picker();
        } else if let Some(place) = self.sidebar_place(press.target) {
            self.press_sidebar_row(place, press.clicks);
        } else if let Some(place) = self.play_button_place(press.target) {
            self.give_keys(UiKeyRegion::Page);
            self.press_play_button(place);
        } else if self.click_on_roll(press)
            || self.click_on_kit(press)
            || self.click_on_steps(press)
        {
            self.give_keys(UiKeyRegion::Page);
        } else if let Some(place) = self.page_place(press.target) {
            self.give_keys(UiKeyRegion::Page);
            if press.clicks == UiClickCount::Single {
                self.begin_press(UiPressOrigin::Page(place.clone()));
            }
            self.perform_on_page(&UiPageInput::Click(place, press.clicks));
        }
    }

    /// A press on a row of the sidebar's list: its cursor goes there, and the row's page shows once the press is let
    /// go unmoved, so that a drag from the row leaves the page as it is; two clicks open the row's page, and on the row
    /// that adds an item, add one.
    fn press_sidebar_row(&mut self, place: UiCursorPlace, clicks: UiClickCount) {
        self.click_sidebar(UiKeyRegion::List);
        self.sidebar.cursor = Some(place.clone());
        let origin = sidebar_origin(place.clone(), self.sidebar_row());
        match (clicks, origin) {
            (UiClickCount::Single, Some(origin)) => self.begin_press(origin),
            (UiClickCount::Single, None) => self.browse_sidebar(place),
            (UiClickCount::Double, _) => {
                self.browse_sidebar(place);
                self.open_sidebar_row();
            }
        }
    }

    /// Text typed into a box: the sidebar's filter, or a confirmation's box, such as Save As's file name.
    fn type_into(&mut self, entry: UiTextEntry) {
        if entry.target == self.sidebar().filter {
            self.sidebar.filter = entry.text;
        } else if let Some(confirmation) = self.confirmation.as_mut() {
            if confirmation.type_into(entry.target, entry.text) {
                self.subwindow = confirmation.subwindow();
            }
        }
    }

    /// Whether the page shown is the set's page on a tab of a title.
    fn is_on_set_page_tab(&self, title: &str) -> bool {
        let visit = self.trail.top();
        let shown = visit.tab.as_deref().unwrap_or(labels::MSG_SET_TAB);
        visit.address == UiPageAddress::SetFile && shown == title
    }

    /// Whether the page shown is the set's page on its Set tab, under which Save and Save As stand.
    pub(crate) fn is_on_set_tab(&self) -> bool {
        self.is_on_set_page_tab(labels::MSG_SET_TAB)
    }

    /// Whether the page shown is the set's page on its Song tab, which shows the current song.
    pub(crate) fn is_on_song_tab(&self) -> bool {
        self.is_on_set_page_tab(labels::MSG_SONG_TAB)
    }

    /// Open the set's page on a tab of a title over the page shown, the keys going to it.
    fn open_set_page_on(&mut self, title: &str) {
        if *self.page_address() != UiPageAddress::SetFile {
            self.open_with_keys(UiPageAddress::SetFile);
        }
        self.trail.top_mut().tab = Some(title.to_string());
        self.open_cursor();
    }

    /// The set's file name, as the top bar shows it.
    /// The open set's file name, as the text UI shows it; its word for no file where the set has none yet.
    pub(crate) fn set_name(&self) -> String {
        let name = self.session.document.file_name();
        name.unwrap_or_else(|| MSG_NO_FILE_CRUMB.to_string())
    }

    /// Whether a dialog open takes an answer, YES or NO, OK or Cancel.
    pub(crate) fn has_answer(&self) -> bool {
        self.confirmation.is_some() || self.step_dialog.is_some()
    }

    /// Open a dialog of a pattern's step over the page, the only subwindow.
    pub(crate) fn open_step_dialog(&mut self, dialog: UiStepDialog) {
        self.subwindow = dialog.subwindow(&self.session.document);
        self.step_dialog = Some(dialog);
    }

    /// Ask before an action, in a dialog over the page, the only subwindow.
    pub(crate) fn confirm(&mut self, confirmation: UiConfirmation) {
        self.subwindow = confirmation.subwindow();
        self.confirmation = Some(confirmation);
    }

    /// Answer the confirmation open, which closes: YES answers the edit's question it asks, does the list's edit it asks
    /// before, stores the value typed in a field's box, or opens the set file it asks before opening; any other action
    /// is not built yet, as the status says.
    pub(crate) fn answer(&mut self, answer: UiAnswer) {
        if let Some(dialog) = self.step_dialog.take() {
            self.subwindow = UiSubwindowDescription::Closed;
            match dialog.answer(&mut self.session.document, answer) {
                Ok(()) => self.record_edit(),
                Err(refusal) => self.show_refusal(refusal),
            }
            return;
        }
        let Some(confirmation) = self.confirmation.take() else {
            return;
        };
        self.go_back();
        if answer == UiAnswer::No {
            return;
        }
        if let Some(question) = confirmation.question().cloned() {
            let text = confirmation.text().unwrap_or_default().to_string();
            return self.reply(question, &UiReply::Yes(&text));
        }
        let (edit, typed, opens) =
            (confirmation.edit.clone(), confirmation.typed(), confirmation.opens.clone());
        match (edit, typed, opens) {
            (Some(edit), ..) => self.make_list_edit(edit, confirmation.text()),
            (None, Some((field, text)), _) => self.type_into_field(&field, &text),
            (None, None, Some(path)) => self.open_set_now(&path),
            (None, None, None) => self.say_not_built(confirmation.action),
        }
    }

    /// Open the page of the sidebar's row under its cursor, over the page shown, where the row has one; on the last
    /// row, add an item, as Add does.
    fn open_sidebar_row(&mut self) {
        if self.is_on_new_row() {
            self.add_to_list();
        } else if let Some(row) = self.sidebar_row() {
            self.open_with_keys(row);
        }
    }

    /// The page of the sidebar's row under its cursor; none on the row that adds an item.
    fn sidebar_row(&self) -> Option<UiPageAddress> {
        if self.is_on_new_row() {
            return None;
        }
        let sidebar = self.sidebar();
        let mode = sidebar.modes.iter().find(|mode| mode.is_chosen).map(|mode| mode.id)?;
        let Some(UiCursorPlace::Row(name)) = sidebar.list.cursor_place() else {
            return None;
        };
        Some(UiPageAddress::Item { mode, name })
    }

    /// The page J opens from what the cursor is on where the keys are: the sidebar's row's, or a clip's pattern; none
    /// where the cursor is on nothing with a page.
    pub(crate) fn jump_target(&self) -> Option<UiPageAddress> {
        match self.key_scope() {
            UiActionScope::Sidebar => self.sidebar_row(),
            UiActionScope::Page => {
                let cursor = self.describe_page().cursor_place();
                jump_target(&self.session.document, self.page_address(), cursor.as_ref())
            }
            UiActionScope::Window | UiActionScope::Modes | UiActionScope::Bar => None,
        }
    }

    /// Open the page J opens, over the page shown, the keys going to it.
    pub(crate) fn jump(&mut self) {
        if let Some(address) = self.jump_target() {
            self.open_with_keys(address);
        }
    }

    /// Open the set's page on its Song tab over the page shown.
    pub(crate) fn open_song_settings(&mut self) {
        self.open_set_page_on(labels::MSG_SONG_TAB);
    }

    /// Open the set's page over the page shown; close it where it is the page shown.
    pub(crate) fn open_or_close_set_settings(&mut self) {
        if *self.page_address() == UiPageAddress::SetFile {
            self.trail.close();
        } else {
            self.open_with_keys(UiPageAddress::SetFile);
        }
    }

    /// Open the picker of the set's songs under the song's button, by name in the order of the alphabet whatever
    /// their letters' case, the current one current, and last the row that adds a song.
    pub(crate) fn open_songs_picker(&mut self) {
        let songs = songs_by_name(&self.session.document);
        let current = self.session.document.current_song_name();
        let current = songs.iter().position(|name| name == current);
        let rows = [songs, vec![MSG_WINDOW_ADD_ROW.to_string()]].concat();
        let anchor = UiDropdownAnchor::TopBarButton(UiActionId::SongSettings);
        self.open_picker(UiPicker::of_names(
            UiPickerSubject::Songs,
            UiPickerFrame::Dropdown(anchor),
            rows,
            current,
        ));
    }

    /// Open the picker of what can be exported, in the Export menu's order, as a dialog over the glass with OK and
    /// Cancel under its list.
    pub(crate) fn open_export_picker(&mut self) {
        let titles = exports().into_iter().filter_map(|id| Some(find(id)?.1.title.to_string()));
        let frame = UiPickerFrame::dialog(PageName::EXPORT);
        self.open_picker(UiPicker::of_names(
            UiPickerSubject::Exports,
            frame,
            titles.collect(),
            None,
        ));
    }

    /// Open Help on a tab, over the page whose keys it lists; with any subwindow open, F1 or F3 pressed again, close it
    /// instead.
    pub(crate) fn open_or_close_help(&mut self, tab: UiTabId) {
        if self.has_subwindow() {
            self.go_back();
            return;
        }
        let help = UiHelpDialog::of(self, tab);
        self.subwindow = help.subwindow();
        self.help = Some(help);
    }

    /// Whether a picker stands open as a dialog over the glass.
    pub(crate) fn has_picker_dialog(&self) -> bool {
        self.picker.as_ref().is_some_and(UiPicker::is_dialog)
    }

    /// Choose the row under the open picker's cursor, as ENTER does.
    pub(crate) fn choose_under_picker_cursor(&mut self) {
        let row = self.picker.as_ref().map(|picker| picker.cursor).unwrap_or_default();
        self.choose_in_picker(row);
    }

    /// Open a page, where the set has what it shows, the keys going to it.
    fn open_with_keys(&mut self, address: UiPageAddress) {
        if self.open(address) {
            self.give_keys(UiKeyRegion::Page);
        }
    }

    /// The sidebar's modes, in the order of their icons.
    fn modes(&self) -> Vec<UiModeId> {
        self.sidebar().modes.iter().map(|mode| mode.id).collect()
    }

    /// Show a sidebar's mode, the cursor of its icons on it; the keys stay where they are, but on the group's name of
    /// a mode with groups, which they leave for the filter box below it.
    fn show_mode(&mut self, mode: UiModeId) {
        if let Some(at) = self.modes().iter().position(|shown| *shown == mode) {
            self.sidebar.mode_cursor = at;
        }
        self.sidebar.choose_mode(mode);
        if self.key_region == UiKeyRegion::Group && self.sidebar().group.is_none() {
            self.give_keys(UiKeyRegion::Filter);
        }
    }

    /// Whether a digit chooses a sidebar mode where the keys are: anywhere but in a dialog or a dropdown, in the
    /// filter box, on a field a digit types into, by its kind of control, or in a drawing, such as a pattern's steps.
    pub(crate) fn can_choose_mode_by_digit(&self) -> bool {
        let is_typing = match self.key_region {
            UiKeyRegion::Filter => true,
            UiKeyRegion::Page => self.is_on_typed_field(),
            UiKeyRegion::TopBar
            | UiKeyRegion::Foot
            | UiKeyRegion::PageButtons
            | UiKeyRegion::Modes
            | UiKeyRegion::Group
            | UiKeyRegion::List => false,
        };
        !self.has_subwindow() && !is_typing
    }

    /// Whether the page's cursor is on a field a digit types into, by its kind of control, or in a drawing, such as a
    /// pattern's steps.
    fn is_on_typed_field(&self) -> bool {
        let page = self.describe_page();
        match (&*page, page.cursor_place()) {
            (UiPageDescription::Details(details), Some(UiCursorPlace::Field(name))) => {
                details.field(&name).is_some_and(|field| field.control.is_typed_into())
            }
            (_, Some(UiCursorPlace::Drawing)) => true,
            _ => false,
        }
    }

    /// Whether the keys are on the sidebar's mode icons.
    pub(crate) fn is_on_mode_icons(&self) -> bool {
        self.key_region == UiKeyRegion::Modes && !self.has_subwindow()
    }

    /// Which of the sidebar's mode icons their cursor is on.
    pub(crate) fn mode_cursor(&self) -> usize {
        self.sidebar.mode_cursor
    }

    /// Choose a mode icon by its place in their order: its mode is shown, the keys going to its list (1243).
    pub(crate) fn choose_icon(&mut self, at: usize) {
        if let Some(mode) = self.modes().get(at) {
            self.show_mode(*mode);
            self.give_keys(UiKeyRegion::List);
        }
    }

    /// Show the mode before or after the one shown, by its icons' order, stopping at either end; the first where
    /// none is shown yet.
    pub(crate) fn step_mode(&mut self, by: isize) {
        let modes = self.modes();
        let shown = self.sidebar.mode.and_then(|mode| modes.iter().position(|id| *id == mode));
        let last = modes.len().saturating_sub(1);
        let at = shown.map_or(0, |at| at.saturating_add_signed(by).min(last));
        if let Some(mode) = modes.get(at) {
            self.show_mode(*mode);
        }
    }

    /// Whether the mode icons' cursor is on the last icon of its row, with nothing to its right.
    fn is_at_row_end(&self) -> bool {
        let (at, a_row) = (self.sidebar.mode_cursor, MODES_A_ROW.unsigned_abs());
        (at + 1) % a_row == 0 || at + 1 == self.modes().len()
    }

    /// An arrow on the sidebar's mode keys: Left and Right move their cursor along them, stopping at either end, and
    /// Down goes on to the sidebar's list.
    fn move_mode_cursor(&mut self, key: Key) {
        let count = self.modes().len();
        let at = self.sidebar.mode_cursor;
        let by = match key {
            Key::Left => -1,
            Key::Right => 1,
            Key::Up => -MODES_A_ROW,
            Key::Down => MODES_A_ROW,
            _ => 0,
        };
        match at.checked_add_signed(by).filter(|moved| *moved < count) {
            Some(moved) => self.sidebar.mode_cursor = moved,
            None if key == Key::Down => {
                self.give_keys(UiKeyRegion::List);
                self.enter_sidebar_list();
            }
            None => {}
        }
    }

    /// Open the picker of the groups of the sidebar's list, its cursor on the group shown.
    fn open_group_picker(&mut self) {
        self.open_picker(group_picker(&self.session.document, &self.sidebar));
    }

    /// Open a picker over the page, the only subwindow.
    fn open_picker(&mut self, picker: UiPicker) {
        self.subwindow = picker.subwindow();
        self.picker = Some(picker);
    }

    /// Choose a picker's row, the picker closed: a group of the sidebar's list is shown; a song is loaded, Arrange shown
    /// on it, and the last row adds a song and turns to it; an export is done; a new generator of the kind chosen is
    /// added; a pattern is put in the group chosen, or a new one; choosing a field's value is not built yet, which the
    /// status says.
    fn choose_in_picker(&mut self, row: usize) {
        let Some(picker) = self.picker.take() else {
            return;
        };
        self.go_back();
        match picker.subject {
            UiPickerSubject::SidebarGroup => {
                self.give_keys(UiKeyRegion::List);
                self.sidebar.show_group(row);
            }
            UiPickerSubject::Field(name) => self.choose_for_field(&name, row),
            UiPickerSubject::Songs if row < songs_by_name(&self.session.document).len() => {
                self.load_song(row);
            }
            UiPickerSubject::Songs => self.add_song(),
            UiPickerSubject::Exports => {
                if let Some(export) = exports().get(row) {
                    self.act(*export);
                }
            }
            UiPickerSubject::GeneratorKind => self.add_generator_of_kind(row),
            UiPickerSubject::PatternGroup(pattern) => self.put_in_group(pattern, row),
            UiPickerSubject::Question(question) => self.reply(question, &UiReply::Row(row)),
            UiPickerSubject::ListedGenerator(holder, names) => {
                if let Some(name) = names.get(row) {
                    self.list_generator(&holder, name);
                }
            }
        }
    }

    /// A key in the subwindow open: on Help, the arrows choose its tab; on a picker, Up and Down move its cursor and
    /// ENTER chooses the row under it; nothing in any other.
    fn press_in_subwindow(&mut self, key: Key) {
        if let Some(dialog) = self.step_dialog.as_mut() {
            match dialog.press(&mut self.session.document, key) {
                Some(answer) => self.answer(answer),
                None => self.subwindow = dialog.subwindow(&self.session.document),
            }
            return;
        }
        if let Some(confirmation) = self.confirmation.as_mut() {
            match confirmation.press(key) {
                Some(answer) => self.answer(answer),
                None => self.subwindow = confirmation.subwindow(),
            }
            return;
        }
        if let Some(help) = self.help.as_mut() {
            if help.press(key) {
                self.subwindow = help.subwindow();
            }
            return;
        }
        let Some(picker) = self.picker.as_mut() else {
            return;
        };
        if key == Key::Enter {
            let row = picker.cursor;
            return self.choose_in_picker(row);
        }
        if picker.move_cursor(key) {
            self.subwindow = picker.subwindow();
        }
    }

    /// Open a page over the others, on its first tab (a pattern's on the tab a pattern's page last showed), the cursor on
    /// its first place, where the set has what it shows, or it is the stress table; whether it opened.
    pub(crate) fn open(&mut self, address: UiPageAddress) -> bool {
        let visit = UiPageVisit::of(address.clone());
        let is_shown = address == UiPageAddress::StressTable
            || describe_live_page(&self.session.document, &visit).is_some();
        if is_shown {
            self.trail.open(address);
            self.open_cursor();
        }
        is_shown
    }

    /// The one place an input reaches a page; whether it did anything there.
    fn perform_on_page(&mut self, input: &UiPageInput) -> bool {
        let page = self.describe_page();
        let current = page.cursor_place();
        let visit = self.trail.top_mut();
        let done = match &*page {
            UiPageDescription::Details(details) => perform_on_live(details, visit, input),
            UiPageDescription::Arrange(arrange) => {
                perform_on_arrange(arrange, current.as_ref(), input)
            }
            UiPageDescription::List(_) => UiPageMove::Nothing,
        };
        let is_done = !matches!(done, UiPageMove::Nothing);
        let is_tab_clicked = matches!(input, UiPageInput::Click(UiCursorPlace::Tab(_), _));
        match done {
            UiPageMove::Cursor(place) if is_tab_clicked => {
                visit.cursor = Some(place);
                self.land_in_drawing();
            }
            UiPageMove::Cursor(place) => visit.cursor = Some(place),
            UiPageMove::TabShown => visit.cursor = None,
            UiPageMove::Open(address) => {
                self.open(address);
            }
            UiPageMove::Pick(name, choices) => {
                let place = UiCursorPlace::Field(name.clone());
                visit.cursor = Some(place.clone());
                let table = UiTargetTable::of(self.describe_page().places());
                if let Some(anchor) = table.target(&place) {
                    self.open_picker(UiPicker::of_field(name, anchor, &choices));
                }
            }
            UiPageMove::Act(place, action) => {
                visit.cursor = Some(place);
                self.act(action);
            }
            UiPageMove::NotBuilt(place, title) => {
                visit.cursor = Some(place);
                self.say_not_built(&title);
            }
            UiPageMove::Nothing => {}
            UiPageMove::Edit(name, input) => self.edit_field(name, input),
            UiPageMove::AddRow(place) => {
                visit.cursor = Some(place);
                self.add_on_page();
            }
            UiPageMove::OpenRow(place) => self.open_listed(&place),
            UiPageMove::RemoveRow(place) => self.remove_listed(&place),
        }
        is_done
    }

    /// The place a target of the page stands for.
    fn page_place(&self, target: UiTargetId) -> Option<UiCursorPlace> {
        UiTargetTable::of(self.describe_page().places()).place(target).cloned()
    }

    /// The row of the sidebar's list a target stands for.
    fn sidebar_place(&self, target: UiTargetId) -> Option<UiCursorPlace> {
        UiTargetTable::of(self.sidebar().list.places()).place(target).cloned()
    }
}

impl UiWindow {
    /// The window as the program starts it, on the set named, else a new set, the run's sound sent to the computer's
    /// default output.
    pub fn at_start(path: Option<&std::path::Path>) -> Result<UiWindow, String> {
        let window = UiWindow::on_set(path)?;
        choose_sound_output(None);
        Ok(window)
    }

    /// The window as the program starts it for the speed harness: on the stress table over a new set, silent.
    pub fn on_stress_table() -> Result<UiWindow, String> {
        let mut window = UiWindow::on_set(None)?;
        window.open_with_keys(UiPageAddress::StressTable);
        Ok(window)
    }

    /// The window at Arrange on the set named, else a new set, the note an older file's conversion gives in the info
    /// bar, and FluidSynth found where it is installed. Refused with the set's path where it does not open.
    pub fn on_set(path: Option<&std::path::Path>) -> Result<UiWindow, String> {
        let LoadedDocument { document, note } = open_at_start(path)?;
        let mut session = SetSession::new(document);
        session.find_fluidsynth();
        let mut window = UiWindow::new(session);
        if let Some(text) = note {
            window.notice = UiStatus::new(text);
        }
        Ok(window)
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

impl UiWindow {
    /// Make a song of the set current, by its place among the songs by name: Arrange shows it, and where the set's page
    /// was shown, it stays, on its Song tab.
    pub(crate) fn load_song(&mut self, row: usize) {
        if let Some(name) = songs_by_name(&self.session.document).get(row).cloned() {
            self.turn_to_song(&name);
        }
    }

    /// Show a song made current: every page of the song before closes, Arrange showing it, and where the set's page was
    /// shown, it opens again on its Song tab.
    pub(crate) fn turn_to_song(&mut self, name: &str) {
        let was_on_set_page =
            self.trail.pages_mut().any(|visit| visit.address == UiPageAddress::SetFile);
        self.session.document.select_song(name);
        self.show_arrange();
        if was_on_set_page {
            self.open_song_settings();
        }
    }

    /// What the top bar's stripe tells: what the last input told, else, while the keys are on the sidebar's list, the
    /// columns of the row under its cursor (1035).
    fn status(&self) -> UiStatus {
        let columns = (self.notice.text.is_empty() && self.key_region == UiKeyRegion::List)
            .then(|| row_columns(&self.session.document, &self.sidebar, &self.sidebar()))
            .flatten();
        columns.map_or_else(|| self.notice.clone(), UiStatus::new)
    }

    /// Put the sidebar's cursor on a row, and, while the sidebar browses, show the row's page on the glass at once, in
    /// place of a sidebar's page shown, the keys staying on the list, so that moving along the list browses its items;
    /// the row that adds an item shows nothing. Keys that came into the sidebar from the page only move its cursor, so
    /// that the page worked on stays until a click or ENTER (the user, 2026-12-14).
    fn browse_sidebar(&mut self, place: UiCursorPlace) {
        self.sidebar.cursor = Some(place);
        if !self.sidebar.is_browsing {
            return;
        }
        let Some(row) = self.sidebar_row() else {
            return;
        };
        let shown = &self.trail.top().address;
        if *shown == row {
            return;
        }
        if matches!(shown, UiPageAddress::Item { .. }) {
            self.trail.close();
        }
        self.open(row);
    }

    /// The keys come into the sidebar's list from above it or from the page, where no row is chosen yet: the first row
    /// is chosen, and shown while the sidebar browses.
    fn enter_sidebar_list(&mut self) {
        let list = self.sidebar().list;
        if self.key_region != UiKeyRegion::List || list.cursor.is_some() {
            return;
        }
        if let UiPageMove::Cursor(first) = sidebar_step(&list, Key::Down) {
            self.browse_sidebar(first);
        }
    }

    /// Whether the sidebar's list draws its cursor's row chosen: only where that row's page is the one on the glass,
    /// or the row adds an item, which has no page.
    fn is_sidebar_row_shown(&self) -> bool {
        self.is_on_new_row()
            || self.sidebar_row().is_some_and(|row| row == self.trail.top().address)
    }
}
