// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! `UiWindow`, the whole of one window, and the four calls a display engine makes of it: what an input does, what
//! changed in the window since it was last described, the whole of what it shows, and what moves at the screen's rate.

mod adding;
pub mod arrange_clipboard;
pub mod arrange_edits;
pub mod chord_keys;
mod clip_patterns;
pub mod command_context;
mod command_host;
pub mod constants;
pub mod description_cache;
mod dialogs;
pub mod dragging;
pub mod engine_request;
pub mod field_arrows;
pub mod field_edit;
mod gestures;
mod home;
pub mod input;
pub mod instrument_page;
pub mod keyboard_keys;
pub mod kit_keys;
mod legend;
mod legend_rooms;
pub mod list_edits;
pub mod live_page;
mod midi_marks;
mod opening;
pub mod own_editor_keys;
pub mod page_moves;
mod page_window;
mod part_pictures;
pub mod pattern_edits;
pub mod pattern_keys;
pub mod pattern_mouse;
pub mod picker;
mod picture_worker;
mod play_head;
pub mod playing;
mod prompts;
pub mod roll_keys;
mod saving;
pub mod start_request;
pub mod targets;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
mod type_size;

#[cfg(test)]
mod amount_steps_tests;
#[cfg(test)]
mod arpeggio_editor_tests;
#[cfg(test)]
mod arrange_edits_tests;
#[cfg(test)]
mod clip_patterns_tests;
#[cfg(test)]
mod dragging_tests;
#[cfg(test)]
mod draw_slots_tests;
#[cfg(test)]
mod drum_roll_tests;
#[cfg(test)]
mod groove_editor_tests;
#[cfg(test)]
mod guitar_bar_editor_tests;
#[cfg(test)]
mod keyboard_keys_tests;
#[cfg(test)]
mod keyswitch_map_tests;
#[cfg(test)]
mod kit_keys_tests;
#[cfg(test)]
mod legend_tests;
#[cfg(test)]
mod midi_marks_tests;
#[cfg(test)]
mod note_names_tests;
#[cfg(test)]
mod number_rows_tests;
#[cfg(test)]
mod offsets_editor_tests;
#[cfg(test)]
mod own_editor_tests;
#[cfg(test)]
mod pattern_edits_tests;
#[cfg(test)]
mod pattern_keys_tests;
#[cfg(test)]
mod play_head_tests;
#[cfg(test)]
mod roll_keys_tests;
#[cfg(test)]
mod stop_second_click_tests;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::sync::Arc;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::tab_name::TabName;
use llamatron_document::LoadedDocument;
use llamatron_drawing::clip_picture::ClipPicture;
use llamatron_drawing::pattern::PatternScroll;
use llamatron_model::commands::availability::{Availability, CommandContext};
use llamatron_model::commands::bars::{
    Bar, ITEM_BUTTONS, ITEM_EDITS, TOP_BAR_FILES, TOP_BAR_GLOBAL, TOP_BAR_LISTS, TOP_BAR_ORDER,
    TOP_BAR_PLAY, TOP_BAR_PROGRAM, TOP_BAR_SAVE, TOP_BAR_SET, TOP_BAR_SONG,
};
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_model::fields::picker::FieldPicker;
use llamatron_model::objects::computer_devices::{
    AUDIO_INPUTS, AUDIO_OUTPUTS, MIDI_INPUTS, MIDI_OUTPUTS,
};
use llamatron_model::objects::global::glass_color::GLASS_COLOR;
use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_playback::plugins::{offer_installed_plugins, LoadingPlugin};
use llamatron_playback::realtime::backend::output_port_names;
use llamatron_playback::realtime::keyboard::input_port_names;
use llamatron_playback::realtime::sound_devices::{connected_inputs, connected_outputs};
use llamatron_playback::realtime::sound_output::choose_sound_output;
use llamatron_session::commands::dispatcher::KeyScope;
use llamatron_session::exporting::ProgressDialog;
use llamatron_session::input::key::Key;
use llamatron_session::launch::LaunchOptions;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_session::navigation::gesture::GestureOwner;
use llamatron_session::navigation::open_pages::{ContextCell, VisitId, ARRANGE_PLACE};
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::sidebar::SidebarShown;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::page_opening::{PageOpener, PageOpening};
use llamatron_session::program_start::open_at_start;
use llamatron_session::prompts::Dropdown;
use llamatron_session::set_session::SetSession;
use llamatron_session::status::StatusMessage;
use llamatron_strings::text::labels::MSG_NO_FILE_CRUMB;
use llamatron_strings::text::window::{ActionTitle, MSG_WINDOW_HOME};

use crate::actions::{perform, perform_second_click};
use crate::description::boot::{UiBootDescription, BOOT_TIMES, SHUTDOWN_TIMES};
use crate::description::button_bar::{action_button, bar_buttons, UiBarButton, UiButtonFace};
use crate::description::context_bar::UiContextBarDescription;
use crate::description::details::{
    UiDetailsDescription, UiFieldControl, UiFieldDescription, UiFieldSubject, UiTabLabel,
};
use crate::description::legend::UiLegendDescription;
use crate::description::menu_bar::system_items_taken;
use crate::description::page::{UiPageCursor, UiPageDescription};
use crate::description::sidebar::{UiSidebarCursor, UiSidebarDescription};
use crate::description::subwindow::UiSubwindowDescription;
use crate::description::top_bar::{UiCurrentSong, UiTopBarDescription};
use crate::description::window::{UiCursorRegion, UiScroll, UiWindowDescription};
use crate::error::UiError;
use crate::keys::key_names::{chord_keys, key_of};
use crate::lights::{UiLightReport, UiPatternPlayHead};
use crate::looks::arrange::{describe_arrange, tempo_text, UiArrangement};
use crate::looks::bespoke::pattern;
use crate::looks::clip_pictures::UiClipPictures;
use crate::looks::context_bar::{cell_of, describe_places};
use crate::looks::drag::describe_drag;
use crate::looks::lists::{describe_sidebar, place_cursor};
use crate::looks::pages::{describe_live_page, UiShownVisit};
use crate::looks::stress_table::describe_stress_table;
use crate::subwindows::help::UiHelpDialog;
use crate::window::command_context::UiFootShown;
use crate::window::description_cache::UiDescriptionCache;
use crate::window::dragging::{sidebar_origin, UiClickedPlace, UiPress};
use crate::window::engine_request::UiEngineRequest;
use crate::window::input::{
    UiChosenAction, UiClickCount, UiDragPhase, UiDragStep, UiDroppedFile, UiEdgeCrossing,
    UiGlassRoom, UiLegendClick, UiPointerButton, UiPointerPress, UiRegionClick, UiTextEntry,
    UiTopBarRoom, UiUserInput,
};
use crate::window::live_page::{perform_on_live, show_tab_round};
use crate::window::page_moves::{perform_on_arrange, sidebar_step, UiPageMove};
use crate::window::part_pictures::{UiPartPictures, UiPicturesByPart};
use crate::window::targets::{UiTargetId, UiTargetRange, UiTargetTable};

/// The llama's place on the line over the page, before every cell.
const LLAMA_PLACE: usize = 0;

/// What the sidebar's cursor is placed from: what it shows and the place its list's cursor is on.
type UiSidebarPlacing = (SidebarShown, Option<Focus>);

/// What reaches a page: a key by its name, a click on a place, a click that ended on a place where the cursor was before
/// it, after the click itself, a click on a place with the secondary button, or a step of a drag on a place.
pub enum UiPageInput {
    Key(Key),
    Click(Focus, UiClickCount),
    ClickOnCursor(Focus),
    SecondaryClick(Focus),
    Drag(Focus, UiDragStep),
}

pub struct UiWindow {
    session: SetSession,
    room: Option<UiGlassRoom>,
    top_bar_room: UiTopBarRoom,
    pattern_scrolls: Vec<(VisitId, PatternScroll)>,
    drawing_laid_from: Option<(u64, UiShownVisit)>,
    help_lists: Option<UiHelpDialog>,
    described: UiDescribedRegions,
    revision: u64,
    boot: Option<UiBootDescription>,
    is_off: bool,
    described_context: Option<CommandContext>,
    asked: Vec<UiEngineRequest>,
    scroll: Option<UiScroll>,
    page_cache: UiDescriptionCache<UiShownVisit, UiPageDescription>,
    placed_page_cache: UiDescriptionCache<UiShownVisit, UiPageDescription>,
    described_page_cache: UiDescriptionCache<(UiShownVisit, UiPageAdditions), UiPageDescription>,
    page_targets_cache: UiDescriptionCache<UiShownVisit, UiTargetTable>,
    sidebar_cache: UiDescriptionCache<SidebarShown, UiSidebarDescription>,
    placed_sidebar_cache: UiDescriptionCache<UiSidebarPlacing, UiSidebarDescription>,
    arrangement_cache: UiDescriptionCache<(), UiArrangement>,
    drawn_clip_pictures: UiClipPictures,
    clip_pictures_cache: UiDescriptionCache<(), BTreeMap<String, ClipPicture>>,
    part_pictures: UiPartPictures,
    foot_buttons_cache: UiDescriptionCache<UiFootShown, Vec<UiBarButton>>,
    press: Option<UiPress>,
    first_click: Option<UiClickedPlace>,
    #[cfg(test)]
    record: crate::testing::record::UiWindowRecord,
}

/// What the window last described of each region, so that a region the same as then is left out: the page and the
/// sidebar as stored, each with its cursor part as sent.
#[derive(Default)]
struct UiDescribedRegions {
    top_bar: Option<UiTopBarDescription>,
    sidebar: Option<(Arc<UiSidebarDescription>, UiSidebarCursor)>,
    context_bar: Option<UiContextBarDescription>,
    page: Option<(Arc<UiPageDescription>, UiPageCursor)>,
    clip_pictures: Option<Arc<BTreeMap<String, ClipPicture>>>,
    legend: Option<UiLegendDescription>,
    subwindow: Option<UiSubwindowDescription>,
    status: Option<StatusMessage>,
    /// An export's progress, as its dialog showed it.
    export_progress: Option<ProgressDialog>,
    /// Whether a notice was open.
    has_notice: bool,
    /// The plugins that were loading.
    loading_plugins: Vec<LoadingPlugin>,
    /// The set's revision the regions were described at.
    set_revision: u64,
}

impl UiWindow {
    /// The window on an open set, at Arrange.
    pub fn new(session: SetSession) -> UiWindow {
        UiWindow {
            session,
            room: None,
            top_bar_room: UiTopBarRoom { has_program_buttons: true },
            pattern_scrolls: Vec::new(),
            drawing_laid_from: None,
            help_lists: None,
            described: UiDescribedRegions::default(),
            revision: 0,
            boot: Some(UiBootDescription {
                times: BOOT_TIMES,
                shutdown: SHUTDOWN_TIMES,
                is_played: true,
            }),
            is_off: false,
            described_context: None,
            asked: Vec::new(),
            scroll: None,
            page_cache: UiDescriptionCache::default(),
            placed_page_cache: UiDescriptionCache::default(),
            described_page_cache: UiDescriptionCache::default(),
            page_targets_cache: UiDescriptionCache::default(),
            sidebar_cache: UiDescriptionCache::default(),
            placed_sidebar_cache: UiDescriptionCache::default(),
            arrangement_cache: UiDescriptionCache::default(),
            drawn_clip_pictures: UiClipPictures::default(),
            clip_pictures_cache: UiDescriptionCache::default(),
            part_pictures: UiPartPictures::default(),
            foot_buttons_cache: UiDescriptionCache::default(),
            press: None,
            first_click: None,
            #[cfg(test)]
            record: crate::testing::record::UiWindowRecord::default(),
        }
    }

    /// What an input does: the window changes, and the engine is asked for what only it can do. A refusal shows until
    /// the next input. While the box is switched off, only the power button chosen again switches it back on.
    pub fn perform(&mut self, input: UiUserInput) -> Vec<UiEngineRequest> {
        self.forget_context();
        self.perform_input(input);
        self.end_gesture_left();
        // A pattern's page closed forgets its scroll, so that it opens again scrolled as a page newly opened.
        let trail = self.session.navigation.trail();
        self.pattern_scrolls.retain(|(visit, _)| trail.pages().any(|open| open.id == *visit));
        let requests = self.take_asked();
        #[cfg(test)]
        crate::testing::record::record_requests(&requests);
        requests
    }

    /// What the engine is asked for since last taken; before it quits the program, an export under way is cancelled and
    /// ends, so that no part of its file is left.
    fn take_asked(&mut self) -> Vec<UiEngineRequest> {
        let requests = std::mem::take(&mut self.asked);
        if requests.contains(&UiEngineRequest::Quit) {
            self.session.end_export();
        }
        requests
    }

    /// What an input does.
    fn perform_input(&mut self, input: UiUserInput) {
        if self.is_off {
            self.perform_while_off(&input);
            return;
        }
        // A press let go and the glass measured leave the status as the press before set it, so that a refusal of a row
        // clicked in a picker stays in sight.
        let is_let_go = matches!(&input, UiUserInput::Drag(step) if step.phase == UiDragPhase::End);
        if !is_let_go && !input.is_measure() {
            self.session.clear_status();
        }
        // A second click follows its first's letting go at once; any other input a person makes between them makes it
        // a click alone.
        if !is_let_go && !input.is_measure() && !matches!(input, UiUserInput::Pointer(_)) {
            self.first_click = None;
        }
        if input.is_press_on_glass() && !self.has_subwindow() {
            self.drop_row();
        }
        match input {
            UiUserInput::Key(stroke) => {
                if let Some(key) = key_of(&stroke) {
                    self.press(key, stroke.crossing());
                }
            }
            UiUserInput::Action(chosen) => self.act(chosen.action),
            UiUserInput::SecondClick(chosen) => self.act_on_second_click(chosen.action),
            UiUserInput::Legend(click) => self.click_legend(&click),
            UiUserInput::Pointer(press) => self.point(&press),
            UiUserInput::Outside(press) => self.press_outside(&press),
            UiUserInput::Region(UiRegionClick { region })
            | UiUserInput::ButtonRegion(UiRegionClick { region }) => self.click_region(region),
            UiUserInput::Drag(step) => self.drag(&step),
            UiUserInput::Text(entry) => self.type_into(&entry),
            UiUserInput::Dropped(UiDroppedFile { path }) => self.take_dropped(path),
            UiUserInput::Room(room) => self.room = Some(room),
            UiUserInput::TopBarRoom(room) => self.top_bar_room = room,
            UiUserInput::Rows(rows) => self.scroll_rows(rows),
            UiUserInput::Closing => self.quit(),
        }
    }

    /// A click on a region leaves what is open over the page, else gives the region the keys; it does nothing over a window
    /// of settings, which is still open only after a press on a button that leaves it so.
    fn click_region(&mut self, region: KeyRegion) {
        if self.session.has_settings_window() {
            return;
        }
        if self.has_subwindow() {
            self.leave_dialog();
        } else if region.is_in_sidebar() {
            self.session.navigation.click_sidebar(region);
        } else {
            self.session.navigation.give_keys(region);
        }
    }

    /// A row picked up on the page dropped where it was carried, by ENTER or by a press of the pointer on the glass;
    /// nothing where none is.
    pub(crate) fn drop_row(&mut self) {
        if let Some(outcome) = self.session.drop_row() {
            self.follow_outcome(outcome);
        }
    }

    /// What the window shows now, region by region; a region the same as when last described is left out, and the
    /// boot is described once, in the first.
    pub fn description(&mut self) -> UiWindowDescription {
        self.revision += 1;
        let (mut description, legend_rooms) =
            self.on_glass(|window| (window.describe_glass(), window.legend_rooms()));
        if self.has_page_window() {
            self.store_context();
        }
        let legend = self.legend(legend_rooms);
        description.legend = changed(&mut self.described.legend, legend);
        let subwindow = self.subwindow();
        description.subwindow = changed(&mut self.described.subwindow, subwindow);
        description.system_items_taken = system_items_taken(&self.dispatcher());
        #[cfg(test)]
        if !self.session.has_export() {
            let lights = self.on_glass(|window| window.lights());
            let pictures = self.part_pictures.requested_entries();
            self.record.write_description(&description, pictures, &lights);
        }
        description
    }

    /// What the window shows now, every region given whatever was described before, for a page that has not applied each
    /// description made.
    pub fn whole_description(&mut self) -> UiWindowDescription {
        self.described = UiDescribedRegions::default();
        self.part_pictures.forget_described();
        self.description()
    }

    /// Every region but the dialog open over the page, the legend, which names the keys of either, and the system's items
    /// taken, as the person is on the page.
    fn describe_glass(&mut self) -> UiWindowDescription {
        self.lay_out_drawing();
        self.store_context();
        let (page, page_cursor) = self.described_page();
        let clip_pictures = self.changed_clip_pictures();
        let part_pictures = self.changed_part_pictures();
        let sidebar = self.sidebar();
        let sidebar_cursor = self.sidebar_cursor(&sidebar);
        let drag = self.session.drag().map(|drag| describe_drag(drag, &page, &sidebar.list));
        let top_bar = self.top_bar();
        let context_bar = self.context_bar();
        let status = self.session.status().clone();
        let described = &mut self.described;
        described.set_revision = self.session.document.revision();
        described.export_progress = self.session.shown_progress().cloned();
        described.has_notice = self.session.notice().is_some();
        described.loading_plugins = self.session.playback.loading_plugins();
        let (page, page_cursor) = changed_cursor_region(&mut described.page, &page, page_cursor);
        let (sidebar, sidebar_cursor) =
            changed_cursor_region(&mut described.sidebar, &sidebar, sidebar_cursor);
        UiWindowDescription {
            revision: self.revision,
            top_bar: changed(&mut described.top_bar, top_bar),
            sidebar,
            sidebar_cursor,
            context_bar: changed(&mut described.context_bar, context_bar),
            page,
            clip_pictures,
            part_pictures,
            page_cursor,
            legend: None,
            subwindow: None,
            status: changed(&mut described.status, status),
            system_items_taken: Vec::new(),
            chord_keys: chord_keys(),
            boot: self.boot.take(),
            scroll: self.scroll.take(),
            drag,
        }
    }

    /// Whether the set, the status, an export's progress or which plugins are loading changed between inputs since the
    /// window was last described, or a notice opened, as where a plugin loaded or was refused or an audio input was
    /// unplugged, so that the page asks for its description again.
    pub(crate) fn is_changed_since_described(&self) -> bool {
        let told = self.described.status.as_ref().map(|status| status.text.as_str());
        self.described.set_revision != self.session.document.revision()
            || told != Some(self.session.status().text.as_str())
            || self.described.export_progress.as_ref() != self.session.shown_progress()
            || self.described.has_notice != self.session.notice().is_some()
            || self.described.loading_plugins != self.session.playback.loading_plugins()
    }

    /// The pictures of the patterns Arrange's clips show that are other than when last described, on Arrange; none
    /// elsewhere, where no clip is shown.
    fn changed_clip_pictures(&mut self) -> BTreeMap<String, ClipPicture> {
        if *self.page_address() != PageAddress::Arrange {
            return BTreeMap::new();
        }
        let (document, drawn) = (&self.session.document, &mut self.drawn_clip_pictures);
        let now = self
            .clip_pictures_cache
            .description(document.revision(), &(), || drawn.describe(document));
        let last = self.described.clip_pictures.replace(Arc::clone(&now));
        let is_new = |name: &String, picture: &ClipPicture| {
            last.as_ref().is_none_or(|last| last.get(name) != Some(picture))
        };
        if last.as_ref().is_some_and(|last| Arc::ptr_eq(last, &now)) {
            return BTreeMap::new();
        }
        let changed = now.iter().filter(|(name, picture)| is_new(name, picture));
        changed.map(|(name, picture)| (name.clone(), picture.clone())).collect()
    }

    /// Whether a picture of the instrument or the mixer whose page is shown is still being made.
    pub fn is_waiting_for_pictures(&self) -> bool {
        self.part_pictures.is_waiting()
    }

    /// What the parts of the instrument or the mixer whose page is shown show that is other than when last described;
    /// none on any other page, where no picture is made and no output measured.
    fn changed_part_pictures(&mut self) -> UiPicturesByPart {
        let document = &self.session.document;
        let object = self.session.navigation.trail().top().address.page_object(document.scope());
        let owner = object.and_then(|object| object.sound_owner(document.scope()));
        let changed = match owner {
            Some(owner) => self.part_pictures.describe_changed(document, owner),
            None => {
                self.part_pictures.leave();
                UiPicturesByPart::new()
            }
        };
        self.session.playback.show_output_of(document, self.part_pictures.output_owner());
        changed
    }

    /// The page as described, with what the window adds to it, built again only once the page laid out or what is
    /// added changes, and its cursor apart, so that a move of the cursor copies nothing.
    fn described_page(&self) -> (Arc<UiPageDescription>, UiPageCursor) {
        let additions = self.page_additions();
        let (laid_out, page) = self.laid_out_page();
        let described = if laid_out.visit.address == PageAddress::StressTable {
            Arc::new(additions.added_to(&page))
        } else {
            let revision = self.session.document.revision();
            let shown = (laid_out, additions.clone());
            self.described_page_cache.description(revision, &shown, || additions.added_to(&page))
        };
        // One cursor in the whole window, where the keys are: the page's and the sidebar list's show only while the
        // keys are in their region, and under a subwindow what it opened from still shows its cursor.
        let is_shown = self.session.navigation.region() == KeyRegion::Page;
        let cursor = UiPageCursor { target: self.describe_page().cursor().filter(|_| is_shown) };
        (described, cursor)
    }

    /// What the window adds to the page its look describes: a details page's own buttons, the one the keys' cursor is
    /// on, and the faces of its buttons that show a global setting; Arrange's corner's button.
    fn page_additions(&self) -> UiPageAdditions {
        match self.describe_page().as_ref() {
            UiPageDescription::Details(details) => UiPageAdditions::Details {
                buttons: self.page_buttons(),
                button_cursor: (self.session.navigation.region() == KeyRegion::PageButtons)
                    .then(|| self.bar_action(KeyRegion::PageButtons))
                    .flatten(),
                faces: self.mark_faces(),
                loading: self.loading_plugins(details),
                foot_buttons: self.foot_availability(details),
                field_buttons: self.field_buttons(details),
            },
            UiPageDescription::Arrange(_) => UiPageAdditions::Arrange {
                song_settings: action_button(&self.dispatcher(), Command::SongSettings),
            },
            UiPageDescription::List(_) => UiPageAdditions::List,
        }
    }

    /// The Plugin fields of a details page's chosen tab, and of its tiles that show their settings, and its tiles, whose
    /// plugin is loading, each with the plugin's name, as the session says.
    fn loading_plugins(&self, details: &UiDetailsDescription) -> Vec<(UiTargetId, String)> {
        let on_field = |field: &UiFieldDescription| {
            let (rows, setting) = field.subject.as_ref().and_then(UiFieldSubject::row)?;
            Some((field.target, self.session.plugin_loading_on_field(&rows.address(), setting)?))
        };
        let on_tile =
            |tab: &UiTabLabel| Some((tab.target, self.session.plugin_loading_on_tab(tab.name?)?));
        let fields = details.column_fields().chain(details.tile_fields()).filter_map(on_field);
        fields.chain(details.tabs.labels.iter().filter_map(on_tile)).collect()
    }

    /// The availability of each button among the fields of a details page, above its tabs, on its chosen tab and on its
    /// tiles that show their settings, by its field: its command's where it is.
    fn field_buttons(&self, details: &UiDetailsDescription) -> Vec<(UiTargetId, Availability)> {
        let availability = |field: &UiFieldDescription| match (&field.control, field.id()) {
            (UiFieldControl::Button { button }, Some(place)) => {
                Some((field.target, self.field_button_availability(button.action, place)))
            }
            _ => None,
        };
        let on_tabs = details.column_fields().chain(details.tile_fields());
        details.fields_above_tabs().chain(on_tabs).filter_map(availability).collect()
    }

    /// The availability of each button that is a place of the page where the person is, one the command's table hides
    /// shown dim, since its place on the page does not change.
    fn foot_availability(&self, details: &UiDetailsDescription) -> Vec<(Command, Availability)> {
        let shown = |command: Command| match self.availability(command) {
            Availability::Hidden => Availability::Disabled,
            availability => availability,
        };
        details
            .placed_buttons()
            .map(|placed| (placed.button.action, shown(placed.button.action)))
            .collect()
    }

    /// The sidebar's cursors and its foot's buttons as described: the region of it the keys are in, and its list's
    /// cursor only while the keys are on the list, the row whose page is shown having its dot.
    fn sidebar_cursor(&self, sidebar: &UiSidebarDescription) -> UiSidebarCursor {
        let region = self.session.navigation.region();
        UiSidebarCursor {
            keys_in: region.is_in_sidebar().then_some(region),
            cursor: sidebar.list.cursor.filter(|_| region == KeyRegion::List),
            chosen: self.shown_sidebar_row(sidebar),
            buttons: self.foot_buttons(),
            foot_cursor: (region == KeyRegion::Foot)
                .then(|| self.bar_action(KeyRegion::Foot))
                .flatten(),
        }
    }

    /// The sidebar's row whose page is the one on the glass, opened from the sidebar, which is lit wherever the list's
    /// cursor is; none where the list shows no such row.
    fn shown_sidebar_row(&self, sidebar: &UiSidebarDescription) -> Option<UiTargetId> {
        let shown_page = self.session.navigation.trail().top();
        let PageAddress::Item { mode, name } = &shown_page.address else {
            return None;
        };
        let place = Focus::Row(ListRowId::new(name));
        let is_listed = shown_page.is_row_opened() && *mode == self.shown_mode();
        is_listed.then(|| UiTargetTable::of(sidebar.list.places()).target(&place)).flatten()
    }

    /// The pattern shown and how; none on any other page.
    pub(crate) fn shown_pattern(&self) -> Option<pattern::UiShownPattern> {
        pattern::shown_pattern(&self.session.document, self.session.navigation.trail().top())
    }

    fn top_bar(&self) -> UiTopBarDescription {
        let dispatcher = self.dispatcher();
        let shown = self.shown_top_bars();
        let buttons_of = |bar: Bar| match shown.contains(&bar) {
            true => bar_buttons(&dispatcher, &[bar]),
            false => Vec::new(),
        };
        UiTopBarDescription {
            is_off: self.is_off,
            set_buttons: buttons_of(TOP_BAR_SET),
            set_name: self.set_name(),
            save_button: buttons_of(TOP_BAR_SAVE).pop(),
            global_button: buttons_of(TOP_BAR_GLOBAL).pop(),
            file_buttons: buttons_of(TOP_BAR_FILES),
            song: self.current_song(&buttons_of(TOP_BAR_SONG)),
            list_buttons: buttons_of(TOP_BAR_LISTS),
            program_buttons: buttons_of(TOP_BAR_PROGRAM),
            play_buttons: buttons_of(TOP_BAR_PLAY),
            cursor: (self.session.navigation.region() == KeyRegion::TopBar)
                .then(|| self.bar_action(KeyRegion::TopBar))
                .flatten(),
            glass_color: self.session.document.global().get(&GLASS_COLOR),
            type_size_percent: self.type_size(),
        }
    }

    fn current_song(&self, buttons: &[UiBarButton]) -> UiCurrentSong {
        let button_of =
            |action: Command| buttons.iter().find(|button| button.action == action).cloned();
        let document = &self.session.document;
        UiCurrentSong {
            page_button: button_of(Command::SongSettings),
            name: document.current_song_name().to_string(),
            songs_button: button_of(Command::Songs),
            tempo_text: tempo_text(document.song()),
            tempo_button: button_of(Command::Tempo),
        }
    }

    /// The bars of the top bar that the window has room for, from its left.
    pub fn shown_top_bars(&self) -> Vec<Bar> {
        let is_shown = |bar: &Bar| self.top_bar_room.has_program_buttons || *bar != TOP_BAR_PROGRAM;
        TOP_BAR_ORDER.into_iter().filter(is_shown).collect()
    }

    /// The bars of the page's own buttons under its tab box, Copy and Delete only where the page is of an item that
    /// takes either.
    fn page_bars(&self) -> Vec<Bar> {
        let is_edited = ITEM_EDITS.iter().any(|edit| self.page_offers(edit.kind));
        let is_used = |bar: &Bar| *bar != ITEM_BUTTONS || is_edited;
        self.laid_out_page().1.bars().iter().map(|bar| **bar).filter(is_used).collect()
    }

    /// Every button of a bar of buttons the keys reach, from its left: the top bar's, the sidebar's foot's or the
    /// page's own; none in any other region.
    fn bar_actions(&self, region: KeyRegion) -> Vec<Command> {
        let buttons = match region {
            KeyRegion::TopBar => bar_buttons(&self.dispatcher(), &self.shown_top_bars()),
            KeyRegion::Foot => self.foot_buttons(),
            KeyRegion::PageButtons => self.page_buttons(),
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
    /// along its buttons, stopping at either end, but Right from the foot's last going on to the page; Down from the top
    /// bar gives the keys to the line over the page, Up from the foot back to the sidebar's list and Up from the page's
    /// buttons back to the page; ENTER presses the button under the cursor, as a click does. From the page's buttons at
    /// the end of the line above its tabs, Left from the first goes back to that line, Down to what is under the line and
    /// Up to the line over the page.
    fn press_on_bar(&mut self, key: Key) {
        let region = self.session.navigation.region();
        let last = self.bar_actions(region).len().saturating_sub(1);
        let is_above_tabs = region == KeyRegion::PageButtons && self.has_buttons_above();
        let navigation = &mut self.session.navigation;
        let at = navigation.bar_cursor(region).min(last);
        let is_top_bar = region == KeyRegion::TopBar;
        let is_foot = region == KeyRegion::Foot;
        match key {
            Key::Left if at == 0 && is_above_tabs => navigation.give_keys(KeyRegion::Page),
            Key::Up if is_above_tabs => self.enter_context_bar(),
            Key::Down if is_above_tabs => {
                navigation.give_keys(KeyRegion::Page);
                self.press_on_page(key);
            }
            Key::Left => navigation.set_bar_cursor(region, at.saturating_sub(1)),
            Key::Right if at < last => navigation.set_bar_cursor(region, at + 1),
            Key::Right if is_foot => self.session.navigation.give_keys(KeyRegion::Page),
            Key::Up if is_foot => self.leave_sidebar_foot_upward(),
            Key::Up if !is_top_bar => self.session.navigation.give_keys(KeyRegion::Page),
            Key::Down if is_top_bar => self.enter_context_bar(),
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
    /// The lights, and where the play head stands across the page's drawing as last described.
    pub fn lights(&self) -> UiLightReport {
        let shown = self.session.navigation.trail().top();
        let pattern = shown.shown_pattern(self.session.document.scope());
        let page = self.describe_page();
        let drawing = match page.as_ref() {
            UiPageDescription::Details(details) => details.grid.as_ref().map(|grid| &grid.drawing),
            UiPageDescription::Arrange(_) | UiPageDescription::List(_) => None,
        };
        let span = drawing.and_then(|drawing| drawing.play_head);
        let overview = drawing.and_then(|drawing| drawing.overview_play_head);
        let played = UiPatternPlayHead { pattern: pattern.as_deref(), span, overview };
        UiLightReport::of(&self.session, &self.arrangement(), played)
    }

    /// The page shown, as its look describes it, its cursor where the visit puts it: the one place a page's
    /// description comes from, laid out again only once the set or the visit changes, or the cursor goes on or
    /// off a drawing, so that any other move of the cursor only places it; the stress table, which shows the window's
    /// revision, every time.
    pub(crate) fn describe_page(&self) -> Arc<UiPageDescription> {
        let shown = self.shown_visit();
        if shown.visit.address == PageAddress::StressTable {
            return Arc::new(self.build_placed_page(&shown));
        }
        let revision = self.session.document.revision();
        let (_, page) = self.laid_out_page();
        let cursor = shown.visit.cursor.as_ref();
        self.placed_page_cache.description(revision, &shown, || with_cursor(&page, cursor))
    }

    /// The page shown as its look lays it out, before its cursor is placed but on a drawing, which draws its own, with the
    /// visit it is laid out from; the stress table, which shows the window's revision, laid out every time.
    fn laid_out_page(&self) -> (UiShownVisit, Arc<UiPageDescription>) {
        let mut laid_out = self.shown_visit();
        laid_out.visit.cursor.take_if(|place| *place != Focus::GridCell);
        if laid_out.visit.address == PageAddress::StressTable {
            let page = Arc::new(self.build_page(&laid_out));
            return (laid_out, page);
        }
        let revision = self.session.document.revision();
        let page = self.page_cache.description(revision, &laid_out, || self.build_page(&laid_out));
        (laid_out, page)
    }

    /// What the page's cursor is on: the place the visit puts it, where the page shows that place, or where the page's
    /// own description puts it where the visit puts it nowhere.
    pub(crate) fn page_cursor_place(&self) -> Option<Focus> {
        match self.session.navigation.trail().top().cursor.as_ref() {
            Some(place) => self.page_targets().target(place).map(|_| place.clone()),
            None => self.laid_out_page().1.cursor_place(),
        }
    }

    /// The page shown, described now, its cursor where the visit puts it.
    fn build_placed_page(&self, shown: &UiShownVisit) -> UiPageDescription {
        with_cursor(&self.build_page(shown), shown.visit.cursor.as_ref())
    }

    /// The page on top as the window shows it, in the room the glass has, with its pattern's drawing scrolled.
    fn shown_visit(&self) -> UiShownVisit {
        let visit = self.session.navigation.trail().top().clone();
        let (scroll, scale_flyout) = (self.pattern_scroll(), self.session.scale_flyout());
        UiShownVisit { visit, room: self.room, scroll, scale_flyout }
    }

    /// Arrange and the song's length, worked out again only once the set changes.
    fn arrangement(&self) -> Arc<UiArrangement> {
        let revision = self.session.document.revision();
        self.arrangement_cache
            .description(revision, &(), || describe_arrange(&self.session.document))
    }

    /// The page shown, described now, its cursor where the page's own description puts it.
    fn build_page(&self, shown: &UiShownVisit) -> UiPageDescription {
        if let Some(live) = describe_live_page(&self.session.document, shown) {
            return UiPageDescription::Details(Box::new(live));
        }
        match shown.visit.address {
            PageAddress::StressTable => {
                UiPageDescription::List(describe_stress_table(self.revision))
            }
            _ => UiPageDescription::Arrange(Box::new(self.arrangement().arrange.clone())),
        }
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

    /// The sidebar as it shows now, filtered, its cursor on its row; its foot's buttons are the description's. Its rows
    /// are built again only once the set, the mode, the filter or a folded group changes, and its cursor placed on them
    /// again only once those or the cursor change.
    pub(crate) fn sidebar(&self) -> Arc<UiSidebarDescription> {
        let state = self.session.navigation.sidebar();
        let revision = self.session.document.revision();
        let shown = state.shown();
        let placing: UiSidebarPlacing = (shown.clone(), state.cursor.clone());
        self.placed_sidebar_cache.description(revision, &placing, || {
            let rows = self
                .sidebar_cache
                .description(revision, &shown, || describe_sidebar(&self.session.document, state));
            let mut sidebar = UiSidebarDescription::clone(&rows);
            place_cursor(&mut sidebar.list, state);
            sidebar
        })
    }

    /// What the sidebar's list's cursor is on, where the list shows it.
    pub(crate) fn sidebar_cursor_place(&self) -> Option<Focus> {
        let cursor = self.session.navigation.sidebar().cursor.clone();
        self.sidebar().list.cursor.and(cursor)
    }

    /// Show the page's tab a step back or on from the one shown, past either end round to the other, the cursor where
    /// the tab opens; nothing on a page without tabs.
    pub(crate) fn show_tab_beside(&mut self, by: isize) {
        let page = self.describe_page();
        let UiPageDescription::Details(details) = &*page else { return };
        if show_tab_round(details, self.session.navigation.trail_mut().top_mut(), by) {
            self.open_cursor();
        }
    }

    /// The cursor put where the page shown opens, in a pattern's drawing where it opens on one.
    fn open_cursor(&mut self) {
        self.session.navigation.trail_mut().top_mut().cursor = self.opening_place();
        self.land_in_drawing();
    }

    /// Where the cursor is as the page shown opens: on its tab or its first field; else where its description puts it.
    fn opening_place(&self) -> Option<Focus> {
        let page = self.describe_page();
        page.first_place().or_else(|| page.cursor_place())
    }

    /// Open or close what the cursor is on where the keys are: the box of a button under a pattern's notes, or a group of
    /// the sidebar's list; false where it is on neither.
    pub(crate) fn open_or_close_section(&mut self) -> bool {
        match self.section_under_cursor() {
            Some(Focus::BoxButton(section)) => {
                let Some(shown) = self.shown_pattern() else { return false };
                let view = shown.page(&self.session.document).with_box_switched(section);
                self.session.navigation.trail_mut().top_mut().pattern = view;
                true
            }
            Some(Focus::Group(group)) => {
                self.session.navigation.sidebar_mut().open_or_close(group);
                true
            }
            _ => false,
        }
    }

    /// What opens and closes under the cursor where the keys are: the button of a box under a pattern's notes, or the
    /// heading of a group of the sidebar's list; none on anything else.
    pub(crate) fn section_under_cursor(&self) -> Option<Focus> {
        let place = match self.key_scope() {
            KeyScope::Page => self.page_cursor_place(),
            KeyScope::SidebarList => self.sidebar_cursor_place(),
            KeyScope::Dialog | KeyScope::CarriedRow | KeyScope::Filter | KeyScope::Bar => None,
        };
        place.filter(|place| matches!(place, Focus::BoxButton(_) | Focus::Group(_)))
    }

    /// The power button, which is only a cosmetic simulation (3402 A): the box's look switches off, the page playing
    /// its shutdown and leaving the glass dark; the program runs on, never quits nor asks about saving, and the set is
    /// unchanged.
    pub(crate) fn power_off(&mut self) {
        self.is_off = true;
    }

    /// What an input does while the box is off, the power button being only a cosmetic simulation: the power button
    /// chosen again, as the page chooses it on a person's key or click, switches the box back on, the page playing its
    /// boot; the window's close button closes as it always does, the box switched on so that a question about unsaved
    /// changes is seen; every other input does nothing, so that the box never switches on by itself.
    fn perform_while_off(&mut self, input: &UiUserInput) {
        match input {
            UiUserInput::Action(UiChosenAction { action: Command::Power }) => self.is_off = false,
            UiUserInput::Closing => {
                self.is_off = false;
                self.quit();
            }
            UiUserInput::TopBarRoom(room) => self.top_bar_room = *room,
            _ => {}
        }
    }

    /// Whether there is anything to close: a drag under way, a subwindow, or a page over Arrange.
    pub(crate) fn can_go_back(&self) -> bool {
        self.has_subwindow() || self.can_go_back_on_page()
    }

    /// The same as if no dialog were open: a drag under way, or a page over Arrange.
    fn can_go_back_on_page(&self) -> bool {
        self.session.is_dragging() || *self.page_address() != PageAddress::Arrange
    }

    /// Close every page over Arrange.
    pub(crate) fn show_arrange(&mut self) {
        self.session.navigation.show_page(ARRANGE_PLACE);
    }

    /// The line over the page: the llama, the places of what belongs to the page shown, and the keys' cursor on one of
    /// them while the keys are on the line.
    pub(crate) fn context_bar(&self) -> UiContextBarDescription {
        let navigation = &self.session.navigation;
        let places = describe_places(navigation.trail(), self.session.document.scope());
        let cursor = navigation.bar_cursor(KeyRegion::ContextBar).min(places.len());
        UiContextBarDescription {
            visit: navigation.trail().top().id,
            llama: action_button(&self.dispatcher(), Command::BackToArrange),
            llama_word: MSG_WINDOW_HOME.to_string(),
            is_on_arrange: *self.page_address() == PageAddress::Arrange,
            places,
            cursor: (navigation.region() == KeyRegion::ContextBar).then_some(cursor),
        }
    }

    /// The thing that a place of the line over the page under a target names; none for another target.
    fn context_cell(&self, target: UiTargetId) -> Option<ContextCell> {
        cell_of(self.session.navigation.trail(), self.session.document.scope(), target)
    }

    /// Show the page of what a cell of the line over the page names, as a person left it, the keys going to it.
    fn open_context_cell(&mut self, cell: ContextCell) {
        self.open_as(PageOpening::new(cell.address, PageOpener::ContextCell));
    }

    /// Give the keys to the line over the page, their cursor on the cell of the page shown, or on the llama where it has
    /// none.
    fn enter_context_bar(&mut self) {
        let cells = self.context_bar().places;
        let shown = cells.iter().position(|cell| cell.is_shown);
        self.session
            .navigation
            .set_bar_cursor(KeyRegion::ContextBar, shown.map_or(LLAMA_PLACE, |at| at + 1));
        self.session.navigation.give_keys(KeyRegion::ContextBar);
    }

    /// A key on the line over the page: Left and Right move the cursor along the llama and the cells, stopping at either
    /// end; Up goes on to the top bar and Down to the page; ENTER does what a click there does.
    fn press_on_context_bar(&mut self, key: Key) {
        let targets: Vec<UiTargetId> =
            self.context_bar().places.iter().map(|cell| cell.target).collect();
        let navigation = &mut self.session.navigation;
        let at = navigation.bar_cursor(KeyRegion::ContextBar).min(targets.len());
        match key {
            Key::Left => navigation.set_bar_cursor(KeyRegion::ContextBar, at.saturating_sub(1)),
            Key::Right => {
                navigation.set_bar_cursor(KeyRegion::ContextBar, (at + 1).min(targets.len()));
            }
            Key::Up => navigation.give_keys(KeyRegion::TopBar),
            Key::Down => navigation.give_keys(KeyRegion::Page),
            Key::Enter if at == LLAMA_PLACE => self.act(Command::BackToArrange),
            Key::Enter => {
                let cell = targets.get(at - 1).and_then(|target| self.context_cell(*target));
                if let Some(cell) = cell {
                    self.open_context_cell(cell);
                }
            }
            _ => {}
        }
    }

    /// A key: the action it does here, where one takes it; else, unless a subwindow is open, the sidebar's, a bar's or
    /// the page's own move, Up where the page's cursor has nothing above it giving the keys to the line over the page and
    /// the arrow that leads to the page's own buttons to them, where it has any, Down off the end of the sidebar's list to
    /// its foot's buttons; and, pressed fresh, Left where the page's cursor has nothing to its left giving the keys back
    /// to the open sidebar where they were, and Right where the sidebar's has nothing to its right giving them to the page
    /// (1454 A). No arrow leaves a page in a window of settings.
    fn press(&mut self, key: Key, crossing: UiEdgeCrossing) {
        if let Some(command) = self.dispatcher().command_for(key) {
            return perform(self, command, Some(key));
        }
        match self.key_scope() {
            KeyScope::Dialog => self.press_in_dialog(key),
            // A row picked up takes no key but its commands'.
            KeyScope::CarriedRow => {}
            KeyScope::Bar if self.session.navigation.region() == KeyRegion::ContextBar => {
                self.press_on_context_bar(key);
            }
            KeyScope::Bar => self.press_on_bar(key),
            KeyScope::Filter => self.press_in_filter(key),
            KeyScope::SidebarList if key == Key::Enter => self.open_sidebar_row(),
            KeyScope::SidebarList => match sidebar_step(&self.sidebar().list, key) {
                UiPageMove::Cursor(place) => self.browse_sidebar(place),
                _ if key == Key::Up => self.session.navigation.give_keys(KeyRegion::Filter),
                _ if key == Key::Down && !self.bar_actions(KeyRegion::Foot).is_empty() => {
                    self.session.navigation.give_keys(KeyRegion::Foot);
                }
                _ if key == Key::Right && crossing == UiEdgeCrossing::Crosses => {
                    self.session.navigation.give_keys(KeyRegion::Page);
                }
                _ => {}
            },
            KeyScope::Page => {
                if !self.press_on_page(key) && !self.has_page_window() {
                    self.leave_page(key, crossing);
                }
            }
        }
    }

    /// An arrow with nothing more that way on the page: Up gives the keys to the line over the page, the arrow that
    /// leads to the page's own buttons to them, and Left, pressed fresh, to the open sidebar.
    fn leave_page(&mut self, key: Key, crossing: UiEdgeCrossing) {
        match key {
            Key::Up => self.enter_context_bar(),
            _ if self.is_toward_page_buttons(key) => {
                self.session.navigation.set_bar_cursor(KeyRegion::PageButtons, 0);
                self.session.navigation.give_keys(KeyRegion::PageButtons);
            }
            Key::Left if crossing == UiEdgeCrossing::Crosses => self.return_to_sidebar(),
            _ => {}
        }
    }

    /// Whether an arrow with nothing more that way on the page leads to the page's own buttons, where it has any: Right
    /// from the line above the tabs where they are at its end, else Down.
    fn is_toward_page_buttons(&self, key: Key) -> bool {
        let page = self.describe_page();
        let is_toward = match page.as_ref() {
            UiPageDescription::Details(details) if details.has_buttons_above() => {
                key == Key::Right && details.is_cursor_above_tabs()
            }
            _ => key == Key::Down,
        };
        is_toward && !self.bar_actions(KeyRegion::PageButtons).is_empty()
    }

    /// Whether the page's buttons are at the end of the line above its tabs.
    fn has_buttons_above(&self) -> bool {
        let page = self.describe_page();
        matches!(page.as_ref(), UiPageDescription::Details(details) if details.has_buttons_above())
    }

    /// A key on what the page's cursor is on: a pattern's drawing, a chord's lists, a setting's own editor, or the page;
    /// whether it did anything there.
    pub(crate) fn press_on_page(&mut self, key: Key) -> bool {
        self.press_on_pattern(key)
            || self.session.press_on_chord(key)
            || self.press_on_own_editor(key)
            || self.perform_on_page(&UiPageInput::Key(key))
    }

    /// A key in the sidebar's filter box: Down goes to the list.
    fn press_in_filter(&mut self, key: Key) {
        if key == Key::Down {
            self.session.navigation.give_keys(KeyRegion::List);
            self.enter_sidebar_list();
        }
    }

    /// An action chosen from the menu bar or pressed as a button, done where it acts, as its key does: an active one,
    /// such as Play while playing, turned off (2713 A).
    fn act(&mut self, id: Command) {
        if self.can_act(id) {
            perform(self, id, None);
        }
    }

    fn act_on_second_click(&mut self, id: Command) {
        if self.can_act(id) {
            perform_second_click(self, id, None);
        }
    }

    /// A click on an entry of the legend does what its key does at that moment.
    fn click_legend(&mut self, click: &UiLegendClick) {
        if !self.can_act(click.action) {
            return;
        }
        let key = self.dispatcher().legend_key(click.action);
        match click.clicks {
            UiClickCount::Single => perform(self, click.action, key),
            UiClickCount::Double => perform_second_click(self, click.action, key),
        }
    }

    /// A click with the main button while a dialog is shown goes to the session's dialog at the place of it under the
    /// pointer (`dialog_spot`), any reply it gives answering the prompt; with the secondary button it does nothing.
    /// A click with the main button: on a cell of the line over the page it shows that cell's page as a person left it; on
    /// the sidebar's list it moves the sidebar's cursor, showing the row's page as Up and Down there do, a double-click
    /// doing what ENTER does, and sends keys there; on the page it reaches the page, and sends keys there, as the arrows
    /// had moved the cursor to what was clicked, once the press is let go unmoved where a drag can start from that place,
    /// so that a drag leaves the page as it is. On a cell of a pattern's drawing either button does what the session says
    /// a press there does; on a place of the page the secondary button does what the page says
    /// (`press_page_with_secondary`), and anywhere else nothing.
    fn point(&mut self, press: &UiPointerPress) {
        if self.is_second_click_let_be(press) {
            return;
        }
        let is_main = press.button == UiPointerButton::Main;
        if self.has_subwindow() {
            let reply = is_main.then(|| self.session.click_in_dialog(self.dialog_spot(press)));
            if let Some(reply) = reply.flatten() {
                self.answer_prompt(reply);
            }
            return;
        }
        // The preview of a scale is a gesture of its own, which the press's would end.
        if self.click_on_chord(press) {
            self.session.navigation.give_keys(KeyRegion::Page);
            return;
        }
        // What the press changes on the page, dragged or not, is one undo step, made as it is let go.
        self.session.begin_gesture(GestureOwner::Press);
        if self.click_on_pattern(press) || self.click_on_own_editor(press) {
            self.session.navigation.give_keys(KeyRegion::Page);
            return;
        }
        if !is_main {
            self.press_page_with_secondary(press.target);
            return;
        }
        if let Some(cell) = self.context_cell(press.target) {
            self.open_context_cell(cell);
        } else if let Some(heading) = self.sidebar().list.marked_group(press.target) {
            self.press_sidebar_mark(heading, press.clicks);
        } else if let Some(place) = self.sidebar_place(press.target) {
            self.press_sidebar_row(place, press.clicks);
        } else if let Some(place) = self.play_button_place(press.target) {
            self.session.navigation.give_keys(KeyRegion::Page);
            // The second click of a double click would stop what the first one started.
            if press.clicks == UiClickCount::Single {
                self.press_play_button(place);
            }
        } else if let Some(place) = self.page_place(press.target) {
            self.press_page_place(place, press.clicks);
        }
    }

    /// A press with the main button on a place of the page: the keys go there, and the page does what a click there
    /// does, at once, or, for a single press on a place a drag starts from, once it is let go unmoved, the cursor
    /// going there at the press; a tab, whose tile a drag may start from, is shown at once.
    fn press_page_place(&mut self, place: Focus, clicks: UiClickCount) {
        let origin = self.page_origin(place.clone());
        let waits_for_release =
            clicks == UiClickCount::Single && origin.can_carry() && !matches!(place, Focus::Tab(_));
        if clicks == UiClickCount::Single {
            self.begin_press(origin);
        }
        self.session.navigation.give_keys(KeyRegion::Page);
        if waits_for_release {
            self.session.navigation.trail_mut().top_mut().cursor = Some(place);
        } else {
            self.perform_on_page(&UiPageInput::Click(place, clicks));
        }
    }

    /// A press of the secondary button on a target: on a place of the page, nothing open over it, the page does what
    /// it does with such a click, the keys going there where it did anything (2550 B: on a field, what Bksp does).
    fn press_page_with_secondary(&mut self, target: UiTargetId) {
        let Some(place) = self.page_place(target) else {
            return;
        };
        if self.perform_on_page(&UiPageInput::SecondaryClick(place)) {
            self.session.navigation.give_keys(KeyRegion::Page);
        }
    }

    /// A press on a row of the sidebar's list: its cursor goes there, and the row's page shows once the press is let
    /// go unmoved, so that a drag from the row leaves the page as it is; two clicks open the row's page. One click on a
    /// group's heading's name only puts the cursor there, and a double click renames the group, as N does (3438 A).
    fn press_sidebar_row(&mut self, place: Focus, clicks: UiClickCount) {
        self.session.navigation.click_sidebar(KeyRegion::List);
        self.session.navigation.sidebar_mut().cursor = Some(place.clone());
        if matches!(place, Focus::Group(_)) {
            if clicks == UiClickCount::Double {
                self.act(Command::RenameGroup);
            }
            return;
        }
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

    /// A press on the mark of a group's heading: the cursor goes to the heading, which one click folds or opens, as
    /// ENTER does there (3438 A), the second click of a double click let be.
    fn press_sidebar_mark(&mut self, heading: Focus, clicks: UiClickCount) {
        self.session.navigation.click_sidebar(KeyRegion::List);
        self.session.navigation.sidebar_mut().cursor = Some(heading);
        if clicks == UiClickCount::Single {
            self.act(Command::OpenOrCloseSection);
        }
    }

    /// Text typed into a box: the sidebar's filter, or a dialog's box, such as a file's name.
    fn type_into(&mut self, entry: &UiTextEntry) {
        if entry.target == self.sidebar().filter {
            self.session.navigation.sidebar_mut().type_filter(&entry.text);
        } else if entry.target == UiTargetId(UiTargetRange::TextBox.first()) {
            self.session.type_in_dialog(&entry.text);
        }
    }

    /// Open the set's page on a tab of a name over the page shown, the keys going to it.
    fn open_set_page_on(&mut self, name: TabName) {
        let tab = Some(name);
        if *self.page_address() == PageAddress::SetFile {
            self.session.navigation.trail_mut().top_mut().show_tab(tab);
            self.open_cursor();
        } else {
            let opening = PageOpening::new(PageAddress::SetFile, PageOpener::Command);
            self.open_as(PageOpening { tab, ..opening });
        }
    }

    /// The set's file name, as the top bar shows it.
    /// The open set's file name, as the text UI shows it; its word for no file where the set has none yet.
    pub(crate) fn set_name(&self) -> String {
        let name = self.session.document.file_name();
        name.unwrap_or_else(|| MSG_NO_FILE_CRUMB.to_string())
    }

    /// Open the page of the sidebar's row under its cursor, over the page shown, where the row has one, a pattern's
    /// Listen playing going on with the pattern shown (3550 A).
    fn open_sidebar_row(&mut self) {
        if let Some(row) = self.sidebar_row() {
            self.open_as(PageOpening::new(row, PageOpener::SidebarRow));
        }
    }

    /// The page of the sidebar's row under its cursor; none on a group's heading.
    fn sidebar_row(&self) -> Option<PageAddress> {
        let Some(Focus::Row(row)) = self.sidebar_cursor_place() else {
            return None;
        };
        Some(PageAddress::Item { mode: self.shown_mode(), name: row.name().to_string() })
    }

    /// The page J opens from what the cursor is on where the keys are: the sidebar's row's, or a clip's pattern; none
    /// where the cursor is on nothing with a page.
    pub(crate) fn jump_target(&self) -> Option<PageAddress> {
        match self.key_scope() {
            KeyScope::SidebarList => self.sidebar_row(),
            KeyScope::Page => {
                let cursor = self.page_cursor_place();
                self.page_address().jump_target(self.session.document.song(), cursor.as_ref())
            }
            KeyScope::Dialog | KeyScope::CarriedRow | KeyScope::Filter | KeyScope::Bar => None,
        }
    }

    /// Open the page J opens, over the page shown, the keys going to it.
    pub(crate) fn jump(&mut self) {
        if let Some(address) = self.jump_target() {
            self.open_with_keys(address);
        }
    }

    /// Open the set's page on the current song's first tab over the page shown.
    pub(crate) fn open_song_settings(&mut self) {
        self.open_set_page_on(tabs::SONG_INFO);
    }

    /// Open a page, where the set has what it shows, the keys going to it.
    pub(in crate::window) fn open_with_keys(&mut self, address: PageAddress) {
        self.open_as(PageOpening::new(address, PageOpener::Command));
    }

    /// Show the mode before or after the one shown, by its buttons' order, stopping at either end; the first where none
    /// is shown yet.
    pub(crate) fn step_mode(&mut self, by: isize) {
        let modes = SidebarMode::ALL;
        let shown = modes.iter().position(|mode| *mode == self.shown_mode());
        let last = modes.len().saturating_sub(1);
        let at = shown.map_or(0, |at| at.saturating_add_signed(by).min(last));
        if let Some(mode) = modes.get(at) {
            self.open_list(*mode);
        }
    }

    /// Open a mode's list in the sidebar, the keys going to it. Where the page shown was opened from a row of a list, the
    /// item that this list comes back to shows in its place, as a click on its row shows it, though the search or a
    /// folded group hides the row; where the list is empty, the page closes.
    pub(crate) fn open_list(&mut self, mode: SidebarMode) {
        self.session.navigation.open_sidebar(mode);
        if !self.session.navigation.trail().top().is_row_opened() {
            return;
        }
        let Some(name) = self.session.item_to_reopen(mode) else {
            self.session.navigation.close_page();
            return;
        };
        self.session.navigation.click_sidebar(KeyRegion::List);
        self.session.navigation.sidebar_mut().cursor = Some(Focus::Row(ListRowId::new(&name)));
        self.show_browsed_page(PageAddress::Item { mode, name });
    }

    /// Open a page over the others, on its first tab, the keys staying where they are; whether it opened.
    pub(crate) fn open(&mut self, address: PageAddress) -> bool {
        self.open_as(PageOpening::new(address, PageOpener::Link))
    }

    /// Open a page as the session opens it, its cursor on its first place where it is new, and a pattern's Listen playing
    /// gone on with where what opened the page goes on with it (3550 A); whether it opened.
    pub(in crate::window) fn open_as(&mut self, opening: PageOpening) -> bool {
        let by = opening.by;
        let is_opened = self.session.open_page(opening);
        if !is_opened {
            return false;
        }
        let is_new = self.session.navigation.trail().top().cursor.is_none();
        if by != PageOpener::ContextCell || is_new {
            self.open_cursor();
        }
        if by.is_going_on_listening() {
            self.session.listen_to_shown_pattern();
        }
        true
    }

    /// A field's picker opened under it, a setting's choices read as it opens, so that a list from outside the set,
    /// such as the computer's MIDI inputs, is the one that is there now; the page's choices for any other field. It opens
    /// on the plugin that is loading for a Plugin field, as the field shows it.
    fn open_field_picker(&mut self, name: FieldId, choices: FieldPicker) {
        let subject = self.field_subject(&name);
        let loading = subject.as_ref().and_then(UiFieldSubject::row).and_then(|(rows, setting)| {
            self.session.plugin_loading_on_field(&rows.address(), setting)
        });
        let mut choices = subject
            .as_ref()
            .and_then(|subject| self.field_row(subject))
            .filter(|row| row.choices.is_some())
            .map_or(choices, |row| FieldPicker::of(&row));
        let place = loading
            .and_then(|name| choices.keys.iter().position(|key| key.as_ref() == Some(&name)));
        choices.current = place.unwrap_or(choices.current);
        let rows = subject.and_then(|subject| subject.rows);
        self.session.ask_in_dropdown(Dropdown::Field(name), rows, &choices);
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
            UiPageMove::Open(address) => {
                self.open(address);
            }
            UiPageMove::Pick(place, name, choices) => {
                visit.cursor = Some(place);
                self.open_field_picker(name, *choices);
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
            UiPageMove::AddPattern => self.add_clip_pattern(),
            UiPageMove::ChoosePattern(place) => self.choose_clip_pattern(place),
            UiPageMove::RemovePattern(place) => self.remove_clip_pattern(&place),
        }
        is_done
    }

    /// What each target of the page shown stands for, worked out once for the page as it is laid out; on the stress
    /// table, which shows the window's revision, every time.
    pub(crate) fn page_targets(&self) -> Arc<UiTargetTable> {
        let (laid_out, page) = self.laid_out_page();
        if laid_out.visit.address == PageAddress::StressTable {
            return Arc::new(UiTargetTable::of(page.places()));
        }
        let revision = self.session.document.revision();
        let targets = || UiTargetTable::of(page.places());
        self.page_targets_cache.description(revision, &laid_out, targets)
    }

    /// The place a target of the page stands for.
    fn page_place(&self, target: UiTargetId) -> Option<Focus> {
        self.page_targets().place(target).cloned()
    }

    /// The row of the sidebar's list a target stands for.
    fn sidebar_place(&self, target: UiTargetId) -> Option<Focus> {
        UiTargetTable::of(self.sidebar().list.places()).place(target).cloned()
    }
}

impl UiWindow {
    /// The window as the program starts it, on the set named, else a new set, under the global settings of the home
    /// folder's settings file, the run's sound sent to the sound output named, else the one those settings choose, the
    /// dialog that asks for a file starting in the folder the program was started in from a terminal, and the launch
    /// asked for begun, a recording opening without the boot; refused where the set does not open or the launch is
    /// refused.
    pub fn at_start(
        path: Option<&std::path::Path>,
        sound_output: Option<String>,
        launch: LaunchOptions,
    ) -> Result<UiWindow, UiError> {
        // Chosen before the set opens, which finds the MIDI devices connected only once it is.
        choose_sound_output(sound_output);
        let mut window = UiWindow::on_set(path)?;
        window.session.use_home_global_settings();
        window.session.start_files_in_terminal_folder();
        window.begin_launch(launch)?;
        MIDI_INPUTS.list_with(input_port_names);
        MIDI_OUTPUTS.list_with(output_port_names);
        AUDIO_OUTPUTS.list_with(connected_outputs);
        AUDIO_INPUTS.list_with(connected_inputs);
        offer_installed_plugins();
        Ok(window)
    }

    /// The window as the program starts it for the speed harness: on the stress table over a new set, silent.
    pub fn on_stress_table() -> Result<UiWindow, UiError> {
        let mut window = UiWindow::on_set(None)?;
        window.open_with_keys(PageAddress::StressTable);
        Ok(window)
    }

    /// The window at Arrange on the set named, else a new set, the note an older file's conversion gives in the info
    /// bar, and the tracks that cannot play told in a dialog. Refused with the set's path where it does not open.
    pub fn on_set(path: Option<&std::path::Path>) -> Result<UiWindow, UiError> {
        let LoadedDocument { document, note } = open_at_start(path)?;
        let mut window = UiWindow::new(SetSession::new(document));
        if let Some(text) = note {
            window.session.tell(text);
        }
        window.session.tell_unplayable_tracks();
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

/// What the window adds to the page its look describes: a details page's own buttons, the one the keys' cursor is on,
/// the faces of its buttons that show a global setting, its fields and tiles whose plugin is loading, with its name, and
/// the availability of each button that is a place of the page and of each among its fields; Arrange's corner's button
/// and its play buttons' hint.
#[derive(Clone, PartialEq)]
enum UiPageAdditions {
    Details {
        buttons: Vec<UiBarButton>,
        button_cursor: Option<Command>,
        faces: Vec<(Command, UiButtonFace)>,
        loading: Vec<(UiTargetId, String)>,
        foot_buttons: Vec<(Command, Availability)>,
        field_buttons: Vec<(UiTargetId, Availability)>,
    },
    Arrange {
        song_settings: Option<UiBarButton>,
    },
    List,
}

impl UiPageAdditions {
    /// The page with these added to it.
    fn added_to(&self, page: &UiPageDescription) -> UiPageDescription {
        let mut page = page.clone();
        match (&mut page, self) {
            (
                UiPageDescription::Details(details),
                UiPageAdditions::Details {
                    buttons,
                    button_cursor,
                    faces,
                    loading,
                    foot_buttons,
                    field_buttons,
                },
            ) => {
                details.buttons = buttons.clone();
                details.button_cursor = *button_cursor;
                details.show_faces(faces);
                details.show_loading(loading);
                let availability = |command| {
                    let found = foot_buttons.iter().find(|(each, _)| *each == command);
                    found.map_or(Availability::Disabled, |(_, availability)| *availability)
                };
                details.mark_availability(availability);
                details.mark_field_buttons(|field| {
                    let found = field_buttons.iter().find(|(each, _)| *each == field.target);
                    found.map_or(Availability::Disabled, |(_, availability)| *availability)
                });
            }
            (UiPageDescription::Arrange(arrange), UiPageAdditions::Arrange { song_settings }) => {
                arrange.song_settings = song_settings.clone();
                arrange.play_hint = Some(ActionTitle::PLAY.to_string());
            }
            _ => {}
        }
        page
    }
}

/// A region with a cursor as it changed since last described, given as stored with its cursor part apart: left out
/// where it is the same, its cursor part alone where only that moved, else whole with its cursor part; copied only to
/// be sent whole.
fn changed_cursor_region<T: UiCursorRegion + Clone + PartialEq>(
    last: &mut Option<(Arc<T>, T::Cursor)>,
    now: &Arc<T>,
    cursor: T::Cursor,
) -> (Option<T>, Option<T::Cursor>) {
    let shown = last.replace((Arc::clone(now), cursor.clone()));
    match shown {
        Some((region, shown_cursor)) if is_same_apart_from_cursor(&region, now) => {
            (None, (shown_cursor != cursor).then_some(cursor))
        }
        _ => {
            let mut whole = T::clone(now);
            whole.set_cursor_part(cursor);
            (Some(whole), None)
        }
    }
}

/// Whether two regions are the same apart from their cursor parts: the very one, or equal once given one cursor part.
fn is_same_apart_from_cursor<T: UiCursorRegion + Clone + PartialEq>(
    shown: &Arc<T>,
    now: &Arc<T>,
) -> bool {
    if Arc::ptr_eq(shown, now) {
        return true;
    }
    let cursor = now.cursor_part();
    if shown.cursor_part() == cursor {
        return **shown == **now;
    }
    let mut moved = T::clone(shown);
    moved.set_cursor_part(cursor);
    moved == **now
}

/// A page laid out with its cursor on the place a visit puts it, where the visit puts it anywhere and the page shows
/// that place; else where the page's own description puts it.
fn with_cursor(page: &UiPageDescription, cursor: Option<&Focus>) -> UiPageDescription {
    let mut placed = page.clone();
    if let Some(place) = cursor {
        placed.set_cursor(UiTargetTable::of(page.places()).target(place));
    }
    placed
}

impl UiWindow {
    /// Make a song current and show it.
    pub(crate) fn turn_to_song(&mut self, name: &str) {
        self.session.document.select_song(name);
        self.show_arrange_of_song();
    }

    /// Show the current song: every page of the song before closes, Arrange showing it, and where the set's page was
    /// shown, it opens again on the song's first tab.
    pub(in crate::window) fn show_arrange_of_song(&mut self) {
        let was_on_set_page = self.session.navigation.is_open(&PageAddress::SetFile);
        self.show_arrange();
        if was_on_set_page {
            self.open_song_settings();
        }
    }

    /// Put the sidebar's cursor on a row, and, while the sidebar browses, show the row's page on the glass at once, in
    /// place of a sidebar's page shown, the keys staying on the list, so that moving along the list browses its items;
    /// a group's heading shows nothing; a pattern's Listen playing goes on with the pattern shown (3550 A). Keys that
    /// came into the sidebar from the page only move its cursor, so that the page worked on stays until a click or ENTER.
    fn browse_sidebar(&mut self, place: Focus) {
        self.session.navigation.sidebar_mut().cursor = Some(place);
        if !self.session.navigation.sidebar().is_browsing {
            return;
        }
        if let Some(row) = self.sidebar_row() {
            self.show_browsed_page(row);
        }
    }

    /// Show the page of a row of the sidebar's list, where another is shown, the keys staying on the list.
    fn show_browsed_page(&mut self, row: PageAddress) {
        if *self.page_address() != row {
            self.open_as(PageOpening::new(row, PageOpener::Browsing));
        }
    }

    /// Give the keys to the open sidebar where they were in it, the page worked on staying; nothing while it is closed.
    fn return_to_sidebar(&mut self) {
        if let Some(region) = self.session.navigation.sidebar_return() {
            self.session.navigation.give_keys(region);
            self.enter_sidebar_list();
        }
    }

    /// The keys come into the sidebar's list from above it or from the page, where no row is chosen yet: the first row
    /// is chosen, and shown while the sidebar browses; a list of no rows passes them on to its foot's first button,
    /// where the foot has any.
    fn enter_sidebar_list(&mut self) {
        let sidebar = self.sidebar();
        if self.session.navigation.region() != KeyRegion::List || sidebar.list.cursor.is_some() {
            return;
        }
        if let UiPageMove::Cursor(first) = sidebar_step(&sidebar.list, Key::Down) {
            self.browse_sidebar(first);
        } else if !self.bar_actions(KeyRegion::Foot).is_empty() {
            self.session.navigation.set_bar_cursor(KeyRegion::Foot, 0);
            self.session.navigation.give_keys(KeyRegion::Foot);
        }
    }

    /// Up from the sidebar's foot: the keys go to its list, or past a list of no rows to the filter box.
    fn leave_sidebar_foot_upward(&mut self) {
        let is_empty = self.sidebar().list.rows.is_empty();
        let region = if is_empty { KeyRegion::Filter } else { KeyRegion::List };
        self.session.navigation.give_keys(region);
    }
}
