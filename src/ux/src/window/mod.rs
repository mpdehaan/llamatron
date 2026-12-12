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
use llamatron_strings::text::fill;
use llamatron_strings::text::window::MSG_WINDOW_NOT_BUILT;

use crate::actions::bars::{ARRANGE_CORNER, SIDEBAR_FOOT, SIDEBAR_MODES, TOP_BAR, VIEW_SWITCH};
use crate::actions::menus::system_items_taken;
use crate::actions::{
    action_for, find, standing, ActionId, ActionScope, ActionStanding, UserAction,
};
use crate::description::button_bar::bar_buttons;
use crate::description::details::ViewSwitch;
use crate::description::info_bar::InfoBarDescription;
use crate::description::legend::KeyLegend;
use crate::description::page::PageDescription;
use crate::description::sidebar::{ModeId, SidebarDescription, MODES_A_ROW};
use crate::description::subwindow::SubwindowDescription;
use crate::description::top_bar::TopBarDescription;
use crate::description::window::WindowDescription;
use crate::keys::constants::{DOWN, ENTER, LEFT, RIGHT, UP};
use crate::keys::key_names::tracker_key;
use crate::lights::LightReport;
use crate::sample_pages::moves::{sidebar_step, SampleMove};
use crate::sample_pages::sample_start::{SampleOpening, SampleStart};
use crate::sample_pages::SamplePages;
use crate::window::cursor_place::CursorPlace;
use crate::window::engine_request::EngineRequest;
use crate::window::input::{
    ChosenPath, ClickCount, DragPhase, DragStep, DroppedFile, KeyRegion, PointerButton,
    PointerPress, RegionClick, TextEntry, UserInput,
};
use crate::window::page_address::PageAddress;
use crate::window::page_trail::PageTrail;
use crate::window::picker::{Picker, PickerSubject};
use crate::window::sidebar_state::SidebarState;
use crate::window::targets::{TargetId, TargetTable};

/// What reaches a page: a key by the tracker's name for it, a click on a place, or a drag on a place to a point along
/// its track (0 to 1).
pub enum PageInput {
    Key(String),
    Click(CursorPlace, ClickCount),
    Drag(CursorPlace, f64),
}

/// One window: the pages open with where each one's cursor is, where the person is in the sidebar, the region the keys
/// go to, the subwindow open over the page and, while it is a picker, the picker; what the info bar tells until the
/// next input, and what was last described of each region.
pub struct UxWindow {
    samples: SamplePages,
    trail: PageTrail,
    sidebar: SidebarState,
    key_region: KeyRegion,
    subwindow: SubwindowDescription,
    picker: Option<Picker>,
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
            subwindow: SubwindowDescription::Closed,
            picker: None,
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
            SampleOpening::Sidebar => window.key_region = KeyRegion::Sidebar,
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
            UserInput::Pointer(press) => self.point(&press),
            UserInput::Region(RegionClick { region }) => {
                self.key_region = region;
            }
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
            PageDescription::Details(details) => details.view_switch = self.view_switch(),
            PageDescription::Arrange(arrange) => {
                arrange.song_settings = bar_buttons(self, &[ARRANGE_CORNER]).into_iter().next();
            }
            PageDescription::List(_) => {}
        }
        let mut sidebar = self.sidebar();
        sidebar.buttons = bar_buttons(self, &[SIDEBAR_FOOT]);
        sidebar.mode_buttons = bar_buttons(self, &[SIDEBAR_MODES]);
        sidebar.mode_cursor =
            (self.key_region == KeyRegion::Modes).then_some(self.sidebar.mode_cursor);
        let mut top_bar = self.samples.top_bar().clone();
        top_bar.is_over_arrange = *self.page_address() != PageAddress::Arrange;
        top_bar.buttons = bar_buttons(self, &[TOP_BAR]);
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

    /// The button that switches the page shown between its views, with the name of the view shown; none on a page
    /// with one view.
    fn view_switch(&self) -> Option<Box<ViewSwitch>> {
        let view = self.samples.view_name(self.page_address())?.to_string();
        let button = bar_buttons(self, &[VIEW_SWITCH]).into_iter().next()?;
        Some(Box::new(ViewSwitch { view, button }))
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

    /// Show the page's next view, such as a pattern's steps after its piano roll; false where it has none.
    pub(crate) fn show_next_view(&mut self) -> bool {
        let address = self.trail.top().address.clone();
        self.samples.show_next_view(&address)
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
    /// the keys are in: the sidebar's mode icons, its list, or the page.
    pub(crate) fn key_scope(&self) -> ActionScope {
        if self.has_subwindow() {
            return ActionScope::Window;
        }
        match self.key_region {
            KeyRegion::Modes => ActionScope::Modes,
            KeyRegion::Sidebar => ActionScope::Sidebar,
            KeyRegion::Page => ActionScope::Page,
        }
    }

    /// Move the keys to the next region, each keeping its cursor where it was left.
    pub(crate) fn move_keys_to_next_region(&mut self) {
        self.key_region = self.key_region.next();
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
        } else {
            self.trail.close();
        }
    }

    /// Close every page over Arrange.
    pub(crate) fn show_arrange(&mut self) {
        self.trail.close_all();
    }

    /// A key: the action it does here, where one takes it; else, unless a subwindow is open, the sidebar's or the
    /// page's own move.
    fn press(&mut self, key: &str) -> Vec<EngineRequest> {
        if let Some(action) = action_for(self, key) {
            return self.perform_action(action);
        }
        match self.key_scope() {
            ActionScope::Window => self.press_in_picker(key),
            ActionScope::Modes => return self.press_on_modes(key),
            ActionScope::Sidebar if key == ENTER => self.open_sidebar_row(),
            ActionScope::Sidebar => {
                if let SampleMove::Cursor(place) = sidebar_step(&self.sidebar().list, key) {
                    self.sidebar.cursor = Some(place);
                }
            }
            ActionScope::Page => self.perform_on_page(&PageInput::Key(key.to_string())),
        }
        Vec::new()
    }

    /// An action chosen from the menu bar or pressed as a button, done where it applies.
    fn act(&mut self, id: ActionId) -> Vec<EngineRequest> {
        let applying = find(id).filter(|_| standing(self, id) == ActionStanding::Applies);
        applying.map(|(_, action)| self.perform_action(action)).unwrap_or_default()
    }

    /// Do an action; where it is not built yet, the info bar says so.
    fn perform_action(&mut self, action: &UserAction) -> Vec<EngineRequest> {
        if action.does.is_none() {
            let text = named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, action.title.into())]);
            self.notice = InfoBarDescription { text, ..InfoBarDescription::default() };
        }
        action.perform(self)
    }

    /// A click with the main button: on the program's name or the back icon it goes home to Arrange; on a mode of
    /// the sidebar it shows that mode, and the mode's own page where it has one; on the group's name it opens the
    /// picker of groups, on a row of a picker it chooses that row; on the sidebar's list it moves the sidebar's
    /// cursor, a double-click loading a song or opening any other row's page, and sends keys there; on the page it
    /// reaches the page, and sends keys there.
    fn point(&mut self, press: &PointerPress) {
        if press.button != PointerButton::Main {
            return;
        }
        let sample = self.samples.sidebar_sample();
        let picked = self.picker.as_ref().and_then(|picker| picker.row_of(press.target));
        if press.target == self.samples.top_bar().home.target {
            self.show_arrange();
        } else if let Some(row) = picked {
            self.choose_in_picker(row);
        } else if let Some(mode) = sample.mode_of(press.target) {
            self.choose_mode(mode);
        } else if press.target == sample.group_target() {
            self.open_group_picker();
        } else if let Some(place) = self.sidebar_place(press.target) {
            self.key_region = KeyRegion::Sidebar;
            self.sidebar.cursor = Some(place);
            if press.clicks == ClickCount::Double {
                self.open_sidebar_row();
            }
        } else if let Some(place) = self.page_place(press.target) {
            self.key_region = KeyRegion::Page;
            self.perform_on_page(&PageInput::Click(place, press.clicks));
        }
    }

    /// A step of a drag on the page; a drag called off does nothing.
    fn drag(&mut self, step: &DragStep) {
        let place = self.page_place(step.target);
        if let (Some(place), false) = (place, step.phase == DragPhase::Cancel) {
            self.key_region = KeyRegion::Page;
            self.perform_on_page(&PageInput::Drag(place, step.fraction));
        }
    }

    /// Text typed into a box: the sidebar's filter is the only box yet.
    fn type_into(&mut self, entry: TextEntry) {
        if entry.target == self.sidebar().filter {
            self.sidebar.filter = entry.text;
        }
    }

    /// Open the page of the sidebar's row under its cursor, over the page shown, where the row has one; a song's row
    /// loads the song instead.
    fn open_sidebar_row(&mut self) {
        let sidebar = self.sidebar();
        let mode = sidebar.modes.iter().find(|mode| mode.is_chosen).map(|mode| mode.id);
        let (Some(mode), Some(CursorPlace::Row(name))) = (mode, sidebar.list.cursor_place()) else {
            return;
        };
        let row = PageAddress::Item { mode, name };
        if self.samples.sidebar_sample().loads(&row) {
            self.act(ActionId::Load);
        } else {
            self.open_with_keys(row);
        }
    }

    /// Open the current song's page over Arrange.
    pub(crate) fn open_song_settings(&mut self) {
        if let Some(song) = self.samples.sidebar_sample().current_song() {
            self.open_with_keys(song);
        }
    }

    /// Open a page, where it has a sample, the keys going to it.
    fn open_with_keys(&mut self, address: PageAddress) {
        if self.open(address) {
            self.key_region = KeyRegion::Page;
        }
    }

    /// Show a sidebar's mode, the keys going to the sidebar.
    fn choose_mode(&mut self, mode: ModeId) {
        self.key_region = KeyRegion::Sidebar;
        self.sidebar.choose_mode(mode);
    }

    /// A key on the sidebar's mode icons: Left and Right move their cursor along them, Up and Down a row of them,
    /// stopping at either end; ENTER chooses the mode under it, as a click does, or does the button's action.
    fn press_on_modes(&mut self, key: &str) -> Vec<EngineRequest> {
        let modes: Vec<ModeId> = self.sidebar().modes.iter().map(|mode| mode.id).collect();
        let buttons = bar_buttons(self, &[SIDEBAR_MODES]);
        let at = self.sidebar.mode_cursor;
        if key == ENTER {
            let button = at.checked_sub(modes.len()).and_then(|place| buttons.get(place));
            return match (modes.get(at), button) {
                (Some(mode), _) => {
                    self.choose_mode(*mode);
                    Vec::new()
                }
                (None, Some(button)) => self.act(button.action),
                (None, None) => Vec::new(),
            };
        }
        let by = match key {
            LEFT => -1,
            RIGHT => 1,
            UP => -MODES_A_ROW,
            DOWN => MODES_A_ROW,
            _ => 0,
        };
        let moved = at.checked_add_signed(by).filter(|moved| *moved < modes.len() + buttons.len());
        self.sidebar.mode_cursor = moved.unwrap_or(at);
        Vec::new()
    }

    /// Open the picker of the groups of the sidebar's list, its cursor on the group shown.
    fn open_group_picker(&mut self) {
        self.open_picker(self.samples.sidebar_sample().group_picker(&self.sidebar));
    }

    /// Open a picker over the page, the only subwindow.
    fn open_picker(&mut self, picker: Picker) {
        self.subwindow = picker.subwindow();
        self.picker = Some(picker);
    }

    /// Choose a picker's row, the picker closed: a group of the sidebar's list is shown; choosing a field's value is
    /// not built yet, which the info bar says.
    fn choose_in_picker(&mut self, row: usize) {
        let Some(picker) = self.picker.take() else {
            return;
        };
        self.go_back();
        match picker.subject {
            PickerSubject::SidebarGroup => {
                self.key_region = KeyRegion::Sidebar;
                self.sidebar.show_group(row);
            }
            PickerSubject::Field(name) => {
                let text = named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, name.label.into())]);
                self.notice = InfoBarDescription { text, ..InfoBarDescription::default() };
            }
        }
    }

    /// Up and Down move the picker's cursor, ENTER chooses the row under it; nothing where no picker is open.
    fn press_in_picker(&mut self, key: &str) {
        let Some(picker) = self.picker.as_mut() else {
            return;
        };
        if key == ENTER {
            let row = picker.cursor;
            self.choose_in_picker(row);
        } else if picker.move_cursor(key) {
            self.subwindow = picker.subwindow();
        }
    }

    /// Open a page over the others, on its first tab, the cursor on its first place, where it has a sample; whether it
    /// has one.
    fn open(&mut self, address: PageAddress) -> bool {
        let has_sample = self.samples.open_page(&address);
        if has_sample {
            self.trail.open(address);
            self.trail.top_mut().cursor = self.describe_page().first_place();
        }
        has_sample
    }

    /// The one place an input reaches a page.
    fn perform_on_page(&mut self, input: &PageInput) {
        let visit = self.trail.top_mut();
        match self.samples.perform(&visit.address, visit.cursor.as_ref(), input) {
            SampleMove::Cursor(place) => visit.cursor = Some(place),
            SampleMove::TabShown => visit.cursor = None,
            SampleMove::Open(address) => {
                self.open(address);
            }
            SampleMove::Refused => self.notice = self.samples.refusal().clone(),
            SampleMove::Pick(name, choices) => {
                visit.cursor = Some(CursorPlace::Field(name.clone()));
                self.open_picker(Picker::of_field(name, &choices));
            }
            SampleMove::Nothing => {}
        }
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
