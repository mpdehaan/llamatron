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
pub mod picker;
pub mod sidebar_state;
pub mod targets;

#[cfg(test)]
mod tests;

use llamatron_strings::named;
use llamatron_strings::text::errors::ERR_LAST_SONG_SHOWN;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{Crumb, PageName};
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_ADD_SONG_ROW, MSG_WINDOW_NOT_BUILT};

use crate::actions::bars::{
    DIALOG_BUTTONS, SIDEBAR_FOOT, SONG_PAGE_BUTTONS, TOP_BAR, TOP_BAR_ORDER, TOP_BAR_SET,
    TOP_BAR_SONG, VIEW_SWITCH,
};
use crate::actions::menus::{exports, system_items_taken};
use crate::actions::{
    action_for, find, standing, ActionId, ActionScope, ActionStanding, UserAction,
};
use crate::description::button_bar::{action_button, bar_buttons, BarButton};
use crate::description::details::{TabId, ViewSwitch};
use crate::description::info_bar::InfoBarDescription;
use crate::description::legend::KeyLegend;
use crate::description::page::PageDescription;
use crate::description::sidebar::{ModeId, SidebarDescription, MODES_A_ROW};
use crate::description::subwindow::{DropdownAnchor, SubwindowDescription};
use crate::description::top_bar::{SongButton, TopBarDescription};
use crate::description::window::WindowDescription;
use crate::keys::chords::KeyChord;
use crate::keys::constants::{DOWN, ENTER, LEFT, RIGHT, UP};
use crate::keys::key_names::tracker_key;
use crate::lights::LightReport;
use crate::sample_pages::moves::{sidebar_step, SampleMove};
use crate::sample_pages::page_sample::PageFile;
use crate::sample_pages::sample_start::{SampleOpening, SampleStart};
use crate::sample_pages::SamplePages;
use crate::subwindows::confirmation::{Answer, Confirmation};
use crate::subwindows::help::HelpSubwindow;
use crate::subwindows::unreadable_pages::unreadable_pages;
use crate::window::cursor_place::CursorPlace;
use crate::window::engine_request::EngineRequest;
use crate::window::input::{
    ChosenPath, ClickCount, DragPhase, DragStep, DroppedFile, KeyRegion, PointerButton,
    PointerPress, RegionClick, TextEntry, UserInput,
};
use crate::window::page_address::PageAddress;
use crate::window::page_trail::PageTrail;
use crate::window::picker::{PickerFrame, PickerState, PickerSubject};
use crate::window::sidebar_state::SidebarState;
use crate::window::targets::{TargetId, TargetTable};

/// A step to the sidebar's region above, or below.
const UPWARD: isize = -1;
const DOWNWARD: isize = 1;

/// What reaches a page: a key by the tracker's name for it, a click on a place, or a drag on a place to a point along
/// its track (0 to 1).
pub enum PageInput {
    Key(String),
    Click(CursorPlace, ClickCount),
    Drag(CursorPlace, f64),
}

/// One window: the pages open with where each one's cursor is, where the person is in the sidebar, the region the keys
/// go to, which of the top bar's buttons the keys' cursor is on there (counted from its left), the subwindow open over
/// the page and, while it is a picker, the picker; what the info bar tells until the next input, and what was last
/// described of each region.
pub struct UxWindow {
    samples: SamplePages,
    trail: PageTrail,
    sidebar: SidebarState,
    key_region: KeyRegion,
    top_bar_cursor: usize,
    subwindow: SubwindowDescription,
    picker: Option<PickerState>,
    help: Option<HelpSubwindow>,
    confirmation: Option<Confirmation>,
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
    legend: Option<KeyLegend>,
}

/// The window as it starts: in the spike, Arrange's sample with the sidebar's beside it.
impl Default for UxWindow {
    fn default() -> UxWindow {
        UxWindow {
            samples: SamplePages::read(),
            trail: PageTrail::at_arrange(),
            sidebar: SidebarState::default(),
            key_region: KeyRegion::Page,
            top_bar_cursor: 0,
            subwindow: unreadable_pages(PageFile::unreadable())
                .unwrap_or(SubwindowDescription::Closed),
            picker: None,
            help: None,
            confirmation: None,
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
        match window.samples.open(&sample) {
            SampleOpening::Arrange => {}
            SampleOpening::Page(address) => {
                window.open(address);
            }
            SampleOpening::Sidebar => window.give_keys(KeyRegion::List),
            SampleOpening::Refusal => window.notice = window.samples.refusal().clone(),
        }
        window
    }

    /// What an input does: the window changes, and the engine is asked for what only it can do. A refusal, or a file
    /// chosen or dropped, shows until the next input.
    pub fn perform(&mut self, input: UserInput) -> Vec<EngineRequest> {
        self.notice = InfoBarDescription::default();
        match input {
            UserInput::Key(stroke) => {
                return tracker_key(&stroke).map(|key| self.press(&key)).unwrap_or_default()
            }
            UserInput::Action(chosen) => return self.act(chosen.action),
            UserInput::Pointer(press) => return self.point(&press),
            UserInput::Region(_) if self.picker.is_some() => self.go_back(),
            UserInput::Region(RegionClick { region }) => self.give_keys(region),
            UserInput::Drag(step) => self.drag(&step),
            UserInput::Text(entry) => self.type_into(entry),
            UserInput::Dropped(DroppedFile { path })
            | UserInput::Chosen(ChosenPath { path: Some(path) }) => self.notice.text = path,
            UserInput::Chosen(ChosenPath { path: None }) | UserInput::Closing => {}
        }
        Vec::new()
    }

    /// What the window shows now, region by region; a region the same as when last described is left out.
    pub fn description(&mut self) -> WindowDescription {
        self.revision += 1;
        let mut page = self.describe_page();
        match &mut page {
            PageDescription::Details(details) => {
                details.view_switch = self.view_switch();
                details.buttons = bar_buttons(self, &[SONG_PAGE_BUTTONS]);
            }
            PageDescription::Arrange(arrange) => {
                arrange.song_settings = action_button(self, ActionId::SongSettings);
                arrange.title = Some(Crumb::ARRANGE.to_string());
                arrange.play_hint = Some(ActionTitle::PLAY.to_string());
            }
            PageDescription::List(_) => {}
        }
        let mut sidebar = self.sidebar();
        sidebar.buttons = bar_buttons(self, &[SIDEBAR_FOOT]);
        sidebar.keys_in = self.key_region.is_in_sidebar().then_some(self.key_region);
        let top_bar = self.top_bar();
        let info_bar = self.notice.clone();
        let legend = KeyLegend::of(self);
        let taken = system_items_taken(self);
        let described = &mut self.described;
        WindowDescription {
            revision: self.revision,
            top_bar: changed(&mut described.top_bar, top_bar),
            sidebar: changed(&mut described.sidebar, sidebar),
            page: changed(&mut described.page, page),
            subwindow: changed(&mut described.subwindow, self.subwindow.clone()),
            info_bar: changed(&mut described.info_bar, info_bar),
            legend: changed(&mut described.legend, legend),
            system_items_taken: taken,
        }
    }

    /// The name of the view the page shown is in; none on a page with one view.
    pub(crate) fn view_name(&self) -> Option<&str> {
        self.samples.view_name(self.page_address())
    }

    /// The button that switches the page shown between its views, with the name of the view shown; none on a page
    /// with one view.
    fn view_switch(&self) -> Option<Box<ViewSwitch>> {
        let view = self.view_name()?.to_string();
        let button = bar_buttons(self, &[VIEW_SWITCH]).into_iter().next()?;
        Some(Box::new(ViewSwitch { view, button }))
    }

    /// The top bar as it shows now, its sample's words with the buttons where the person is, the keys' cursor on one
    /// of them while the keys are on the bar.
    fn top_bar(&self) -> TopBarDescription {
        let sample = self.samples.top_bar();
        let song_parts = bar_buttons(self, &[TOP_BAR_SONG]);
        let song = SongButton {
            name: self.samples.sidebar_sample().current_song().unwrap_or_default().to_string(),
            is_unsaved: sample.is_song_unsaved,
            settings: song_parts.first().cloned(),
            songs: song_parts.last().cloned(),
        };
        TopBarDescription {
            home: sample.home.clone(),
            is_over_arrange: *self.page_address() != PageAddress::Arrange,
            set_name: sample.set_name.clone(),
            is_set_unsaved: sample.is_set_unsaved,
            set_buttons: bar_buttons(self, &[TOP_BAR_SET]),
            song,
            buttons: bar_buttons(self, &[TOP_BAR]),
            clock_text: sample.clock_text.clone(),
            cursor: (self.key_region == KeyRegion::TopBar).then(|| self.top_bar_action()).flatten(),
        }
    }

    /// Every button of the top bar, from its left.
    fn top_bar_actions(&self) -> Vec<ActionId> {
        let buttons = bar_buttons(self, &TOP_BAR_ORDER);
        buttons.into_iter().map(|button| button.action).collect()
    }

    /// The action of the top bar's button the keys' cursor is on, the last where fewer buttons show than when it was
    /// put there.
    fn top_bar_action(&self) -> Option<ActionId> {
        let actions = self.top_bar_actions();
        actions.get(self.top_bar_cursor.min(actions.len().saturating_sub(1))).copied()
    }

    /// A key on the top bar: Left and Right move the cursor along its buttons, stopping at either end; Down gives the
    /// keys back to the page; ENTER presses the button under the cursor.
    fn press_on_top_bar(&mut self, key: &str) -> Vec<EngineRequest> {
        let last = self.top_bar_actions().len().saturating_sub(1);
        let at = self.top_bar_cursor.min(last);
        match key {
            LEFT => self.top_bar_cursor = at.saturating_sub(1),
            RIGHT => self.top_bar_cursor = (at + 1).min(last),
            DOWN => self.give_keys(KeyRegion::Page),
            ENTER => {
                return self.top_bar_action().map(|action| self.act(action)).unwrap_or_default()
            }
            _ => {}
        }
        Vec::new()
    }

    /// What moves at the screen's rate: each light's state and the clock.
    pub fn lights(&self) -> LightReport {
        self.samples.lights().clone()
    }

    /// Show what went wrong where the window failed, lit in the info bar as a refusal is, until the next input.
    pub fn show_failure(&mut self, text: String) {
        self.notice = InfoBarDescription { text, is_refusal: true };
    }

    /// The page shown, as its look describes it: the one place a page's description comes from.
    pub(crate) fn describe_page(&self) -> PageDescription {
        let visit = self.trail.top();
        self.samples.describe(&visit.address, visit.cursor.as_ref())
    }

    /// The page shown, by what it shows.
    pub(crate) fn page_address(&self) -> &PageAddress {
        &self.trail.top().address
    }

    /// The sidebar as it shows now, filtered, its cursor on its row; its foot's buttons are the description's.
    pub(crate) fn sidebar(&self) -> SidebarDescription {
        self.samples.sidebar(&self.sidebar)
    }

    /// Show the page's next view, such as a pattern's steps after its piano roll, the cursor where the view opens; false
    /// where it has none.
    pub(crate) fn show_next_view(&mut self) -> bool {
        let address = self.trail.top().address.clone();
        let is_shown = self.samples.show_next_view(&address);
        if is_shown {
            self.trail.top_mut().cursor = self.opening_place();
        }
        is_shown
    }

    /// Where the cursor stands as the page shown opens: on its tab or its first field; else where its sample puts it,
    /// such as on the draw section a row opens; else on its first section that opens and closes.
    fn opening_place(&self) -> Option<CursorPlace> {
        let page = self.describe_page();
        let places = page.places().into_iter().map(|(_, place)| place);
        let mut sections = places.filter(|place| matches!(place, CursorPlace::Section(_)));
        page.first_place().or_else(|| page.cursor_place()).or_else(|| sections.next())
    }

    /// Open or close the section of the page shown that the cursor is on; false where it is on none.
    pub(crate) fn open_or_close_section(&mut self) -> bool {
        let Some(CursorPlace::Section(title)) = self.describe_page().cursor_place() else {
            return false;
        };
        let address = self.trail.top().address.clone();
        self.samples.open_or_close(&address, &title)
    }

    /// Where the keys go now: to the subwindow open, where only the window's own actions take them; else to the region
    /// the keys are in: the sidebar above its list (its mode icons, its group's name, its filter box), its list, the
    /// page or the top bar.
    pub(crate) fn key_scope(&self) -> ActionScope {
        if self.has_subwindow() {
            return ActionScope::Window;
        }
        match self.key_region {
            KeyRegion::Modes | KeyRegion::Group | KeyRegion::Filter => ActionScope::Modes,
            KeyRegion::List => ActionScope::Sidebar,
            KeyRegion::Page => ActionScope::Page,
            KeyRegion::TopBar => ActionScope::TopBar,
        }
    }

    /// Give the keys to a region; a region of the sidebar is where Shift+Tab brings them back to from the page.
    fn give_keys(&mut self, region: KeyRegion) {
        if region.is_in_sidebar() {
            self.sidebar.region = region;
        }
        self.key_region = region;
    }

    /// Move the keys between the sidebar and the page (1239 as changed by the user), each keeping its cursor where it
    /// was left: to the page from the sidebar, and back to where they were in the sidebar.
    pub(crate) fn move_keys_between_areas(&mut self) {
        let region =
            if self.key_region.is_in_sidebar() { KeyRegion::Page } else { self.sidebar.region };
        self.give_keys(region);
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
        let at = regions.iter().position(|region| *region == self.key_region);
        let stepped = at.and_then(|at| at.checked_add_signed(by)).and_then(|at| regions.get(at));
        if let Some(region) = stepped.copied() {
            self.give_keys(region);
        }
    }

    pub(crate) fn is_playing(&self) -> bool {
        self.samples.is_playing()
    }

    /// Play: until the window plays, only the lights of Play and Listen change.
    pub(crate) fn play(&mut self) {
        self.samples.play();
    }

    /// Stop everything playing.
    pub(crate) fn stop(&mut self) {
        self.samples.stop();
    }

    pub(crate) fn has_subwindow(&self) -> bool {
        self.subwindow != SubwindowDescription::Closed
    }

    /// Open a subwindow over the page, the only one.
    pub(crate) fn open_subwindow(&mut self, subwindow: SubwindowDescription) {
        self.subwindow = subwindow;
    }

    /// Whether there is anything to close: a subwindow, or a page over Arrange.
    pub(crate) fn can_go_back(&self) -> bool {
        self.has_subwindow() || *self.page_address() != PageAddress::Arrange
    }

    /// Close the topmost thing, one layer at a time: a subwindow, then the page on top, never Arrange.
    pub(crate) fn go_back(&mut self) {
        if self.has_subwindow() {
            self.subwindow = SubwindowDescription::Closed;
            self.picker = None;
            self.help = None;
            self.confirmation = None;
        } else {
            self.trail.close();
        }
    }

    /// Close every page over Arrange.
    pub(crate) fn show_arrange(&mut self) {
        self.trail.close_all();
    }

    /// A key: the action it does here, where one takes it; else, unless a subwindow is open, the sidebar's, the top
    /// bar's or the page's own move, Up where the page's cursor has nothing above it giving the keys to the top bar.
    fn press(&mut self, key: &str) -> Vec<EngineRequest> {
        if let Some(action) = action_for(self, key) {
            return self.perform_action(action, action.chord(key));
        }
        match self.key_scope() {
            ActionScope::Window => return self.press_in_subwindow(key),
            ActionScope::TopBar => return self.press_on_top_bar(key),
            ActionScope::Modes => self.press_above_list(key),
            ActionScope::Sidebar if key == ENTER => self.open_sidebar_row(),
            ActionScope::Sidebar => match sidebar_step(&self.sidebar().list, key) {
                SampleMove::Cursor(place) => self.sidebar.cursor = Some(place),
                _ if key == UP => self.step_sidebar_region(UPWARD),
                _ => {}
            },
            ActionScope::Page => {
                let is_moved = self.perform_on_page(&PageInput::Key(key.to_string()));
                if !is_moved && key == UP {
                    self.give_keys(KeyRegion::TopBar);
                }
            }
        }
        Vec::new()
    }

    /// A key in the sidebar above its list: the arrows on the mode icons move their cursor, Down from their last row
    /// going on to the region below; Up and Down on the group's name and the filter box go to the region above or
    /// below; ENTER on the group's name opens its picker.
    fn press_above_list(&mut self, key: &str) {
        match (self.key_region, key) {
            (KeyRegion::Modes, _) => self.move_mode_cursor(key),
            (KeyRegion::Group, ENTER) => self.open_group_picker(),
            (_, UP) => self.step_sidebar_region(UPWARD),
            (_, DOWN) => self.step_sidebar_region(DOWNWARD),
            _ => {}
        }
    }

    /// An action chosen from the menu bar or pressed as a button, done where it applies.
    fn act(&mut self, id: ActionId) -> Vec<EngineRequest> {
        let applying = find(id).filter(|_| standing(self, id) == ActionStanding::Applies);
        applying.map(|(_, action)| self.perform_action(action, None)).unwrap_or_default()
    }

    /// Do an action, pressed with a key or chosen without one; where it is not built yet, the info bar says so.
    fn perform_action(
        &mut self,
        action: &UserAction,
        key: Option<&KeyChord>,
    ) -> Vec<EngineRequest> {
        if action.does.is_none() {
            self.say_not_built(action.title);
        }
        action.perform(self, key)
    }

    /// Say in the info bar that what a title names is not built yet.
    fn say_not_built(&mut self, title: &str) {
        let text = named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, title.into())]);
        self.notice = InfoBarDescription { text, ..InfoBarDescription::default() };
    }

    /// A click with the main button: while a picker is open, on one of its rows it chooses that row, anywhere else it
    /// closes the picker and does nothing more; on the program's name it goes home to Arrange; on a mode of the sidebar it shows that mode, the keys going to the icons there; on the group's name
    /// it opens the picker of groups, the keys going there; on the sidebar's list it moves the sidebar's cursor, a
    /// double-click loading a song or opening any other row's page, and sends keys there; on the page it reaches the
    /// page, and sends keys there, as the arrows had moved the cursor to what was clicked.
    fn point(&mut self, press: &PointerPress) -> Vec<EngineRequest> {
        if press.button != PointerButton::Main {
            return Vec::new();
        }
        if let Some(help) = self.help.as_mut() {
            if help.click(press.target) {
                self.subwindow = help.subwindow();
            }
            return Vec::new();
        }
        let sample = self.samples.sidebar_sample();
        if let Some(picker) = &self.picker {
            match picker.row_of(press.target) {
                Some(row) => return self.choose_in_picker(row),
                None => self.go_back(),
            }
        } else if press.target == self.samples.top_bar().home.target {
            self.show_arrange();
        } else if let Some(mode) = sample.mode_of(press.target) {
            self.give_keys(KeyRegion::Modes);
            self.show_mode(mode);
        } else if press.target == sample.group_target() {
            self.give_keys(KeyRegion::Group);
            self.open_group_picker();
        } else if let Some(place) = self.sidebar_place(press.target) {
            self.give_keys(KeyRegion::List);
            self.sidebar.cursor = Some(place);
            if press.clicks == ClickCount::Double {
                self.open_sidebar_row();
            }
        } else if let Some(place) = self.page_place(press.target) {
            self.give_keys(KeyRegion::Page);
            self.perform_on_page(&PageInput::Click(place, press.clicks));
        }
        Vec::new()
    }

    /// A step of a drag on the page; a drag called off does nothing.
    fn drag(&mut self, step: &DragStep) {
        let place = self.page_place(step.target);
        if let (Some(place), false) = (place, step.phase == DragPhase::Cancel) {
            self.give_keys(KeyRegion::Page);
            self.perform_on_page(&PageInput::Drag(place, step.fraction));
        }
    }

    /// Text typed into a box: the sidebar's filter, or a confirmation's box, such as Save As's file name.
    fn type_into(&mut self, entry: TextEntry) {
        if entry.target == self.sidebar().filter {
            self.sidebar.filter = entry.text;
        } else if let Some(confirmation) = self.confirmation.as_mut() {
            if confirmation.type_into(entry.target, entry.text) {
                self.subwindow = confirmation.subwindow();
            }
        }
    }

    /// Whether the page shown is the song's settings page.
    pub(crate) fn is_on_song_page(&self) -> bool {
        matches!(self.page_address(), PageAddress::Song { .. })
    }

    /// The set's file name, as the top bar shows it.
    pub(crate) fn set_name(&self) -> &str {
        &self.samples.top_bar().set_name
    }

    pub(crate) fn has_confirmation(&self) -> bool {
        self.confirmation.is_some()
    }

    /// Ask before an action, in a dialog over the page, the only subwindow.
    pub(crate) fn confirm(&mut self, confirmation: Confirmation) {
        self.subwindow = confirmation.subwindow();
        self.confirmation = Some(confirmation);
    }

    /// Ask before deleting the song shown, by its name; the last song of the set is refused instead, as the tracker
    /// refuses it, in the info bar.
    pub(crate) fn confirm_delete_song(&mut self) {
        let sample = self.samples.sidebar_sample();
        if sample.songs.len() <= 1 {
            let text = ERR_LAST_SONG_SHOWN.to_string();
            self.notice = InfoBarDescription { text, is_refusal: true };
            return;
        }
        let name = sample.current_song().unwrap_or_default().to_string();
        self.confirm(Confirmation::delete_song(&name, ActionTitle::DELETE));
    }

    /// Answer the confirmation open, which closes: YES does its action, not built yet, as the info bar says.
    pub(crate) fn answer(&mut self, answer: Answer) {
        let Some(confirmation) = self.confirmation.take() else {
            return;
        };
        self.go_back();
        if answer == Answer::Yes {
            self.say_not_built(confirmation.action);
        }
    }

    /// Open the page of the sidebar's row under its cursor, over the page shown, where the row has one.
    fn open_sidebar_row(&mut self) {
        if let Some(row) = self.sidebar_row() {
            self.open_with_keys(row);
        }
    }

    /// The page of the sidebar's row under its cursor.
    fn sidebar_row(&self) -> Option<PageAddress> {
        let sidebar = self.sidebar();
        let mode = sidebar.modes.iter().find(|mode| mode.is_chosen).map(|mode| mode.id)?;
        let Some(CursorPlace::Row(name)) = sidebar.list.cursor_place() else {
            return None;
        };
        Some(PageAddress::Item { mode, name })
    }

    /// The page J opens from what the cursor is on where the keys are: the sidebar's row's, or what the page's
    /// samples say; none where the cursor is on nothing with a page.
    pub(crate) fn jump_target(&self) -> Option<PageAddress> {
        match self.key_scope() {
            ActionScope::Sidebar => self.sidebar_row(),
            ActionScope::Page => {
                let cursor = self.describe_page().cursor_place();
                self.samples.jump_target(self.page_address(), cursor.as_ref())
            }
            ActionScope::Window | ActionScope::Modes | ActionScope::TopBar => None,
        }
    }

    /// Open the page J opens, over the page shown, the keys going to it.
    pub(crate) fn jump(&mut self) {
        if let Some(address) = self.jump_target() {
            self.open_with_keys(address);
        }
    }

    /// Open the current song's page over the page shown.
    pub(crate) fn open_song_settings(&mut self) {
        if let Some(song) = self.samples.current_song() {
            self.open_with_keys(song);
        }
    }

    /// Open the set's File/Global page over the page shown; close it where it is the page shown.
    pub(crate) fn open_or_close_set_settings(&mut self) {
        if *self.page_address() == PageAddress::SetFile {
            self.trail.close();
        } else {
            self.open_with_keys(PageAddress::SetFile);
        }
    }

    /// Open the picker of the set's songs under the song's button, by name in the order of the alphabet whatever
    /// their letters' case, the current one current, and last the row that adds a song.
    pub(crate) fn open_songs_picker(&mut self) {
        let sample = self.samples.sidebar_sample();
        let songs = sample.songs_by_name();
        let current = songs.iter().position(|name| Some(name.as_str()) == sample.current_song());
        let rows = [songs, vec![MSG_WINDOW_ADD_SONG_ROW.to_string()]].concat();
        let anchor = DropdownAnchor::TopBarButton(ActionId::SongSettings);
        self.open_picker(PickerState::of_names(
            PickerSubject::Songs,
            PickerFrame::Dropdown(anchor),
            rows,
            current,
        ));
    }

    /// Open the picker of what can be exported, in the Export menu's order, as a dialog over the glass with OK and
    /// Cancel under its list.
    pub(crate) fn open_export_picker(&mut self) {
        let titles = exports().into_iter().filter_map(|id| Some(find(id)?.1.title.to_string()));
        let ids = DIALOG_BUTTONS.iter().copied().flatten();
        let buttons = ids.filter_map(|id| BarButton::of(*id, ActionStanding::Applies));
        let frame = PickerFrame::Dialog { title: PageName::EXPORT, buttons: buttons.collect() };
        self.open_picker(PickerState::of_names(
            PickerSubject::Exports,
            frame,
            titles.collect(),
            None,
        ));
    }

    /// Open Help on a tab, over the page whose keys it lists; with any subwindow open, F1 or F3 pressed again, close it
    /// instead.
    pub(crate) fn open_or_close_help(&mut self, tab: TabId) {
        if self.has_subwindow() {
            self.go_back();
            return;
        }
        let help = HelpSubwindow::of(self, self.samples.about(), tab);
        self.subwindow = help.subwindow();
        self.help = Some(help);
    }

    /// Whether a picker stands open as a dialog over the glass.
    pub(crate) fn has_picker_dialog(&self) -> bool {
        self.picker.as_ref().is_some_and(PickerState::is_dialog)
    }

    /// Choose the row under the open picker's cursor, as ENTER does.
    pub(crate) fn choose_under_picker_cursor(&mut self) -> Vec<EngineRequest> {
        let row = self.picker.as_ref().map(|picker| picker.cursor).unwrap_or_default();
        self.choose_in_picker(row)
    }

    /// Open a page, where it has a sample, the keys going to it.
    fn open_with_keys(&mut self, address: PageAddress) {
        if self.open(address) {
            self.give_keys(KeyRegion::Page);
        }
    }

    /// The sidebar's modes, in the order of their icons.
    fn modes(&self) -> Vec<ModeId> {
        self.sidebar().modes.iter().map(|mode| mode.id).collect()
    }

    /// Show a sidebar's mode, the cursor of its icons on it; the keys stay where they are, but on the group's name of
    /// a mode with groups, which they leave for the filter box below it.
    fn show_mode(&mut self, mode: ModeId) {
        if let Some(at) = self.modes().iter().position(|shown| *shown == mode) {
            self.sidebar.mode_cursor = at;
        }
        self.sidebar.choose_mode(mode);
        if self.key_region == KeyRegion::Group && self.sidebar().group.is_none() {
            self.give_keys(KeyRegion::Filter);
        }
    }

    /// Whether a digit chooses a sidebar mode where the keys are: anywhere but in a dialog or a dropdown, in the
    /// filter box, or on a field a digit types into, by its kind of control.
    pub(crate) fn can_choose_mode_by_digit(&self) -> bool {
        let page = self.describe_page();
        let is_typed_into = match (&page, page.cursor_place()) {
            (PageDescription::Details(details), Some(CursorPlace::Field(name))) => {
                details.field(&name).is_some_and(|field| field.control.is_typed_into())
            }
            _ => false,
        };
        let is_typing = match self.key_region {
            KeyRegion::Filter => true,
            KeyRegion::Page => is_typed_into,
            KeyRegion::TopBar | KeyRegion::Modes | KeyRegion::Group | KeyRegion::List => false,
        };
        !self.has_subwindow() && !is_typing
    }

    /// Whether the keys are on the sidebar's mode icons.
    pub(crate) fn is_on_mode_icons(&self) -> bool {
        self.key_region == KeyRegion::Modes && !self.has_subwindow()
    }

    /// Which of the sidebar's mode icons their cursor is on.
    pub(crate) fn mode_cursor(&self) -> usize {
        self.sidebar.mode_cursor
    }

    /// Choose a mode icon by its place in their order: its mode is shown, the keys going to its list (1243).
    pub(crate) fn choose_icon(&mut self, at: usize) -> Vec<EngineRequest> {
        if let Some(mode) = self.modes().get(at) {
            self.show_mode(*mode);
            self.give_keys(KeyRegion::List);
        }
        Vec::new()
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

    /// An arrow on the sidebar's mode icons: Left and Right move their cursor along them, Up and Down a row of them,
    /// stopping at either end.
    fn move_mode_cursor(&mut self, key: &str) {
        let count = self.modes().len();
        let at = self.sidebar.mode_cursor;
        let by = match key {
            LEFT => -1,
            RIGHT => 1,
            UP => -MODES_A_ROW,
            DOWN => MODES_A_ROW,
            _ => 0,
        };
        match at.checked_add_signed(by).filter(|moved| *moved < count) {
            Some(moved) => self.sidebar.mode_cursor = moved,
            None if key == DOWN => self.step_sidebar_region(DOWNWARD),
            None => {}
        }
    }

    /// Open the picker of the groups of the sidebar's list, its cursor on the group shown.
    fn open_group_picker(&mut self) {
        self.open_picker(self.samples.sidebar_sample().group_picker(&self.sidebar));
    }

    /// Open a picker over the page, the only subwindow.
    fn open_picker(&mut self, picker: PickerState) {
        self.subwindow = picker.subwindow();
        self.picker = Some(picker);
    }

    /// Choose a picker's row, the picker closed: a group of the sidebar's list is shown; a song is loaded, Arrange shown
    /// on it, and the last row adds a song, as the sidebar's Add does; an export is done; choosing a field's value is
    /// not built yet, which the info bar says.
    fn choose_in_picker(&mut self, row: usize) -> Vec<EngineRequest> {
        let Some(picker) = self.picker.take() else {
            return Vec::new();
        };
        self.go_back();
        match picker.subject {
            PickerSubject::SidebarGroup => {
                self.give_keys(KeyRegion::List);
                self.sidebar.show_group(row);
            }
            PickerSubject::Field(name) => self.say_not_built(&name.label),
            PickerSubject::Songs if row < self.samples.sidebar_sample().songs.len() => {
                self.show_arrange();
            }
            PickerSubject::Songs => {
                return find(ActionId::Add)
                    .map(|(_, add)| self.perform_action(add, None))
                    .unwrap_or_default();
            }
            PickerSubject::Exports => {
                return exports().get(row).map(|export| self.act(*export)).unwrap_or_default();
            }
        }
        Vec::new()
    }

    /// A key in the subwindow open: on Help, the arrows choose its tab; on a picker, Up and Down move its cursor and
    /// ENTER chooses the row under it; nothing in any other.
    fn press_in_subwindow(&mut self, key: &str) -> Vec<EngineRequest> {
        if let Some(confirmation) = self.confirmation.as_mut() {
            match confirmation.press(key) {
                Some(answer) => self.answer(answer),
                None => self.subwindow = confirmation.subwindow(),
            }
            return Vec::new();
        }
        if let Some(help) = self.help.as_mut() {
            if help.press(key) {
                self.subwindow = help.subwindow();
            }
            return Vec::new();
        }
        let Some(picker) = self.picker.as_mut() else {
            return Vec::new();
        };
        if key == ENTER {
            let row = picker.cursor;
            return self.choose_in_picker(row);
        }
        if picker.move_cursor(key) {
            self.subwindow = picker.subwindow();
        }
        Vec::new()
    }

    /// Open a page over the others, on its first tab, the cursor on its first place, where it has a sample; whether it
    /// has one. Where it has none and a page file did not read, the dialog naming those files opens instead.
    fn open(&mut self, address: PageAddress) -> bool {
        let has_sample = self.samples.open_page(&address);
        if has_sample {
            self.trail.open(address);
            self.trail.top_mut().cursor = self.opening_place();
        } else if let Some(dialog) = unreadable_pages(PageFile::unreadable()) {
            self.open_subwindow(dialog);
        }
        has_sample
    }

    /// The one place an input reaches a page; whether it did anything there.
    fn perform_on_page(&mut self, input: &PageInput) -> bool {
        let visit = self.trail.top_mut();
        let done = self.samples.perform(&visit.address, visit.cursor.as_ref(), input);
        let is_done = !matches!(done, SampleMove::Nothing);
        match done {
            SampleMove::Cursor(place) => visit.cursor = Some(place),
            SampleMove::TabShown => visit.cursor = None,
            SampleMove::Open(address) => {
                self.open(address);
            }
            SampleMove::Refused => self.notice = self.samples.refusal().clone(),
            SampleMove::Pick(name, choices) => {
                let place = CursorPlace::Field(name.clone());
                visit.cursor = Some(place.clone());
                let table = TargetTable::of(self.describe_page().places());
                if let Some(anchor) = table.target(&place) {
                    self.open_picker(PickerState::of_field(name, anchor, &choices));
                }
            }
            SampleMove::NotBuilt(place, title) => {
                visit.cursor = Some(place);
                self.say_not_built(title);
            }
            SampleMove::Nothing => {}
        }
        is_done
    }

    /// The place a target of the page stands for.
    fn page_place(&self, target: TargetId) -> Option<CursorPlace> {
        TargetTable::of(self.describe_page().places()).place(target).cloned()
    }

    /// The row of the sidebar's list a target stands for.
    fn sidebar_place(&self, target: TargetId) -> Option<CursorPlace> {
        TargetTable::of(self.sidebar().list.places()).place(target).cloned()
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
