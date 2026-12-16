// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! `UiWindow`, the whole of one window, and the three calls a display engine makes of it: what an input does, what
//! the window shows now, and what moves at the screen's rate.

pub mod arrange_clipboard;
pub mod arrange_edits;
pub mod command_context;
mod command_host;
pub mod constants;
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
pub mod own_editor_keys;
pub mod page_lists;
pub mod page_moves;
pub mod pattern_edits;
pub mod pattern_keys;
pub mod pattern_mouse;
pub mod picker;
pub mod playing;
mod prompts;
pub mod roll_keys;
mod saving;
pub mod start_request;
pub mod targets;

#[cfg(test)]
mod arrange_edits_tests;
#[cfg(test)]
mod dragging_tests;
#[cfg(test)]
mod guitar_bar_editor_tests;
#[cfg(test)]
mod kit_keys_tests;
#[cfg(test)]
mod legend_tests;
#[cfg(test)]
mod musician_sections_tests;
#[cfg(test)]
mod offsets_editor_tests;
#[cfg(test)]
mod own_editor_tests;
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

use std::path::PathBuf;
use std::sync::Arc;

use llamatron_core::editing::tab_name::TabName;
use llamatron_document::LoadedDocument;
use llamatron_drawing::pattern::PatternScroll;
use llamatron_model::commands::bars::{
    Bar, LISTEN_BUTTONS, SET_PAGE_BUTTONS, SIDEBAR_FOOT, TOP_BAR, TOP_BAR_ARRANGE, TOP_BAR_ORDER,
    TOP_BAR_SET, TOP_BAR_SONG, TOP_BAR_WIZARD,
};
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::Target;
use llamatron_model::constants::tabs;
use llamatron_model::objects::pattern::step_rows::WRITE_STEP;
use llamatron_model::pages::lists::songs_by_name;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_playback::realtime::backend::choose_sound_output;
use llamatron_session::commands::dispatcher::KeyScope;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::sidebar::SidebarShown;
use llamatron_session::navigation::trail::PageVisit;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::program_start::open_at_start;
use llamatron_session::prompts::Reply;
use llamatron_session::set_session::SetSession;
use llamatron_session::status::StatusMessage;
use llamatron_strings::text::labels::MSG_NO_FILE_CRUMB;
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_ADD_ROW, MSG_WINDOW_SONG_CORNER};

use crate::actions::perform;
use crate::description::boot::{UiBootDescription, BOOT_TIMES, SHUTDOWN_TIMES};
use crate::description::button_bar::{action_button, bar_buttons};
use crate::description::details::UiDetailsDescription;
use crate::description::menu_bar::system_items_taken;
use crate::description::page::UiPageDescription;
use crate::description::sidebar::{UiSidebarDescription, MODES_A_ROW};
use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription};
use crate::description::top_bar::{UiSongButton, UiTopBarDescription};
use crate::description::window::UiWindowDescription;
use crate::keys::key_names::{chord_keys, key_of};
use crate::lights::UiLightReport;
use crate::looks::arrange::{describe_arrange, UiArrangement};
use crate::looks::bespoke::pattern;
use crate::looks::lists::{
    describe_sidebar, group_picker, group_target, mode_of, place_cursors, row_columns,
};
use crate::looks::pages::{describe_live_page, UiShownVisit};
use crate::looks::stress_table::describe_stress_table;
use crate::subwindows::confirmation::{UiAnswer, UiConfirmation, UiConfirmed};
use crate::subwindows::help::UiHelpDialog;
use crate::subwindows::step_dialog::UiStepDialog;
use crate::window::description_cache::UiDescriptionCache;
use crate::window::dragging::{sidebar_origin, UiClickedPlace, UiPress, UiPressOrigin};
use crate::window::engine_request::{UiEngineRequest, UiFileChoice};
use crate::window::glass::{UiGlassColor, UiTypeSize};
use crate::window::input::{
    UiChosenPath, UiClickCount, UiDragPhase, UiDragStep, UiDroppedFile, UiEdgeCrossing,
    UiGlassRoom, UiPointerButton, UiPointerPress, UiRegionClick, UiTextEntry, UiUserInput,
};
use crate::window::live_page::perform_on_live;
use crate::window::opening::terminal_folder;
use crate::window::page_moves::{perform_on_arrange, sidebar_step, UiPageMove};
use crate::window::picker::{UiPicker, UiPickerFrame, UiPickerSubject};
use crate::window::targets::{UiTargetId, UiTargetTable};

/// A step to the sidebar's region above, or below.
const UPWARD: isize = -1;
const DOWNWARD: isize = 1;

/// What reaches a page: a key by its name, a click on a place, a click on a place with the secondary
/// button, or a step of a drag on a place.
pub enum UiPageInput {
    Key(Key),
    Click(Focus, UiClickCount),
    SecondaryClick(Focus),
    Drag(Focus, UiDragStep),
}

/// One window: the session, with where the person is; the room the glass has for a drawing, as the page measured it,
/// the step of the pattern shown that sounded as the window last described it, and how far each pattern's page open
/// has its drawing scrolled, by the page's address; the subwindow open over the page
/// and, while it is a picker, the picker; what the status tells until the next input, what was last described of each
/// region, the boot, until it is described, and whether the box's look is switched off; what the system's chooser was
/// last asked for, the folder Open's chooser starts in where the program has one, what an input asks of the display
/// engine besides its action's own requests, and whether it quits once the set is saved.
pub struct UiWindow {
    session: SetSession,
    room: Option<UiGlassRoom>,
    sounding: Option<usize>,
    pattern_scrolls: Vec<(PageAddress, PatternScroll)>,
    subwindow: UiSubwindowDescription,
    picker: Option<UiPicker>,
    help: Option<UiHelpDialog>,
    confirmation: Option<UiConfirmation>,
    step_dialog: Option<UiStepDialog>,
    described: UiDescribedRegions,
    revision: u64,
    boot: Option<UiBootDescription>,
    is_off: bool,
    choosing: Option<UiFileChoice>,
    open_folder: Option<PathBuf>,
    asked: Vec<UiEngineRequest>,
    is_quitting: bool,
    glass_color: UiGlassColor,
    type_size: UiTypeSize,
    page_cache: UiDescriptionCache<UiShownVisit, UiPageDescription>,
    sidebar_cache: UiDescriptionCache<SidebarShown, UiSidebarDescription>,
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
    status: Option<StatusMessage>,
}

impl UiWindow {
    /// The window on an open set, at Arrange.
    pub fn new(session: SetSession) -> UiWindow {
        UiWindow {
            session,
            room: None,
            sounding: None,
            pattern_scrolls: Vec::new(),
            subwindow: UiSubwindowDescription::Closed,
            picker: None,
            help: None,
            confirmation: None,
            step_dialog: None,
            described: UiDescribedRegions::default(),
            revision: 0,
            boot: Some(UiBootDescription { times: BOOT_TIMES, shutdown: SHUTDOWN_TIMES }),
            is_off: false,
            choosing: None,
            open_folder: None,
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
        // A pattern's page closed forgets its scroll, so that it opens again scrolled as a page newly opened.
        let trail = self.session.navigation.trail();
        self.pattern_scrolls.retain(|(page, _)| trail.pages().any(|open| open.address == *page));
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
            self.session.clear_status();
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
            UiUserInput::Region(_) if self.has_subwindow() => self.escape(),
            UiUserInput::Region(UiRegionClick { region }) if region.is_in_sidebar() => {
                self.session.navigation.click_sidebar(region);
            }
            UiUserInput::Region(UiRegionClick { region }) => {
                self.session.navigation.give_keys(region);
            }
            UiUserInput::Drag(step) => self.drag(&step),
            UiUserInput::Text(entry) => self.type_into(entry),
            UiUserInput::Dropped(UiDroppedFile { path }) => self.open_set_file(path),
            UiUserInput::Chosen(UiChosenPath { path }) => self.take_chosen(path),
            UiUserInput::Room(room) => self.room = Some(room),
            UiUserInput::Closing => self.quit(),
        }
    }

    /// What the window shows now, region by region; a region the same as when last described is left out, and the
    /// boot is described once, in the first.
    pub fn description(&mut self) -> UiWindowDescription {
        self.revision += 1;
        let pattern = self.page_address().pattern_name();
        let session = &self.session;
        self.sounding =
            pattern.and_then(|pattern| session.playback.playing_step(&session.document, pattern));
        self.lay_out_roll();
        let mut page = UiPageDescription::clone(&self.describe_page());
        match &mut page {
            UiPageDescription::Details(details) => {
                details.buttons = bar_buttons(&self.dispatcher(), &self.page_bars());
                details.button_cursor = (self.session.navigation.region()
                    == KeyRegion::PageButtons)
                    .then(|| self.bar_action(KeyRegion::PageButtons))
                    .flatten();
                details.legend = self.pattern_legend();
            }
            UiPageDescription::Arrange(arrange) => {
                arrange.song_settings = action_button(&self.dispatcher(), Command::SongSettings);
                arrange.title = Some(MSG_WINDOW_SONG_CORNER.to_string());
                arrange.play_hint = Some(ActionTitle::PLAY.to_string());
                arrange.is_carrying = self.is_carrying();
            }
            UiPageDescription::List(_) => {}
        }
        // One cursor in the whole window, where the keys are: the page's and the sidebar list's show only while the
        // keys are in their region, and under a subwindow what it opened from still shows its cursor; a drag from the
        // sidebar shows where it would land on the page.
        if self.session.navigation.region() != KeyRegion::Page && !self.is_carrying() {
            page.set_cursor(None);
        }
        let sidebar = self.described_sidebar();
        let top_bar = self.top_bar();
        let status = self.status();
        let taken = system_items_taken(&self.dispatcher());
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
        sidebar.buttons = bar_buttons(&self.dispatcher(), &[SIDEBAR_FOOT]);
        let region = self.session.navigation.region();
        sidebar.keys_in = region.is_in_sidebar().then_some(region);
        sidebar.foot_cursor =
            (region == KeyRegion::Foot).then(|| self.bar_action(KeyRegion::Foot)).flatten();
        sidebar.list.chosen = sidebar.list.cursor.filter(|_| self.is_sidebar_row_shown());
        sidebar.list.cursor = sidebar.list.cursor.filter(|_| region == KeyRegion::List);
        sidebar
    }

    /// The tab of a pattern's page shown; none on any other page.
    pub(crate) fn pattern_tab(&self) -> Option<TabName> {
        pattern::shown_tab(&self.session.document, self.session.navigation.trail().top())
    }

    /// The pattern shown and how; none on any other page.
    pub(crate) fn shown_pattern(&self) -> Option<pattern::UiShownPattern> {
        pattern::shown_pattern(&self.session.document, self.session.navigation.trail().top())
    }

    /// The top bar as it shows now, with the buttons where the person is, the keys' cursor on one
    /// of them while the keys are on the bar.
    fn top_bar(&self) -> UiTopBarDescription {
        let dispatcher = self.dispatcher();
        let song_parts = bar_buttons(&dispatcher, &[TOP_BAR_SONG]);
        let song = UiSongButton {
            name: self.session.document.current_song_name().to_string(),
            settings: song_parts.first().cloned(),
            songs: song_parts.last().cloned(),
        };
        UiTopBarDescription {
            is_off: self.is_off,
            arrange_buttons: bar_buttons(&dispatcher, &[TOP_BAR_ARRANGE]),
            set_name: self.set_name(),
            is_set_unsaved: self.session.document.is_dirty(),
            set_buttons: bar_buttons(&dispatcher, &[TOP_BAR_SET]),
            song,
            wizard_buttons: bar_buttons(&dispatcher, &[TOP_BAR_WIZARD]),
            buttons: bar_buttons(&dispatcher, &[TOP_BAR]),
            clock_text: self.arrangement().length_text.clone(),
            cursor: (self.session.navigation.region() == KeyRegion::TopBar)
                .then(|| self.top_bar_action())
                .flatten(),
            glass_color: self.glass_color,
            type_size_percent: self.type_size.percent(),
        }
    }

    /// Every button of the top bar, from its left.
    fn top_bar_actions(&self) -> Vec<Command> {
        let buttons = bar_buttons(&self.dispatcher(), &TOP_BAR_ORDER);
        buttons.into_iter().map(|button| button.action).collect()
    }

    /// The action of the top bar's button the keys' cursor is on, the last where fewer buttons show than when it was
    /// put there.
    fn top_bar_action(&self) -> Option<Command> {
        self.bar_action(KeyRegion::TopBar)
    }

    /// The bars of the page's own buttons under its tab box: Save and Save As on the set's page's Set tab, then Listen
    /// and Stop where the page has something of its own to listen to.
    fn page_bars(&self) -> Vec<Bar> {
        let listens = self.session.is_listened_to().then_some(LISTEN_BUTTONS);
        let saves = self.is_on_set_tab().then_some(SET_PAGE_BUTTONS);
        saves.into_iter().chain(listens).collect()
    }

    /// Every button of a bar of buttons the keys reach, from its left: the top bar's, the sidebar's foot's or the
    /// page's own; none in any other region.
    fn bar_actions(&self, region: KeyRegion) -> Vec<Command> {
        let buttons = match region {
            KeyRegion::TopBar => return self.top_bar_actions(),
            KeyRegion::Foot => bar_buttons(&self.dispatcher(), &[SIDEBAR_FOOT]),
            KeyRegion::PageButtons => bar_buttons(&self.dispatcher(), &self.page_bars()),
            _ => Vec::new(),
        };
        buttons.into_iter().map(|button| button.action).collect()
    }

    /// The action of a bar's button the keys' cursor is on, the last where fewer buttons show than when it was put
    /// there.
    fn bar_action(&self, region: KeyRegion) -> Option<Command> {
        let actions = self.bar_actions(region);
        let cursor = self.session.navigation.bar_cursor(region);
        actions.get(cursor.min(actions.len().saturating_sub(1))).copied()
    }

    /// A key on a bar of buttons, the top bar, the sidebar's foot or the page's own: Left and Right move the cursor
    /// along its buttons, stopping at either end, but Left from the top bar's first going on to the sidebar's mode keys
    /// before it, at their last, and Right from the foot's last on to the page; Down from the top bar gives the keys to
    /// the page under it, Up from the foot back to the sidebar's list and Up from the page's buttons back to the page;
    /// ENTER presses the button under the cursor, as a click does.
    fn press_on_bar(&mut self, key: Key) {
        let region = self.session.navigation.region();
        let last = self.bar_actions(region).len().saturating_sub(1);
        let navigation = &mut self.session.navigation;
        let at = navigation.bar_cursor(region).min(last);
        let is_top_bar = region == KeyRegion::TopBar;
        let is_foot = region == KeyRegion::Foot;
        match key {
            Key::Left if at == 0 && is_top_bar => {
                let last_mode = self.modes().len().saturating_sub(1);
                self.session.navigation.sidebar_mut().mode_cursor = last_mode;
                self.session.navigation.give_keys(KeyRegion::Modes);
            }
            Key::Left => navigation.set_bar_cursor(region, at.saturating_sub(1)),
            Key::Right if at < last => navigation.set_bar_cursor(region, at + 1),
            Key::Right if is_foot => self.session.navigation.give_keys(KeyRegion::Page),
            Key::Up if is_foot => self.session.navigation.give_keys(KeyRegion::List),
            Key::Up if !is_top_bar => self.session.navigation.give_keys(KeyRegion::Page),
            Key::Down if is_top_bar => self.session.navigation.give_keys(KeyRegion::Page),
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
        let shown = self.shown_visit();
        if shown.visit.address == PageAddress::StressTable {
            return Arc::new(self.build_page(&shown));
        }
        let revision = self.session.document.revision();
        self.page_cache.description(revision, &shown, || self.build_page(&shown))
    }

    /// The page on top as the window shows it, in the room the glass has, with the step sounding and its pattern's
    /// drawing scrolled.
    fn shown_visit(&self) -> UiShownVisit {
        let visit = self.session.navigation.trail().top().clone();
        UiShownVisit {
            visit,
            room: self.room,
            sounding: self.sounding,
            scroll: self.pattern_scroll(),
        }
    }

    /// Arrange and the song's length, worked out again only once the set changes.
    fn arrangement(&self) -> Arc<UiArrangement> {
        let revision = self.session.document.revision();
        self.arrangement_cache
            .description(revision, &(), || describe_arrange(&self.session.document))
    }

    /// The page shown, described now.
    fn build_page(&self, shown: &UiShownVisit) -> UiPageDescription {
        let visit = &shown.visit;
        if let Some(mut live) = describe_live_page(&self.session.document, shown) {
            if let Some(place) = visit.cursor.as_ref() {
                live.cursor = UiTargetTable::of(live.places()).target(place);
            }
            return UiPageDescription::Details(Box::new(live));
        }
        let mut page = match visit.address {
            PageAddress::StressTable => {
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
    pub(crate) fn page_address(&self) -> &PageAddress {
        &self.session.navigation.trail().top().address
    }

    /// The sidebar as it shows now, filtered, its cursors on its row and its mode icon; its foot's buttons are the
    /// description's. Its rows are built again only once the set, the mode, the group or the filter changes.
    pub(crate) fn sidebar(&self) -> UiSidebarDescription {
        let state = self.session.navigation.sidebar();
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
        let is_shown = pattern::show_next_tab(
            &self.session.document,
            self.session.navigation.trail_mut().top_mut(),
        );
        if is_shown {
            self.open_cursor();
        }
        is_shown
    }

    /// The cursor put where the page shown opens, in a pattern's drawing where it opens on one.
    fn open_cursor(&mut self) {
        self.session.navigation.trail_mut().top_mut().cursor = self.opening_place();
        self.land_in_drawing();
    }

    /// Where the cursor stands as the page shown opens: on its tab or its first field; else where its description puts
    /// it; else on its first section that opens and closes.
    fn opening_place(&self) -> Option<Focus> {
        let page = self.describe_page();
        let places = page.places().into_iter().map(|(_, place)| place);
        let mut sections = places.filter(|place| matches!(place, Focus::Section(_)));
        page.first_place().or_else(|| page.cursor_place()).or_else(|| sections.next())
    }

    /// Open or close the section of the page shown that the cursor is on; false where it is on none.
    pub(crate) fn open_or_close_section(&mut self) -> bool {
        let Some(Focus::Section(section)) = self.describe_page().cursor_place() else {
            return false;
        };
        pattern::open_or_close_section(
            &self.session.document,
            self.session.navigation.trail_mut().top_mut(),
            section,
        )
    }

    /// The sidebar's regions from its top: its mode icons, its group's name where its mode has groups, its filter box
    /// and its list.
    fn sidebar_regions(&self) -> Vec<KeyRegion> {
        let has_group = self.sidebar().group.is_some();
        let regions = [KeyRegion::Modes, KeyRegion::Group, KeyRegion::Filter, KeyRegion::List];
        regions.into_iter().filter(|region| has_group || *region != KeyRegion::Group).collect()
    }

    /// Give the keys to the sidebar's region above or below the one they are in, where there is one.
    fn step_sidebar_region(&mut self, by: isize) {
        let regions = self.sidebar_regions();
        let at = regions.iter().position(|region| *region == self.session.navigation.region());
        let stepped = at.and_then(|at| at.checked_add_signed(by)).and_then(|at| regions.get(at));
        if let Some(region) = stepped.copied() {
            self.session.navigation.give_keys(region);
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
        self.has_subwindow() || *self.page_address() != PageAddress::Arrange
    }

    /// Close the topmost thing, one layer at a time: a subwindow, then the page on top, never Arrange.
    pub(crate) fn go_back(&mut self) {
        if let Some(dialog) = self.step_dialog.as_mut() {
            if dialog.close_flyout(&mut self.session) {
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
            self.session.navigation.close_page();
        }
    }

    /// ESC or Cancel: the topmost thing closed, as going back closes it; where it showed the prompt the session waits on,
    /// the prompt is refused, so that nothing waits on it.
    pub(crate) fn escape(&mut self) {
        let is_prompt =
            self.picker.as_ref().is_some_and(|picker| picker.subject == UiPickerSubject::Prompt)
                || self
                    .confirmation
                    .as_ref()
                    .is_some_and(|shown| *shown.confirmed() == UiConfirmed::Prompt);
        if is_prompt {
            self.session.close_prompt();
        }
        self.go_back();
    }

    /// Close every page over Arrange.
    pub(crate) fn show_arrange(&mut self) {
        self.session.navigation.show_arrange();
    }

    /// A key: the action it does here, where one takes it; else, unless a subwindow is open, the sidebar's, a bar's or
    /// the page's own move, Up where the page's cursor has nothing above it giving the keys to the top bar and Down
    /// where it has nothing below it to the page's own buttons, where it has any, Down off the end of the sidebar's list
    /// to its foot's buttons;
    /// and, pressed fresh, Left where the page's cursor has nothing to its left giving the keys back to the sidebar
    /// where they were, Right where the sidebar's has nothing to its right giving them to the page (1454 A).
    fn press(&mut self, key: Key, crossing: UiEdgeCrossing) {
        if let Some(command) = self.dispatcher().command_for(key) {
            return perform(self, command, Some(key));
        }
        match self.key_scope() {
            KeyScope::Dialog => self.press_in_subwindow(key),
            KeyScope::Bar => self.press_on_bar(key),
            KeyScope::AboveList => self.press_above_list(key, crossing),
            KeyScope::SidebarList if key == Key::Enter => self.open_sidebar_row(),
            KeyScope::SidebarList => match sidebar_step(&self.sidebar().list, key) {
                UiPageMove::Cursor(place) => self.browse_sidebar(place),
                _ if key == Key::Up => self.step_sidebar_region(UPWARD),
                _ if key == Key::Down && !self.bar_actions(KeyRegion::Foot).is_empty() => {
                    self.session.navigation.give_keys(KeyRegion::Foot);
                }
                _ if key == Key::Right && crossing == UiEdgeCrossing::Crosses => {
                    self.session.navigation.give_keys(KeyRegion::Page);
                }
                _ => {}
            },
            KeyScope::Page => {
                let is_moved = self.press_on_pattern(key)
                    || self.press_on_own_editor(key)
                    || self.perform_on_page(&UiPageInput::Key(key));
                match key {
                    Key::Up if !is_moved => self.session.navigation.give_keys(KeyRegion::TopBar),
                    Key::Down
                        if !is_moved && !self.bar_actions(KeyRegion::PageButtons).is_empty() =>
                    {
                        self.session.navigation.set_bar_cursor(KeyRegion::PageButtons, 0);
                        self.session.navigation.give_keys(KeyRegion::PageButtons);
                    }
                    Key::Left if !is_moved && crossing == UiEdgeCrossing::Crosses => {
                        // A list whose mode was just chosen has no row chosen yet: its first is, so that the keys
                        // land on a row, the page worked on staying.
                        self.session.navigation.give_keys(self.session.navigation.sidebar_return());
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
        match (self.session.navigation.region(), key) {
            (KeyRegion::Modes, Key::Right) if self.is_at_row_end() => {
                self.session.navigation.set_bar_cursor(KeyRegion::TopBar, 0);
                self.session.navigation.give_keys(KeyRegion::TopBar);
            }
            (KeyRegion::Group, Key::Right) if crosses => {
                self.session.navigation.give_keys(KeyRegion::Page);
            }
            (KeyRegion::Modes, _) => self.move_mode_cursor(key),
            (KeyRegion::Group, Key::Enter) => self.open_group_picker(),
            (_, Key::Up) => self.step_sidebar_region(UPWARD),
            (_, Key::Down) => {
                self.step_sidebar_region(DOWNWARD);
                self.enter_sidebar_list();
            }
            _ => {}
        }
    }

    /// An action chosen from the menu bar or pressed as a button, done where it acts, as its key does: an active one,
    /// such as Play while playing, turned off (2713 A).
    fn act(&mut self, id: Command) {
        if self.can_act(id) {
            perform(self, id, None);
        }
    }

    /// A click while a dialog is open goes to the dialog (`click_in_dialog`). A click with the main button: while a
    /// picker is open, on one of its rows it chooses that row, anywhere else it
    /// closes the picker and does nothing more; on a mode of the sidebar it shows that mode, the keys going to the icons there; on the group's name
    /// it opens the picker of groups, the keys going there; on the sidebar's list it moves the sidebar's cursor,
    /// showing the row's page as Up and Down there do, a double-click doing what ENTER does, and sends keys there; on the page it reaches the
    /// page, and sends keys there, as the arrows had moved the cursor to what was clicked. On a cell of a pattern's
    /// drawing either button does what the session says a press there does; on a place of the page the secondary
    /// button does what the page says (`press_page_with_secondary`), and anywhere else nothing.
    fn point(&mut self, press: &UiPointerPress) {
        if self.is_second_click_let_be(press) {
            return;
        }
        let is_main = press.button == UiPointerButton::Main;
        if self.picker.is_none() && self.has_subwindow() {
            if is_main {
                self.click_in_dialog(press);
            }
            return;
        }
        if self.picker.is_none()
            && (self.click_on_pattern(press) || self.click_on_own_editor(press))
        {
            self.session.navigation.give_keys(KeyRegion::Page);
            return;
        }
        if !is_main {
            self.press_page_with_secondary(press.target);
            return;
        }
        if let Some(picker) = &self.picker {
            match picker.row_of(press.target) {
                Some(row) => self.choose_in_picker(row),
                None => self.go_back(),
            }
        } else if let Some(mode) = mode_of(press.target) {
            self.session.navigation.give_keys(KeyRegion::Modes);
            self.show_mode(mode);
        } else if press.target == group_target() {
            self.session.navigation.click_sidebar(KeyRegion::Group);
            self.open_group_picker();
        } else if let Some(place) = self.sidebar_place(press.target) {
            self.press_sidebar_row(place, press.clicks);
        } else if let Some(place) = self.play_button_place(press.target) {
            self.session.navigation.give_keys(KeyRegion::Page);
            self.press_play_button(place);
        } else if let Some(place) = self.page_place(press.target) {
            self.session.navigation.give_keys(KeyRegion::Page);
            if press.clicks == UiClickCount::Single {
                self.begin_press(UiPressOrigin::Page(place.clone()));
            }
            self.perform_on_page(&UiPageInput::Click(place, press.clicks));
        }
    }

    /// A click with the main button while a dialog is open: on what the dialog takes, its drawing or its tabs, it acts
    /// there; anywhere else it closes the dialog as ESC does, as a click on the glass round it does (2559).
    fn click_in_dialog(&mut self, press: &UiPointerPress) {
        let is_taken = if let Some(dialog) = self.step_dialog.as_mut() {
            let is_taken = dialog.click(&mut self.session, press);
            self.subwindow = dialog.subwindow(&self.session.document);
            is_taken
        } else if let Some(help) = self.help.as_mut() {
            let is_taken = help.click(press.target);
            self.subwindow = help.subwindow();
            is_taken
        } else {
            false
        };
        if !is_taken {
            self.escape();
        }
    }

    /// A press of the secondary button on a target: on a place of the page, nothing open over it, the page does what
    /// it does with such a click, the keys going there where it did anything (2550 B: on a field, what Bksp does).
    fn press_page_with_secondary(&mut self, target: UiTargetId) {
        if self.picker.is_some() {
            return;
        }
        let Some(place) = self.page_place(target) else {
            return;
        };
        if self.perform_on_page(&UiPageInput::SecondaryClick(place)) {
            self.session.navigation.give_keys(KeyRegion::Page);
        }
    }

    /// A press on a row of the sidebar's list: its cursor goes there, and the row's page shows once the press is let
    /// go unmoved, so that a drag from the row leaves the page as it is; two clicks open the row's page, and on the row
    /// that adds an item, add one.
    fn press_sidebar_row(&mut self, place: Focus, clicks: UiClickCount) {
        self.session.navigation.click_sidebar(KeyRegion::List);
        self.session.navigation.sidebar_mut().cursor = Some(place.clone());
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
            self.session.navigation.sidebar_mut().filter = entry.text;
        } else if let Some(confirmation) = self.confirmation.as_mut() {
            if confirmation.type_into(entry.target, entry.text) {
                self.subwindow = confirmation.subwindow();
            }
        }
    }

    /// Whether the page shown is the set's page on a tab of a name, its Set tab where it names none.
    fn is_on_set_page_tab(&self, name: TabName) -> bool {
        let visit = self.session.navigation.trail().top();
        visit.address == PageAddress::SetFile && visit.tab.unwrap_or(tabs::SET) == name
    }

    /// Whether the page shown is the set's page on its Set tab, under which Save and Save As stand.
    pub(crate) fn is_on_set_tab(&self) -> bool {
        self.is_on_set_page_tab(tabs::SET)
    }

    /// Whether the page shown is the set's page on its Song tab, which shows the current song.
    pub(crate) fn is_on_song_tab(&self) -> bool {
        self.is_on_set_page_tab(tabs::SONG)
    }

    /// Open the set's page on a tab of a name over the page shown, the keys going to it.
    fn open_set_page_on(&mut self, name: TabName) {
        if *self.page_address() != PageAddress::SetFile {
            self.open_with_keys(PageAddress::SetFile);
        }
        self.session.navigation.trail_mut().top_mut().tab = Some(name);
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

    /// Answer the dialog open, which closes: a pattern's step dialog makes its edit; on a confirmation YES answers the
    /// prompt the session waits on, or stores the value typed in a field's box.
    pub(crate) fn answer(&mut self, answer: UiAnswer) {
        if let Some(dialog) = self.step_dialog.take() {
            self.subwindow = UiSubwindowDescription::Closed;
            if let Some(write) = dialog.answer(&mut self.session, answer) {
                self.run_on_cell(&WRITE_STEP, Target::Step(write));
            }
            return;
        }
        let Some(confirmation) = self.confirmation.take() else {
            return;
        };
        self.go_back();
        if answer == UiAnswer::No {
            if *confirmation.confirmed() == UiConfirmed::Prompt {
                self.session.close_prompt();
            }
            return;
        }
        match confirmation.confirmed() {
            UiConfirmed::Prompt => self.answer_prompt(Reply::Yes(confirmation.text())),
            UiConfirmed::Field(field) => self.type_into_field(field, confirmation.text()),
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
    fn sidebar_row(&self) -> Option<PageAddress> {
        if self.is_on_new_row() {
            return None;
        }
        let sidebar = self.sidebar();
        let mode = sidebar.modes.iter().find(|mode| mode.is_chosen).map(|mode| mode.id)?;
        let Some(Focus::Row(name)) = sidebar.list.cursor_place() else {
            return None;
        };
        Some(PageAddress::Item { mode, name })
    }

    /// The page J opens from what the cursor is on where the keys are: the sidebar's row's, or a clip's pattern; none
    /// where the cursor is on nothing with a page.
    pub(crate) fn jump_target(&self) -> Option<PageAddress> {
        match self.key_scope() {
            KeyScope::SidebarList => self.sidebar_row(),
            KeyScope::Page => {
                let cursor = self.describe_page().cursor_place();
                self.page_address().jump_target(self.session.document.song(), cursor.as_ref())
            }
            KeyScope::Dialog | KeyScope::AboveList | KeyScope::Bar => None,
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
        self.open_set_page_on(tabs::SONG);
    }

    /// Open the set's page over the page shown; close it where it is the page shown.
    pub(crate) fn open_or_close_set_settings(&mut self) {
        if *self.page_address() == PageAddress::SetFile {
            self.session.navigation.close_page();
        } else {
            self.open_with_keys(PageAddress::SetFile);
        }
    }

    /// Open the picker of the set's songs under the song's button, by name in the order of the alphabet whatever
    /// their letters' case, the current one current, and last the row that adds a song.
    pub(crate) fn open_songs_picker(&mut self) {
        let songs = songs_by_name(self.session.document.setlist());
        let current = self.session.document.current_song_name();
        let current = songs.iter().position(|name| name == current);
        let rows = [songs, vec![MSG_WINDOW_ADD_ROW.to_string()]].concat();
        let anchor = UiDropdownAnchor::TopBarButton(Command::SongSettings);
        self.open_picker(UiPicker::of_names(
            UiPickerSubject::Songs,
            UiPickerFrame::Dropdown(anchor),
            rows,
            current,
        ));
    }

    /// Open Help on a tab, over the page whose keys it lists; with any subwindow open, F1 or F3 pressed again, close it
    /// instead.
    pub(crate) fn open_or_close_help(&mut self, tab: TabName) {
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
    fn open_with_keys(&mut self, address: PageAddress) {
        if self.open(address) {
            self.session.navigation.give_keys(KeyRegion::Page);
        }
    }

    /// The sidebar's modes, in the order of their icons.
    fn modes(&self) -> Vec<SidebarMode> {
        self.sidebar().modes.iter().map(|mode| mode.id).collect()
    }

    /// Show a sidebar's mode, the cursor of its icons on it; the keys stay where they are, but on the group's name of
    /// a mode with groups, which they leave for the filter box below it.
    fn show_mode(&mut self, mode: SidebarMode) {
        if let Some(at) = self.modes().iter().position(|shown| *shown == mode) {
            self.session.navigation.sidebar_mut().mode_cursor = at;
        }
        self.session.navigation.sidebar_mut().choose_mode(mode);
        if self.session.navigation.region() == KeyRegion::Group && self.sidebar().group.is_none() {
            self.session.navigation.give_keys(KeyRegion::Filter);
        }
    }

    /// Whether a digit chooses a sidebar mode where the keys are: anywhere but in a dialog or a dropdown, in the
    /// filter box, on a field a digit types into, by its kind of control, or in a drawing, such as a pattern's steps.
    pub(crate) fn can_choose_mode_by_digit(&self) -> bool {
        let is_typing = match self.session.navigation.region() {
            KeyRegion::Filter => true,
            KeyRegion::Page => self.is_on_typed_field(),
            KeyRegion::TopBar
            | KeyRegion::Foot
            | KeyRegion::PageButtons
            | KeyRegion::Modes
            | KeyRegion::Group
            | KeyRegion::List => false,
        };
        !self.has_subwindow() && !is_typing
    }

    /// Whether the page's cursor is on a field a digit types into, by its kind of control, or in a drawing, such as a
    /// pattern's steps.
    fn is_on_typed_field(&self) -> bool {
        let page = self.describe_page();
        match (&*page, page.cursor_place()) {
            (UiPageDescription::Details(details), Some(Focus::Field(name))) => {
                details.field(&name).is_some_and(|field| field.control.is_typed_into())
            }
            (_, Some(Focus::GridCell)) => true,
            _ => false,
        }
    }

    /// Whether the keys are on the sidebar's mode icons.
    pub(crate) fn is_on_mode_icons(&self) -> bool {
        self.session.navigation.region() == KeyRegion::Modes && !self.has_subwindow()
    }

    /// Which of the sidebar's mode icons their cursor is on.
    pub(crate) fn mode_cursor(&self) -> usize {
        self.session.navigation.sidebar().mode_cursor
    }

    /// Choose a mode icon by its place in their order: its mode is shown, the keys going to its list (1243).
    pub(crate) fn choose_icon(&mut self, at: usize) {
        if let Some(mode) = self.modes().get(at) {
            self.choose_mode(*mode);
        }
    }

    /// Choose a mode: it is shown, the keys going to its list (1243).
    pub(crate) fn choose_mode(&mut self, mode: SidebarMode) {
        self.show_mode(mode);
        self.session.navigation.give_keys(KeyRegion::List);
    }

    /// Show the mode before or after the one shown, by its icons' order, stopping at either end; the first where
    /// none is shown yet.
    pub(crate) fn step_mode(&mut self, by: isize) {
        let modes = self.modes();
        let shown = self
            .session
            .navigation
            .sidebar()
            .mode
            .and_then(|mode| modes.iter().position(|id| *id == mode));
        let last = modes.len().saturating_sub(1);
        let at = shown.map_or(0, |at| at.saturating_add_signed(by).min(last));
        if let Some(mode) = modes.get(at) {
            self.show_mode(*mode);
        }
    }

    /// Whether the mode icons' cursor is on the last icon of its row, with nothing to its right.
    fn is_at_row_end(&self) -> bool {
        let (at, a_row) =
            (self.session.navigation.sidebar().mode_cursor, MODES_A_ROW.unsigned_abs());
        (at + 1) % a_row == 0 || at + 1 == self.modes().len()
    }

    /// An arrow on the sidebar's mode keys: Left and Right move their cursor along them, stopping at either end, and
    /// Down goes on to the sidebar's list.
    fn move_mode_cursor(&mut self, key: Key) {
        let count = self.modes().len();
        let at = self.session.navigation.sidebar().mode_cursor;
        let by = match key {
            Key::Left => -1,
            Key::Right => 1,
            Key::Up => -MODES_A_ROW,
            Key::Down => MODES_A_ROW,
            _ => 0,
        };
        match at.checked_add_signed(by).filter(|moved| *moved < count) {
            Some(moved) => self.session.navigation.sidebar_mut().mode_cursor = moved,
            None if key == Key::Down => {
                self.session.navigation.give_keys(KeyRegion::List);
                self.enter_sidebar_list();
            }
            None => {}
        }
    }

    /// Open the picker of the groups of the sidebar's list, its cursor on the group shown.
    fn open_group_picker(&mut self) {
        self.open_picker(group_picker(&self.session.document, self.session.navigation.sidebar()));
    }

    /// Open a picker over the page, the only subwindow.
    fn open_picker(&mut self, picker: UiPicker) {
        self.subwindow = picker.subwindow();
        self.picker = Some(picker);
    }

    /// Choose a picker's row, the picker closed: a group of the sidebar's list is shown; a song is loaded, Arrange shown
    /// on it, and the last row adds a song and turns to it; an operation's prompt is answered; a field's value is chosen; a generator is listed.
    fn choose_in_picker(&mut self, row: usize) {
        let Some(picker) = self.picker.take() else {
            return;
        };
        self.go_back();
        match picker.subject {
            UiPickerSubject::SidebarGroup => {
                self.session.navigation.give_keys(KeyRegion::List);
                self.session.navigation.sidebar_mut().show_group(row);
            }
            UiPickerSubject::Field(name) => self.choose_for_field(&name, row),
            UiPickerSubject::Songs
                if row < songs_by_name(self.session.document.setlist()).len() =>
            {
                self.load_song(row);
            }
            UiPickerSubject::Songs => self.add_song(),
            UiPickerSubject::Prompt => self.choose_in_prompt(row),
        }
    }

    /// A key in the subwindow open: on Help, the arrows choose its tab; on a picker, Up and Down move its cursor and
    /// ENTER chooses the row under it; nothing in any other.
    fn press_in_subwindow(&mut self, key: Key) {
        if let Some(dialog) = self.step_dialog.as_mut() {
            match dialog.press(&mut self.session, key) {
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
    pub(crate) fn open(&mut self, address: PageAddress) -> bool {
        let shown = UiShownVisit::from_visit(PageVisit::from_address(address.clone()));
        let is_shown = address == PageAddress::StressTable
            || describe_live_page(&self.session.document, &shown).is_some();
        if is_shown {
            self.session.navigation.open(address);
            self.open_cursor();
        }
        is_shown
    }

    /// The one place an input reaches a page; whether it did anything there.
    fn perform_on_page(&mut self, input: &UiPageInput) -> bool {
        let page = self.describe_page();
        let current = page.cursor_place();
        let visit = self.session.navigation.trail_mut().top_mut();
        let done = match &*page {
            UiPageDescription::Details(details) => perform_on_live(details, visit, input),
            UiPageDescription::Arrange(arrange) => {
                perform_on_arrange(arrange, current.as_ref(), input)
            }
            UiPageDescription::List(_) => UiPageMove::Nothing,
        };
        let is_done = !matches!(done, UiPageMove::Nothing);
        let is_tab_clicked = matches!(input, UiPageInput::Click(Focus::Tab(_), _));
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
                let place = Focus::Field(name.clone());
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
                self.session.tell_not_built(&title);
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
    fn page_place(&self, target: UiTargetId) -> Option<Focus> {
        UiTargetTable::of(self.describe_page().places()).place(target).cloned()
    }

    /// The row of the sidebar's list a target stands for.
    fn sidebar_place(&self, target: UiTargetId) -> Option<Focus> {
        UiTargetTable::of(self.sidebar().list.places()).place(target).cloned()
    }
}

impl UiWindow {
    /// The window as the program starts it, on the set named, else a new set, the run's sound sent to the computer's
    /// default output, and Open's chooser starting in the folder the program was started in from a terminal.
    pub fn at_start(path: Option<&std::path::Path>) -> Result<UiWindow, String> {
        let mut window = UiWindow::on_set(path)?;
        window.open_folder = terminal_folder();
        choose_sound_output(None);
        Ok(window)
    }

    /// The window as the program starts it for the speed harness: on the stress table over a new set, silent.
    pub fn on_stress_table() -> Result<UiWindow, String> {
        let mut window = UiWindow::on_set(None)?;
        window.open_with_keys(PageAddress::StressTable);
        Ok(window)
    }

    /// The window at Arrange on the set named, else a new set, the note an older file's conversion gives in the info
    /// bar. Refused with the set's path where it does not open.
    pub fn on_set(path: Option<&std::path::Path>) -> Result<UiWindow, String> {
        let LoadedDocument { document, note } = open_at_start(path)?;
        let mut window = UiWindow::new(SetSession::new(document));
        if let Some(text) = note {
            window.session.tell(text);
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
        if let Some(name) = songs_by_name(self.session.document.setlist()).get(row).cloned() {
            self.turn_to_song(&name);
        }
    }

    /// Make a song current and show it.
    pub(crate) fn turn_to_song(&mut self, name: &str) {
        self.session.document.select_song(name);
        self.show_arrange_of_song();
    }

    /// Show the current song: every page of the song before closes, Arrange showing it, and where the set's page was
    /// shown, it opens again on its Song tab.
    pub(in crate::window) fn show_arrange_of_song(&mut self) {
        let was_on_set_page = self.session.navigation.is_open(&PageAddress::SetFile);
        self.show_arrange();
        if was_on_set_page {
            self.open_song_settings();
        }
    }

    /// What the top bar's stripe tells: what the last input told, else, while the keys are on the sidebar's list, the
    /// columns of the row under its cursor (1035).
    fn status(&self) -> StatusMessage {
        let columns = (self.session.status().text.is_empty()
            && self.session.navigation.region() == KeyRegion::List)
            .then(|| {
                row_columns(
                    &self.session.document,
                    self.session.navigation.sidebar(),
                    &self.sidebar(),
                )
            })
            .flatten();
        columns.map_or_else(|| self.session.status().clone(), StatusMessage::new)
    }

    /// Put the sidebar's cursor on a row, and, while the sidebar browses, show the row's page on the glass at once, in
    /// place of a sidebar's page shown, the keys staying on the list, so that moving along the list browses its items;
    /// the row that adds an item shows nothing. Keys that came into the sidebar from the page only move its cursor, so
    /// that the page worked on stays until a click or ENTER (the user, 2026-12-14).
    fn browse_sidebar(&mut self, place: Focus) {
        self.session.navigation.sidebar_mut().cursor = Some(place);
        if !self.session.navigation.sidebar().is_browsing {
            return;
        }
        let Some(row) = self.sidebar_row() else {
            return;
        };
        let shown = &self.session.navigation.trail().top().address;
        if *shown == row {
            return;
        }
        if matches!(shown, PageAddress::Item { .. }) {
            self.session.navigation.close_page();
        }
        self.open(row);
    }

    /// The keys come into the sidebar's list from above it or from the page, where no row is chosen yet: the first row
    /// is chosen, and shown while the sidebar browses.
    fn enter_sidebar_list(&mut self) {
        let list = self.sidebar().list;
        if self.session.navigation.region() != KeyRegion::List || list.cursor.is_some() {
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
            || self
                .sidebar_row()
                .is_some_and(|row| row == self.session.navigation.trail().top().address)
    }
}
