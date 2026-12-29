// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The main paths a person takes through the window, each done as a person does it and held by what then shows,
//! walked whole on every run by four tests side by side (tour.rs): no filter narrows them, and the commit check runs
//! them on every change to the window and fails where one did not run (`development/test_plan.yml`, the helper's
//! `check-main-paths`). Their paths come from what the window offers: Arrange's first track, scene and
//! clip, each opened by a double-click, by ENTER and by J where J applies there, a clip's pattern by J from the clip's
//! page, a step of its Grid edited by keys and undone; a scene inserted and deleted, a clip copied, pasted and deleted,
//! by Arrange's keys; the first row of every sidebar mode, opened the same three ways; a track's number field stepped,
//! cleared, typed and kept at its end; every button of the top bar but those that sound or ask the system for a file;
//! the power button, the box switched off and woken by a click on a cell and by a key, the window then as before; the
//! keys from a scene's header to the power button, and at every step one thing at most under the keys' cursor and no
//! button holding the web engine's focus; the keys list opened and closed, Help's two tabs whole at the least size and
//! a large one, its keys list reached whole by its chevrons at the least size; the top bar's parts leaving in their
//! order as the window narrows, the rest whole at the least size, and the arrows along it there reaching only the
//! buttons it shows; a scale added from the sidebar, renamed and deleted. Each page is left by ESC or by Back to
//! Arrange, in turn, back to Arrange; Arrange must open a track again after each button and dialog. Every kind of page
//! Arrange and the sidebar lead to must have been opened.

use std::collections::BTreeSet;

use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::bars::{TopBarPart, TOP_BAR_LEAVING, TOP_BAR_ORDER};
use llamatron_model::commands::command::Command;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::global::type_size::{TYPE_SIZE, TYPE_SIZES};
use llamatron_model::objects::pattern::rows::row_label;
use llamatron_model::objects::pattern::{GROUPING, TIME_SIGNATURE};
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_ux::actions::hint;
use llamatron_ux::description::arrange::UiSceneRow;
use llamatron_ux::description::button_bar::bar_buttons;
use llamatron_ux::description::details::{
    UiDetailsDescription, UiFieldControl, UiFieldDescription,
};
use llamatron_ux::testing::constants::ENGINE_FIELD;
use llamatron_ux::testing::{item_names, UiDescriptionReader};
use llamatron_ux::window::glass::UiGlassColor;
use llamatron_ux::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use llamatron_ux::window::targets::UiTargetId;
use llamatron_ux::window::UiWindow;
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{
    COPY, DOUBLE_CLICK, DOWN, GRID_PICTURES, INSERT, JUMP, KIT_PICTURES, LEFT, NEXT_GLASS, NOTHING,
    PASTE, PICTURES_WINDOW, RENAME, RIGHT, ROLL_PICTURES, SINGLE_CLICK, UNDO, UP,
};
use crate::details::{cut_columns, UiColumnRow, UiFieldBoxes, UiGlassType, UiPixelPosition};
use crate::dialog_tabs::{problems_of_rule, NOTHING_RUNS_PAST_RULE};
use crate::lists::UiCursorWords;
use crate::tour::{kind_of, UiTour, STEPS_TAB};
use crate::window::UiTopBarShown;
use crate::{least_window, status, UiDoorStep, UiPageBox};

/// The keys a person opens and leaves with, as the web engine names them.
const ENTER: &str = "Enter";
const ESC: &str = "Escape";
const SPACE: &str = " ";
const KEYS_LIST: &str = "F1";
pub(crate) const DELETE: &str = "Backspace";
/// The name a scale added by the walk is renamed to.
const RENAMED: &str = "walked scale";
/// The keys that step a value up and clear it, and digits that type a number past any number field's end.
const STEP_UP: &str = "]";
const CLEAR: &str = "Backspace";
/// The digit typed four times, past the end of the number field's range, and how many times it is typed.
const PAST_THE_END: (i64, usize) = (9, 4);
/// The edits the number field's path makes, which it undoes so that the set is left as it was.
const EDITS_MADE: usize = 3;
/// The edits Arrange's path makes, a scene inserted and deleted and a clip pasted and deleted, which it undoes.
const ARRANGE_EDITS_MADE: usize = 4;
/// Help's tabs, by their titles, each with the key that shows it from the other.
const HELP_TABS: [(&str, &str); 2] = [("Keyboard Navigation", LEFT), ("About", RIGHT)];
/// The sizes Help is held whole at: the window's least, and the pictures' size.
fn help_sizes() -> Vec<(u32, u32)> {
    vec![least_window(), PICTURES_WINDOW]
}

/// The tabs of a pattern's page that draw the piano roll and show its settings.
const ROLL_TAB: &str = "Roll";
const DETAILS_TAB: &str = "Details";
/// The tab of a kit pattern's page that draws its voices' hits.
const KIT_TAB: &str = "Kit";
/// The layout rules a pattern's drawings are held to at every size, by the start of their problems: no text cut, a
/// scroll box ending on a whole line, the roll filling the glass, the text standing on the drawing's lines, and every
/// key of the legend shown whole.
const PATTERN_RULES: [&str; 5] = ["16:", "19:", "30:", "35:", "38:"];
/// Two windows of larger screens, in the page's pixels, a pattern's drawings are held at besides the least and the
/// pictures' size.
const LARGE_WINDOW: (u32, u32) = (2560, 1440);
const LARGEST_WINDOW: (u32, u32) = (3840, 2160);
/// The sizes a pattern's drawings are held at in the type's first size, besides the window's least size, at which they
/// are held at every type size: the pictures', and two of larger screens.
const LARGER_PATTERN_WINDOWS: [(u32, u32); 3] = [PICTURES_WINDOW, LARGE_WINDOW, LARGEST_WINDOW];
/// The keys that make the glass's type a size smaller and a size larger, by the web engine's names.
const SMALLER_TYPE: &str = "Control+-";
const LARGER_TYPE: &str = "Control+=";
/// The layout rule that no text of a dialog's tab is cut, by the start of its problems.
const CUT_RULE: &str = "16:";
/// The keys that choose the second and third of the sidebar's modes, and a digit typed into a number field.
const SECOND_MODE: &str = "Control+l";
const THIRD_MODE: &str = "Control+m";
const TYPED_DIGIT: i64 = 3;
/// The top bar's buttons these walks never press: those that sound (no test plays through the speakers); Open and Import
/// MIDI, which show the system's chooser of files, a window of its own; and Power, which switches the box off and has a
/// walk of its own (boot.rs).
const NEVER_PRESSED: [Command; 5] =
    [Command::PreviewPattern, Command::Play, Command::Open, Command::ImportMidi, Command::Power];

/// The ways a person opens what they point at.
#[derive(Clone, Copy, Debug)]
enum UiWayIn {
    DoubleClick,
    Enter,
    Jump,
}

const WAYS_IN: [UiWayIn; 3] = [UiWayIn::DoubleClick, UiWayIn::Enter, UiWayIn::Jump];

/// The walk: the tour's door, the kinds of page opened (by their captions' kinds), and whether the next page is left
/// by ESC or by Back to Arrange.
struct UiMainPaths<'a> {
    tour: &'a mut UiTour,
    kinds: BTreeSet<String>,
    is_left_by_escape: bool,
}

impl<'a> UiMainPaths<'a> {
    /// The walk on a tour just started on Arrange, no page opened yet.
    fn new(tour: &'a mut UiTour) -> UiMainPaths<'a> {
        UiMainPaths { tour, kinds: BTreeSet::new(), is_left_by_escape: true }
    }
}

impl UiMainPaths<'_> {
    /// The caption of the page shown, empty on Arrange, read with where the keys are shown (one thing at most under the
    /// keys' cursor, the web engine's focus on no button), the window's other rules being the tour's.
    fn caption(&mut self) -> String {
        let report = self.tour.read_stop();
        for problem in report.focus_problems() {
            self.tour.fault(problem);
        }
        report.covering.caption
    }

    /// Whether J applies where the keys are.
    fn can_jump(&mut self) -> bool {
        let jump = self.tour.door_window(|window| window.availability(Command::Jump));
        jump == Availability::Enabled
    }

    /// The thing named so opened one way: a page must open where the way applies, and nothing where it does not
    /// (J where it has no page to open). The page opened is left back to Arrange.
    fn open(&mut self, name: &str, way: UiWayIn, from: UiPlace) {
        let applies = match way {
            UiWayIn::DoubleClick => {
                match from {
                    UiPlace::Glass(target) => self.tour.click_place(target, DOUBLE_CLICK),
                    UiPlace::Sidebar => {
                        let _: Value = self.tour.ask(&UiDoorStep::Open { text: name.to_string() });
                    }
                }
                true
            }
            UiWayIn::Enter => {
                self.click(name, from);
                self.tour.press(&[ENTER]);
                true
            }
            UiWayIn::Jump => {
                self.click(name, from);
                let can_jump = self.can_jump();
                self.tour.press(&[JUMP]);
                can_jump
            }
        };
        let caption = self.caption();
        if applies {
            self.tour.expect(!caption.is_empty(), format!("{way:?} on {name} opens no page"));
            self.kinds.insert(kind_of(&caption));
            self.leave();
        } else {
            self.tour.expect(caption.is_empty(), format!("{way:?} on {name} opens {caption}"));
        }
    }

    /// A click on the thing, at its place on the glass or on the sidebar's row named so.
    fn click(&mut self, name: &str, from: UiPlace) {
        match from {
            UiPlace::Glass(target) => self.tour.click_place(target, SINGLE_CLICK),
            UiPlace::Sidebar => self.tour.click_row(name),
        }
    }

    /// Back to Arrange from a page, by ESC (as many times as pages stand over Arrange) or by Back to Arrange, in turn.
    fn leave(&mut self) {
        let by = if self.is_left_by_escape { "ESC" } else { "Back to Arrange" };
        if self.is_left_by_escape {
            while !self.caption().is_empty() && self.can_go_back() {
                self.tour.press(&[ESC]);
            }
        } else {
            let _: Value = self.tour.ask(&UiDoorStep::Back);
        }
        self.is_left_by_escape = !self.is_left_by_escape;
        let caption = self.caption();
        self.tour.expect(caption.is_empty(), format!("{by} leaves {caption} standing"));
    }

    fn can_go_back(&mut self) -> bool {
        self.tour.door_window(|window| window.availability(Command::Back)) == Availability::Enabled
    }

    /// Arrange still opens its first track's page, by a double-click, after what was named.
    fn arrange_still_opens(&mut self, after: &str) {
        let track = first_track();
        let _: Value = self.tour.ask(&UiDoorStep::Open { text: track.clone() });
        let caption = self.caption();
        self.tour
            .expect(caption.contains(&track), format!("after {after}, {track} opens {caption:?}"));
        self.leave();
    }
}

/// Where the thing opened is clicked: at its place on the glass, by the target the page marks it with, or a sidebar's
/// row.
#[derive(Clone, Copy, PartialEq)]
enum UiPlace {
    Glass(UiTargetId),
    Sidebar,
}

fn first_track() -> String {
    UiArrangeFirsts::from_tests_set().map(|firsts| firsts.track.name).unwrap_or_default()
}

/// A thing of Arrange: its name, for what the walk says, and the target of its place, where the walk clicks it.
struct UiArrangeThing {
    name: String,
    target: UiTargetId,
}

/// Arrange's first track, first scene and first clip of the first scene, each at its place.
struct UiArrangeFirsts {
    track: UiArrangeThing,
    scene: UiArrangeThing,
    clip: UiArrangeThing,
}

/// What the walk says where the tests' set lacks a first track, scene or clip.
const NO_FIRSTS: &str = "the tests' set has no track, scene or clip of its first scene on Arrange";

impl UiArrangeFirsts {
    /// The tests' set's firsts, none where it lacks one.
    fn from_tests_set() -> Option<Self> {
        let arrange = crate::test_arrange();
        let thing = |name: &str, target| UiArrangeThing { name: name.to_string(), target };
        let row = arrange.scenes.first()?;
        let track = arrange.tracks().next()?;
        let track = thing(&track.name, track.target());
        let clip = row
            .cells
            .iter()
            .find_map(|cell| Some(thing(&cell.clip.as_ref()?.name, cell.target)))?;
        let scene = thing(&row.header.name, row.header.target);
        Some(UiArrangeFirsts { track, scene, clip })
    }

    /// The tests' set's firsts, which the walk needs: a fault where it lacks one.
    fn needed(walk: &mut UiMainPaths<'_>) -> Option<Self> {
        let firsts = Self::from_tests_set();
        walk.tour.expect(firsts.is_some(), NO_FIRSTS);
        firsts
    }

    /// The first track, scene and clip, in that order.
    fn every(self) -> Vec<UiArrangeThing> {
        vec![self.track, self.scene, self.clip]
    }
}

/// Each sidebar mode's hint under the pointer, and its first row, where it has one.
fn sidebar_rows() -> Vec<(String, Option<String>)> {
    let mut reader = UiDescriptionReader::new();
    let modes = crate::first_sidebar().modes;
    let first_row = |reader: &mut UiDescriptionReader, title: &str| {
        reader.click_mode(title);
        let rows = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
        // A row by the words the glass shows it by, as a groove's "(no groove)"; a group's heading opens no page.
        let first = rows.into_iter().find(|row| row.group.is_none())?;
        first.cells.first().cloned()
    };
    modes.into_iter().map(|mode| (mode.hint, first_row(&mut reader, &mode.title))).collect()
}

/// The first track's first tab, as its page opens on it.
fn first_track_tab() -> Option<UiDetailsDescription> {
    let mut reader = UiDescriptionReader::new();
    reader.click(&first_track(), UiClickCount::Double);
    reader.details().cloned()
}

/// Every kind of page Arrange, the sidebar and the top bar lead to opened by each way in and left for Arrange, with the
/// edits, the dialogs and the lists a person meets on the way.
pub(crate) fn open_and_leave_every_kind_of_page(tour: &mut UiTour) {
    let mut walk = UiMainPaths::new(tour);
    the_window_opens_on_no_dialog(&mut walk);
    a_control_key_chooses_a_mode_from_the_glass_and_from_a_number_field(&mut walk);
    a_number_field_is_stepped_cleared_typed_and_kept_at_its_end(&mut walk);
    arranges_first_track_scene_and_clip_open_by_each_way_in(&mut walk);
    a_clips_pattern_opens_by_j_from_the_clips_page(&mut walk);
    a_scene_is_added_and_deleted_and_a_clip_copied_pasted_and_deleted(&mut walk);
    every_sidebar_modes_first_row_opens_by_each_way_in(&mut walk);
    every_top_bar_button_answers_and_arrange_still_opens(&mut walk);
    the_export_dialog_lists_every_export_and_cancel_closes_it(&mut walk);
    the_song_list_closes_when_the_pointer_leaves_it(&mut walk);
    the_keys_list_opens_and_closes_and_arrange_still_opens(&mut walk);
    a_scale_is_added_renamed_and_deleted_from_the_sidebar(&mut walk);
    left_from_a_field_reaches_the_rows_of_a_mode_just_chosen(&mut walk);
    the_quit_dialogs_quit_without_saving_quits_by_ok_and_by_enter(&mut walk);
    every_kind_of_page_the_set_leads_to_was_opened(&mut walk);
}

/// Every region of the window reached by the arrows alone, at the pictures' size and along the top bar at the least.
pub(crate) fn reach_every_region_by_the_arrows(tour: &mut UiTour) {
    let mut walk = UiMainPaths::new(tour);
    the_whole_window_is_reached_by_the_arrows_alone(&mut walk);
    the_keys_leave_a_scene_for_the_power_button_one_thing_under_the_cursor_at_each_step(&mut walk);
    the_keys_skip_the_top_bars_buttons_left_off_at_the_least_size(&mut walk);
}

/// A pattern's drawings, the top bar, the status, the Instrument page's tab box, a track's boxes, a mixer's
/// tiles and Help shown whole from the window's least size to its larger ones.
pub(crate) fn show_pages_whole_at_every_size(tour: &mut UiTour) {
    let mut walk = UiMainPaths::new(tour);
    a_patterns_drawings_keep_their_rules_at_every_size_and_type_size(&mut walk);
    every_part_stands_where_it_stood_once_the_type_is_changed_and_changed_back(&mut walk);
    the_top_bars_parts_leave_in_their_order_as_the_window_narrows(&mut walk);
    if let Some(UiArrangeFirsts { clip, .. }) = UiArrangeFirsts::needed(&mut walk) {
        status::every_message_ends_the_paths_strip(walk.tour, clip.target);
    }
    the_instrument_pages_tab_box_shows_its_arrows_only_for_rows_past_its_room(&mut walk);
    a_tracks_boxes_show_whole_at_the_least_size_and_the_pictures(&mut walk);
    a_mixers_tiles_show_whole_at_the_least_size_and_the_pictures(&mut walk);
    helps_tabs_show_every_text_whole_at_the_least_size_and_a_large_one(&mut walk);
    helps_keys_list_is_reached_whole_by_its_chevrons_at_the_least_size(&mut walk);
    tour.expect_no_idle_rule();
}

/// A pattern edited on its Grid and its Roll and in its dialogs, by keys and by clicks, and listened to; from the
/// starting set's pattern on, in the new set opened for it.
pub(crate) fn edit_a_pattern_by_keys_and_clicks(tour: &mut UiTour) {
    let mut walk = UiMainPaths::new(tour);
    a_patterns_step_is_edited_by_keys_on_its_grid(&mut walk);
    a_patterns_grid_and_a_kits_show_on_every_glass_listened_to(&mut walk);
    the_starting_sets_pattern_takes_a_note_on_its_roll_chosen_from_the_glass(&mut walk);
    crate::roll::the_roll_takes_a_note_dragged_and_stretched_by_the_mouse(walk.tour);
    walk.tour.picture_listened_to_on_every_glass(ROLL_PICTURES);
    crate::step_dialogs::the_rolls_chord_and_keyswitch_dialogs_take_keys_and_clicks(walk.tour);
    crate::step_dialogs::the_chord_dialog_keeps_its_height_down_every_list(walk.tour);
    crate::dialog_tabs::a_patterns_page_and_manipulates_tabs_show_whole_at_the_least_size(
        walk.tour,
    );
}

/// Arrange's first track, first scene and first clip, each opened by every way in.
fn arranges_first_track_scene_and_clip_open_by_each_way_in(walk: &mut UiMainPaths<'_>) {
    let firsts = UiArrangeFirsts::needed(walk);
    for thing in firsts.into_iter().flat_map(UiArrangeFirsts::every) {
        for way in WAYS_IN {
            walk.open(&thing.name, way, UiPlace::Glass(thing.target));
        }
    }
}

/// Each mode of the sidebar chosen by its icon, and its first row, where it has one, opened by every way in; Arrange
/// still opens a track after each mode.
fn every_sidebar_modes_first_row_opens_by_each_way_in(walk: &mut UiMainPaths<'_>) {
    for (hint, row) in sidebar_rows() {
        let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: hint.clone() });
        for way in WAYS_IN.into_iter().filter(|_| row.is_some()) {
            walk.open(row.as_deref().unwrap_or_default(), way, UiPlace::Sidebar);
        }
        walk.arrange_still_opens(&hint);
    }
}

/// The window opens with no dialog over it.
fn the_window_opens_on_no_dialog(walk: &mut UiMainPaths<'_>) {
    let shown: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
    walk.tour.expect(shown.is_none(), format!("the window opens on a dialog: {shown:?}"));
}

/// The sidebar's heading, which names the mode shown, of all the sidebar's answer holds.
#[derive(Deserialize)]
struct UiSidebarHeading {
    heading: String,
}

fn sidebar_heading(walk: &mut UiMainPaths<'_>) -> String {
    let sidebar: UiSidebarHeading = walk.tour.ask(&UiDoorStep::Sidebar);
    sidebar.heading
}

/// The mode's heading a press on the icon at a place in the row shows, the first mode then shown again.
fn mode_heading(walk: &mut UiMainPaths<'_>, at: usize) -> String {
    let modes = sidebar_rows();
    let hint = modes.get(at).map(|(hint, _)| hint.clone()).unwrap_or_default();
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint });
    let heading = sidebar_heading(walk);
    let first = modes.first().map(|(hint, _)| hint.clone()).unwrap_or_default();
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: first });
    heading
}

/// Ctrl+L pressed on Arrange's glass, the cursor on a clip, shows the second mode; Ctrl+M on the first track's page with
/// the cursor on a field a digit types into shows the third, and the page stays, and a digit there types into the
/// field, the mode staying.
fn a_control_key_chooses_a_mode_from_the_glass_and_from_a_number_field(walk: &mut UiMainPaths<'_>) {
    let (second, third) = (1, 2);
    let second_heading = mode_heading(walk, second);
    let third_heading = mode_heading(walk, third);
    let Some(UiArrangeFirsts { clip, .. }) = UiArrangeFirsts::needed(walk) else {
        return;
    };
    walk.tour.click_place(clip.target, SINGLE_CLICK);
    walk.tour.press(&[SECOND_MODE]);
    let heading = sidebar_heading(walk);
    walk.tour.expect(heading == second_heading, format!("Ctrl+L on a clip shows {heading:?}"));
    let first_tab = first_track_tab();
    let is_number = |field: &&UiFieldDescription| {
        matches!(field.control, UiFieldControl::Gauge { .. } | UiFieldControl::Stepped)
    };
    let typed = first_tab.as_ref().and_then(|tab| tab.fields().find(is_number));
    let label = typed.map(|field| field.label.clone()).unwrap_or_default();
    walk.tour
        .expect(!label.is_empty(), "the first track's first tab has no field a digit types into");
    let _: Value = walk.tour.ask(&UiDoorStep::Open { text: first_track() });
    let caption = walk.caption();
    walk.tour.click(&label);
    walk.tour.press(&[THIRD_MODE]);
    let (after, still) = (sidebar_heading(walk), walk.caption());
    walk.tour.expect(
        after == third_heading && still == caption,
        format!("Ctrl+M on {label} shows the mode {after:?} and the page {still:?}"),
    );
    walk.tour.press(&[&TYPED_DIGIT.to_string()]);
    let (after_digit, still) = (sidebar_heading(walk), walk.caption());
    walk.tour.expect(
        after_digit == third_heading && still == caption,
        format!("a digit on {label} shows the mode {after_digit:?} and the page {still:?}"),
    );
    // The digit typed into the field is undone, so that the set is left as it was.
    walk.tour.press(&[UNDO]);
    walk.leave();
}

/// A field on the glass as the door reads it: the value it shows, and whether the status shows a refusal.
#[derive(Deserialize, Debug, PartialEq)]
pub(crate) struct UiFieldShown {
    pub(crate) value: Option<String>,
    pub(crate) is_refused: bool,
}

/// On the first track's page, its first tab's first number field is stepped by `]`, given back to what it plays left
/// out by `Bksp`, typed past its end by digits, which stop at the end, and stepped by `]` at the end, which keeps the
/// value with no refusal in the status.
fn a_number_field_is_stepped_cleared_typed_and_kept_at_its_end(walk: &mut UiMainPaths<'_>) {
    let first_tab = first_track_tab();
    let number = first_tab
        .as_ref()
        .and_then(|tab| tab.fields().find(|field| field.control == UiFieldControl::Stepped));
    let label = number.map(|field| field.label.clone()).unwrap_or_default();
    walk.tour.expect(!label.is_empty(), "the first track's first tab has no number field");
    let _: Value = walk.tour.ask(&UiDoorStep::Open { text: first_track() });
    walk.tour.click(&label);
    let shown = |walk: &mut UiMainPaths<'_>, keys: &[&str]| {
        walk.tour.press(keys);
        let field: UiFieldShown = walk.tour.ask(&UiDoorStep::Field { label: label.clone() });
        field
    };
    let before = shown(walk, &[]);
    let stepped = shown(walk, &[STEP_UP]);
    walk.tour.expect(stepped.value != before.value, format!("] on {label} shows {stepped:?}"));
    let cleared = shown(walk, &[CLEAR]);
    walk.tour.expect(cleared.value != stepped.value, format!("Bksp on {label} shows {cleared:?}"));
    let (digit, times) = PAST_THE_END;
    let digit = digit.to_string();
    let typed = shown(walk, &vec![digit.as_str(); times]);
    walk.tour.expect(typed.value != cleared.value, format!("digits on {label} show {typed:?}"));
    let kept = shown(walk, &[STEP_UP]);
    let is_kept = !kept.is_refused && kept.value == typed.value;
    walk.tour.expect(is_kept, format!("] at the end of {label} shows {kept:?}"));
    let undone = shown(walk, &[UNDO; EDITS_MADE]);
    walk.tour.expect(undone.value == before.value, format!("undo on {label} shows {undone:?}"));
    walk.leave();
}

/// A clip's page opened by ENTER, then J there opens a pattern over it, which ESC leaves for the clip.
fn a_clips_pattern_opens_by_j_from_the_clips_page(walk: &mut UiMainPaths<'_>) {
    let Some(UiArrangeFirsts { clip, .. }) = UiArrangeFirsts::needed(walk) else {
        return;
    };
    walk.tour.click_place(clip.target, SINGLE_CLICK);
    walk.tour.press(&[ENTER]);
    let on_clip = walk.caption();
    walk.tour.press(&[JUMP]);
    let pattern = walk.caption();
    walk.tour.expect(
        pattern != on_clip && !pattern.is_empty(),
        format!("J on {on_clip} opens {pattern:?}"),
    );
    walk.kinds.insert(kind_of(&pattern));
    walk.tour.press(&[ESC]);
    let back = walk.caption();
    walk.tour.expect(back == on_clip, format!("ESC from {pattern} shows {back:?}, not {on_clip}"));
    walk.leave();
}

/// A clip's pattern's steps edited on its Grid tab: the tab chosen puts the cursor on the steps' first row, where ]
/// steps the cursor's step's note, and undo puts it back; F1's keys list is pictured over it.
fn a_patterns_step_is_edited_by_keys_on_its_grid(walk: &mut UiMainPaths<'_>) {
    let Some(UiArrangeFirsts { clip, .. }) = UiArrangeFirsts::needed(walk) else {
        return;
    };
    walk.tour.click_place(clip.target, SINGLE_CLICK);
    walk.tour.press(&[ENTER, JUMP]);
    walk.tour.click(STEPS_TAB);
    let shown = |walk: &mut UiMainPaths<'_>| walk.tour.stop().shown.text;
    let before = shown(walk);
    walk.tour.press(&[STEP_UP]);
    let edited = shown(walk);
    walk.tour.expect(edited != before, "] on a pattern's first row changes nothing shown");
    walk.tour.press(&[UNDO]);
    let undone = shown(walk);
    walk.tour.expect(undone == before, "undo on a pattern's steps leaves them changed");
    a_click_on_a_row_of_choices_opens_its_picker_under_the_cell(walk);
    walk.tour.press(&[KEYS_LIST]);
    walk.tour.picture_named("the keys list over a pattern's Grid");
    walk.tour.press(&[KEYS_LIST]);
    walk.leave();
}

/// On a pattern's Grid tab, the cursor on the first step's Degree, which `]` gives a note so that its Accidental can be
/// chosen: one click on the Accidental row's first cell opens its choices in a dropdown standing just under the cell,
/// lined up with it (3373 B), and pictured; ESC closes it, and Undo takes the note away.
fn a_click_on_a_row_of_choices_opens_its_picker_under_the_cell(walk: &mut UiMainPaths<'_>) {
    walk.tour.press(&[STEP_UP]);
    let label = row_label(PatternRowWords::ACCIDENTAL).to_string();
    let clicked: UiRowCellClicked = walk.tour.ask(&UiDoorStep::ClickRowCell { label });
    if let Some(error) = clicked.error {
        return walk.tour.fault(error);
    }
    let shown = clicked.subwindow;
    let is_under = shown.as_ref().is_some_and(|shown| shown.is_in_place && !shown.rows.is_empty());
    walk.tour.expect(is_under, format!("the Accidental's picker stands under no cell: {shown:?}"));
    walk.tour.picture_named("a step's choices under its cell");
    walk.tour.press(&[ESC]);
    let closed: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
    walk.tour
        .expect(closed.is_none(), format!("ESC leaves the Accidental's picker open: {closed:?}"));
    walk.tour.press(&[UNDO]);
}

/// What a click on a row's cell left open: the subwindow, none where it opened none; or why no cell was clicked.
#[derive(Deserialize)]
struct UiRowCellClicked {
    subwindow: Option<crate::UiSubwindowShown>,
    error: Option<String>,
}

/// The Patterns mode's hint under the pointer, and its patterns' names, in the tests' set.
fn pattern_rows() -> Option<(String, Vec<String>)> {
    rows_of_mode(UiDescriptionReader::new(), SidebarMode::Patterns)
}

/// The hint of a mode of the sidebar under the pointer, and its items' names, in a window's set.
pub(crate) fn rows_of_mode(
    mut reader: UiDescriptionReader,
    shown: SidebarMode,
) -> Option<(String, Vec<String>)> {
    let mode = crate::first_sidebar().modes.into_iter().find(|mode| mode.id == shown)?;
    reader.click_mode(&mode.title);
    let names = reader.sidebar().map(|sidebar| item_names(&sidebar.list)).unwrap_or_default();
    Some((mode.hint, names))
}

/// A melodic pattern's Roll and Grid and a kit pattern's Kit, as the sidebar opens them, at the window's least size at
/// every type size, and in larger windows at the type's first size: the roll fills the glass (layout rule 19), no scroll
/// box or status cuts a text (rules 16 and 38), and every text stands on the drawing's lines with the cursor's outline around
/// its cell's value (rule 30); each pictured, the window left at the pictures' size and the type size it opens with.
fn a_patterns_drawings_keep_their_rules_at_every_size_and_type_size(walk: &mut UiMainPaths<'_>) {
    let (hint, patterns) = pattern_rows().unwrap_or_default();
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint });
    for tab in [ROLL_TAB, STEPS_TAB, KIT_TAB] {
        let has_tab = patterns.iter().any(|pattern| {
            walk.tour.click_row(pattern);
            walk.tour.stop().tabs.iter().any(|shown| shown == tab)
        });
        walk.tour.expect(has_tab, format!("the tests' set has no pattern with a {tab} tab"));
        walk.tour.click(tab);
        let least = least_window();
        let _: String = walk.tour.ask(&UiDoorStep::Size { width: least.0, height: least.1 });
        walk.tour.press(&[SMALLER_TYPE; TYPE_SIZES.len()]);
        for percent in TYPE_SIZES {
            hold_a_patterns_drawing(walk, tab, least, percent);
            walk.tour.press(&[LARGER_TYPE]);
        }
        let starting = TYPE_SIZE.default_value();
        let first = TYPE_SIZES.iter().position(|each| *each == starting);
        let larger = TYPE_SIZES.len() - 1 - first.unwrap_or_default();
        walk.tour.press(&vec![SMALLER_TYPE; larger]);
        for (width, height) in LARGER_PATTERN_WINDOWS {
            let _: String = walk.tour.ask(&UiDoorStep::Size { width, height });
            hold_a_patterns_drawing(walk, tab, (width, height), starting);
        }
        let _: String = walk
            .tour
            .ask(&UiDoorStep::Size { width: PICTURES_WINDOW.0, height: PICTURES_WINDOW.1 });
    }
    walk.leave();
}

/// A pattern's tab, as the window shows it at a size and a type size, held to the rules a pattern's drawings keep,
/// and pictured.
fn hold_a_patterns_drawing(
    walk: &mut UiMainPaths<'_>,
    tab: &str,
    (width, height): (u32, u32),
    percent: i64,
) {
    let report = walk.tour.read_stop();
    let broken: Vec<&String> = report
        .layout_problems()
        .iter()
        .filter(|each| PATTERN_RULES.iter().any(|rule| each.starts_with(rule)))
        .collect();
    let at = format!("a pattern's {tab} at {width} by {height}, type {percent}%: {broken:?}");
    walk.tour.expect(broken.is_empty(), at);
    walk.tour.picture_named(&format!("a pattern's {tab} {width} wide type {percent}"));
}

/// The time signatures chosen on a pattern's Details for its lines' pictures, each with the grouping chosen for it
/// (UX-77's examples, and 9/8 counted 2+2+2+3); the songs' own 4/4 is pictured by the sidebar's tour.
const PICTURED_METERS: [(&str, Option<&str>); 4] =
    [("3/4", None), ("6/8", None), ("7/8", None), ("9/8", Some("2+2+2+3"))];
/// A field of choices on a pattern's Details given a value as a person gives it: a click on the field opens its
/// picker, and a click on the value's row chooses it.
fn set_details_field(tour: &mut UiTour, label: &str, value: &str) {
    tour.click(DETAILS_TAB);
    tour.click(label);
    tour.click(value);
    let field: UiFieldShown = tour.ask(&UiDoorStep::Field { label: label.to_string() });
    let is_shown = field.value.as_deref() == Some(value);
    tour.expect(is_shown, format!("{label} shows {:?}, not {value}", field.value));
}

/// A melodic pattern's Roll and Grid, as the sidebar opens them, pictured in each meter other than the songs' set on its
/// Details, under the tab's and the meter's names, for a person to see the lines of its bars, groups, beats and steps.
pub(crate) fn a_patterns_roll_and_grid_are_pictured_in_each_meter(tour: &mut UiTour) {
    let (hint, patterns) = pattern_rows().unwrap_or_default();
    let _: Value = tour.ask(&UiDoorStep::Button { hint });
    let has_roll = patterns.iter().any(|pattern| {
        tour.click_row(pattern);
        tour.stop().tabs.iter().any(|shown| shown == ROLL_TAB)
    });
    tour.expect(has_roll, "the tests' set has no pattern with a Roll tab");
    for (meter, grouping) in PICTURED_METERS {
        set_details_field(tour, TIME_SIGNATURE.label(), meter);
        if let Some(grouping) = grouping {
            set_details_field(tour, GROUPING.label(), grouping);
        }
        picture_roll_and_grid(tour, meter);
    }
}

/// The open pattern's Roll and Grid, each at a stop named by its tab and its meter.
fn picture_roll_and_grid(tour: &mut UiTour, meter: &str) {
    for tab in [ROLL_TAB, STEPS_TAB] {
        tour.click(tab);
        tour.stop_named(&format!("pattern {tab} in {meter}"));
    }
}

/// A melodic pattern's Grid and a kit pattern's Kit, as the sidebar opens them, pictured while the pattern is listened
/// to, on every glass color.
fn a_patterns_grid_and_a_kits_show_on_every_glass_listened_to(walk: &mut UiMainPaths<'_>) {
    let (hint, patterns) = pattern_rows().unwrap_or_default();
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint });
    for (tab, pictures) in [(STEPS_TAB, GRID_PICTURES), (KIT_TAB, KIT_PICTURES)] {
        let has_tab = patterns.iter().any(|pattern| {
            walk.tour.click_row(pattern);
            walk.tour.stop().tabs.iter().any(|shown| shown == tab)
        });
        walk.tour.expect(has_tab, format!("the tests' set has no pattern with a {tab} tab"));
        walk.tour.click(tab);
        walk.tour.picture_listened_to_on_every_glass(pictures);
    }
    walk.leave();
}

/// An element of the page as it stands: its kind and its box.
#[derive(Deserialize, Debug)]
pub(crate) struct UiPagePart {
    name: String,
    #[serde(rename = "box")]
    place: UiPageBox,
}

/// How far an element may stand from where it stood, in the page's pixels, and be in its place: the least fraction of a
/// pixel the web engine places by, and no difference a person sees.
const PLACE_GRAIN: f64 = 0.05;

/// The most moved elements a problem names.
const MOVED_NAMED: usize = 5;

impl UiPagePart {
    /// Whether this element is of a kind, by its first class.
    pub(crate) fn is(&self, kind: &str) -> bool {
        self.name.split(' ').next() == Some(kind)
    }

    /// Whether this element is the one that stood there, in its place and of its size.
    pub(crate) fn stands_as(&self, before: &UiPagePart) -> bool {
        let (now, then) = (self.place, before.place);
        let edges = [
            (now.left, then.left),
            (now.top, then.top),
            (now.width, then.width),
            (now.height, then.height),
        ];
        self.name == before.name
            && edges.iter().all(|(now, then)| (now - then).abs() <= PLACE_GRAIN)
    }
}

/// On Arrange, each tab of the first track's Instrument page, a dropdown opened on it, a pattern's Roll and Grid, and
/// Help's keys list over a page, at the pictures' size: the type made a size larger and then smaller again, or smaller
/// and then larger again, leaves every element of the window the place and size it had on the page as it opened.
fn every_part_stands_where_it_stood_once_the_type_is_changed_and_changed_back(
    walk: &mut UiMainPaths<'_>,
) {
    expect_parts_unmoved_by_the_type(walk.tour, "Arrange");
    for tab in crate::first_track_instrument_tabs() {
        // Each tab is read on a page just opened, which no earlier change of the type has touched.
        walk.tour.open_track_page(&first_track(), TrackHalf::Instrument);
        walk.tour.click(&tab);
        expect_parts_unmoved_by_the_type(walk.tour, &format!("the Instrument page's {tab}"));
        walk.leave();
    }
    walk.tour.open_track_page(&first_track(), TrackHalf::Instrument);
    walk.tour.press(&[KEYS_LIST]);
    expect_parts_unmoved_by_the_type(walk.tour, "Help over the Instrument page");
    walk.tour.press(&[ESC]);
    walk.tour.click(ENGINE_FIELD);
    expect_parts_unmoved_by_the_type(walk.tour, "the Engine's picker");
    walk.tour.press(&[ESC]);
    walk.leave();
    let (hint, patterns) = pattern_rows().unwrap_or_default();
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint });
    let has_roll = patterns.iter().any(|pattern| {
        walk.tour.click_row(pattern);
        walk.tour.stop().tabs.iter().any(|shown| shown == ROLL_TAB)
    });
    walk.tour.expect(has_roll, "the tests' set has no pattern with a Roll tab");
    for tab in [ROLL_TAB, STEPS_TAB] {
        walk.tour.click(tab);
        expect_parts_unmoved_by_the_type(walk.tour, &format!("a pattern's {tab}"));
    }
    walk.leave();
}

/// What the window shows now, unmoved by the type made larger and smaller again, and smaller and larger again.
fn expect_parts_unmoved_by_the_type(tour: &mut UiTour, shown: &str) {
    let before: Vec<UiPagePart> = tour.ask(&UiDoorStep::Parts);
    let opened: UiGlassType = tour.ask(&UiDoorStep::GlassType);
    for keys in [[LARGER_TYPE, SMALLER_TYPE], [SMALLER_TYPE, LARGER_TYPE]] {
        tour.press(&keys[..1]);
        let changed: UiGlassType = tour.ask(&UiDoorStep::GlassType);
        let is_changed = (changed.size - opened.size).abs() > PLACE_GRAIN;
        tour.expect(is_changed, format!("{} leaves {shown}'s type as it was", keys[0]));
        tour.press(&keys[1..]);
        let after: Vec<UiPagePart> = tour.ask(&UiDoorStep::Parts);
        let (then, now) = (before.len(), after.len());
        tour.expect(then == now, format!("{shown} after {keys:?}: {now} elements, not {then}"));
        let pairs = before.iter().zip(&after);
        let moved: Vec<(&UiPagePart, &UiPagePart)> =
            pairs.filter(|(before, after)| !after.stands_as(before)).collect();
        let named = &moved[..moved.len().min(MOVED_NAMED)];
        let problem = format!("{shown} after {keys:?}: {} elements moved: {named:?}", moved.len());
        tour.expect(moved.is_empty(), problem);
    }
}

/// Help, opened by F1, shows every text of its two tabs whole, the keys list and About, at the window's least size and
/// at the pictures' size, each tab pictured, the window left at the pictures' size.
fn helps_tabs_show_every_text_whole_at_the_least_size_and_a_large_one(walk: &mut UiMainPaths<'_>) {
    walk.tour.press(&[KEYS_LIST]);
    for (width, height) in help_sizes() {
        let _: String = walk.tour.ask(&UiDoorStep::Size { width, height });
        for (tab, key) in HELP_TABS {
            walk.tour.press(&[key]);
            let report = walk.tour.read_stop();
            let cut: Vec<&String> =
                report.layout_problems().iter().filter(|each| each.starts_with(CUT_RULE)).collect();
            walk.tour
                .expect(cut.is_empty(), format!("Help's {tab} at {width} by {height}: {cut:?}"));
            walk.tour.picture_named(&format!("Help {tab} {width} wide"));
        }
    }
    walk.tour.press(&[ESC]);
}

/// Help's keys list at the window's least size, opened by F1, behaves as a column group's row of columns: from its
/// first end, each click on its after-chevron moves it by one whole column until its last end, every column reached
/// whole on the way, none ever cut at either end, and no chevron ever standing over its text; its last end
/// is pictured, its first being Help as it opens; ESC closes it.
fn helps_keys_list_is_reached_whole_by_its_chevrons_at_the_least_size(walk: &mut UiMainPaths<'_>) {
    walk.tour.at_least_size(helps_keys_list_is_reached_whole_by_its_chevrons);
}

/// The most clicks of a chevron it takes to cross Help's keys list from one end to the other.
const CLICKS_TO_AN_END: i32 = 20;

/// Help's keys list, in the window as it stands, the least size, reached whole by its chevrons.
fn helps_keys_list_is_reached_whole_by_its_chevrons(tour: &mut UiTour) {
    tour.press(&[KEYS_LIST]);
    let mut rows: Vec<UiColumnRow> = tour.ask(&UiDoorStep::Columns { chevrons: -CLICKS_TO_AN_END });
    tour.expect(rows.len() == 1, format!("Help shows {} rows of columns", rows.len()));
    tour.expect(
        rows.iter().all(|row| !row.more_before && row.more_after),
        format!("Help's keys list at its first end: {rows:?}"),
    );
    let mut seen = BTreeSet::new();
    let mut starts = Vec::new();
    for _ in 0..CLICKS_TO_AN_END {
        expect_whole_columns_clear_of_chevrons(tour, &rows);
        seen.extend(rows.iter().flat_map(shown_columns));
        starts.extend(rows.iter().filter_map(first_shown));
        if rows.iter().all(|row| !row.more_after) {
            break;
        }
        rows = tour.ask(&UiDoorStep::Columns { chevrons: 1 });
    }
    tour.picture_named("the keys list's last end at the least size");
    let all: BTreeSet<String> =
        rows.iter().flat_map(|row| row.columns.iter().map(|column| column.name.clone())).collect();
    let unseen: Vec<&String> = all.difference(&seen).collect();
    tour.expect(unseen.is_empty(), format!("Help's chevrons never show whole {unseen:?}"));
    tour.expect(rows.iter().all(|row| !row.more_after), format!("Help's last end: {rows:?}"));
    let is_by_one =
        starts.iter().zip(starts.iter().skip(1)).all(|(before, after)| *after == before + 1);
    tour.expect(is_by_one, format!("Help's chevron moves its first column {starts:?}"));
    tour.press(&[ESC]);
}

/// No column of Help's keys list cut at either end, and no chevron standing over its text.
fn expect_whole_columns_clear_of_chevrons(tour: &mut UiTour, rows: &[UiColumnRow]) {
    let cut = cut_columns(rows);
    tour.expect(cut.is_empty(), format!("Help's keys list cuts its columns {cut:?}"));
    let under: Vec<&String> = rows.iter().flat_map(|row| &row.under_chevrons).collect();
    tour.expect(under.is_empty(), format!("Help's chevrons stand over {under:?}"));
}

/// The names of a row's columns shown whole.
fn shown_columns(row: &UiColumnRow) -> Vec<String> {
    let shown = row.columns.iter().filter(|column| column.is_shown && column.is_whole);
    shown.map(|column| column.name.clone()).collect()
}

/// The place in its row of a row's first column shown.
fn first_shown(row: &UiColumnRow) -> Option<usize> {
    row.columns.iter().position(|column| column.is_shown)
}

/// Where the keys' cursor stands outside the glass: on a top-bar button or a sidebar foot's button, by its action, or
/// on a sidebar's mode key, by its words under the pointer.
#[derive(Deserialize, Debug)]
struct UiKeysCursor {
    top_bar: Option<String>,
    foot: Option<String>,
    mode: Option<String>,
}

/// The most presses it takes to cross the window's widest bar or longest list to its end.
const PRESSES_TO_AN_EDGE: usize = 60;

impl UiMainPaths<'_> {
    fn keys_cursor(&mut self) -> UiKeysCursor {
        self.tour.ask(&UiDoorStep::Cursor)
    }

    /// A key pressed so many times, untimed.
    fn press_times(&mut self, key: &str, count: usize) {
        let keys = vec![key; count];
        self.tour.press(&keys);
    }

    /// The buttons of a bar the keys' cursor stands on, from its first to its last by Right: the top bar's or a foot's.
    fn walk_along(&mut self, read: fn(&UiKeysCursor) -> Option<String>) -> Vec<String> {
        self.press_times(LEFT, PRESSES_TO_AN_EDGE);
        // Left from the top bar's first goes on to the sidebar's mode keys, from whose last Right comes back.
        for _ in 0..PRESSES_TO_AN_EDGE {
            if read(&self.keys_cursor()).is_some() {
                break;
            }
            self.tour.press(&[RIGHT]);
        }
        let mut walked: Vec<String> = Vec::new();
        while let Some(on) = read(&self.keys_cursor()) {
            if walked.last() == Some(&on) || walked.len() > PRESSES_TO_AN_EDGE {
                break;
            }
            walked.push(on);
            self.tour.press(&[RIGHT]);
        }
        walked
    }
}

/// The layout rules that hold the top bar whole, by the start of their problems: nothing of it runs past the bar or
/// over another (3), its first part after the mode keys stands over the glass's left edge (13), and its clock ends where
/// the glass does (14), and its buttons are one height on one line (33).
const WHOLE_TOP_BAR_RULES: [&str; 4] = [NOTHING_RUNS_PAST_RULE, "13:", "14:", "33:"];
/// How much narrower the window grows at each step from the pictures' width to its least, in the page's pixels.
const NARROWING_STEP: usize = 8;

/// The name the page reports a command's button by.
fn button_name(command: Command) -> String {
    format!("{command:?}")
}

/// For each place of the top bar's leaving order with a part the window offers where the person is, whether those
/// parts have left the bar.
fn places_left(tour: &mut UiTour, offered: &[String]) -> Vec<bool> {
    let shown: UiTopBarShown = tour.ask(&UiDoorStep::TopBar);
    let is_offered = |part: &&TopBarPart| match part {
        TopBarPart::Stripe => true,
        TopBarPart::Button { command } => offered.contains(&button_name(*command)),
    };
    let is_shown = |part: &TopBarPart| match part {
        TopBarPart::Stripe => shown.is_stripe_shown,
        TopBarPart::Button { command } => shown.shows(&button_name(*command)),
    };
    let places =
        TOP_BAR_LEAVING.iter().map(|place| place.iter().filter(is_offered).collect::<Vec<_>>());
    places.filter(|parts| !parts.is_empty()).map(|parts| !parts.into_iter().any(is_shown)).collect()
}

/// On a track's Instrument page, where the top bar shows the most buttons (Preview pattern beside Play), the window
/// narrowed step by step from the pictures' width to its least: every part shows at the pictures' width, and as the
/// window narrows the parts leave in the model's order (`TOP_BAR_LEAVING`), none coming back. At the least width every
/// other button shows whole, nothing of the bar running past it or over another, its first part over the glass's left
/// edge and its clock ending where the glass does; and the paint roller, gone there, still has its key, which shows the
/// next glass color. The window comes back to the pictures' size after.
fn the_top_bars_parts_leave_in_their_order_as_the_window_narrows(walk: &mut UiMainPaths<'_>) {
    walk.tour.open_track_page(&first_track(), TrackHalf::Instrument);
    let offered = top_bar_actions(walk);
    let preview = button_name(Command::PreviewPattern);
    walk.tour
        .expect(offered.contains(&preview), format!("the Instrument page's top bar: {offered:?}"));
    let at_widest = places_left(walk.tour, &offered);
    walk.tour.expect(
        at_widest.iter().all(|is_left| !is_left),
        format!("parts left the top bar at the pictures' width: {at_widest:?}"),
    );
    let ((least, _), (widest, height)) = (least_window(), PICTURES_WINDOW);
    let mut most_left = 0;
    for width in (least..=widest).rev().step_by(NARROWING_STEP).chain([least]) {
        let _: String = walk.tour.ask(&UiDoorStep::Size { width, height });
        let left = places_left(walk.tour, &offered);
        let count = left.iter().take_while(|is_left| **is_left).count();
        let is_in_order = left.iter().skip(count).all(|is_left| !is_left);
        walk.tour.expect(
            is_in_order && count >= most_left,
            format!("at {width} wide the top bar's parts left out of order: {left:?}"),
        );
        most_left = count;
    }
    walk.tour.at_least_size(|tour| the_rest_of_the_top_bar_stands_whole(tour, &offered));
    walk.leave();
}

/// At the window's least size, on Arrange, Left and Right along the top bar reach exactly the buttons it shows, in
/// their order, skipping those left off it (3414 A), so that the keys' cursor never stands on a button not drawn; at
/// the pictures' size they reach every button again.
fn the_keys_skip_the_top_bars_buttons_left_off_at_the_least_size(walk: &mut UiMainPaths<'_>) {
    let offered = top_bar_actions(walk);
    let (least, height) = least_window();
    let _: String = walk.tour.ask(&UiDoorStep::Size { width: least, height });
    let shown: UiTopBarShown = walk.tour.ask(&UiDoorStep::TopBar);
    let drawn: Vec<String> =
        shown.names().into_iter().filter(|name| offered.contains(name)).collect();
    walk.tour
        .expect(drawn.len() < offered.len(), format!("at {least} wide every top-bar button shows"));
    walk.press_times(UP, PRESSES_TO_AN_EDGE);
    let walked = walk.walk_along(|cursor| cursor.top_bar.clone());
    walk.tour.expect(
        walked == drawn,
        format!("at {least} wide the arrows reach {walked:?}, not {drawn:?}"),
    );
    let (widest, height) = PICTURES_WINDOW;
    let _: String = walk.tour.ask(&UiDoorStep::Size { width: widest, height });
    let walked = walk.walk_along(|cursor| cursor.top_bar.clone());
    walk.tour.expect(
        walked == offered,
        format!("at {widest} wide the arrows reach {walked:?}, not {offered:?}"),
    );
    walk.tour.press(&[DOWN]);
}

/// At the window's least size: every button the window offers that is not in the leaving order shows, the bar holds
/// the rules that keep it whole, and the paint roller, gone, still has its key.
fn the_rest_of_the_top_bar_stands_whole(tour: &mut UiTour, offered: &[String]) {
    let (width, _) = least_window();
    let leaving: Vec<String> = TOP_BAR_LEAVING
        .iter()
        .flat_map(|place| place.iter())
        .filter_map(|part| match part {
            TopBarPart::Stripe => None,
            TopBarPart::Button { command } => Some(button_name(*command)),
        })
        .collect();
    let shown: UiTopBarShown = tour.ask(&UiDoorStep::TopBar);
    let missing: Vec<&String> =
        offered.iter().filter(|name| !leaving.contains(name) && !shown.shows(name)).collect();
    tour.expect(missing.is_empty(), format!("at {width} wide the top bar lost {missing:?}"));
    let broken: Vec<String> =
        WHOLE_TOP_BAR_RULES.iter().flat_map(|rule| problems_of_rule(tour, rule)).collect();
    tour.expect(broken.is_empty(), format!("the top bar at {width} wide: {broken:?}"));
    tour.picture_named(&format!("Top bar {width} wide"));
    let roller = button_name(Command::GlassColor);
    tour.expect(!shown.shows(&roller), format!("at {width} wide the paint roller still shows"));
    tour.press(&[NEXT_GLASS]);
    let after: UiTopBarShown = tour.ask(&UiDoorStep::TopBar);
    let (before, after) = (shown.glass, after.glass);
    tour.expect(
        before != after,
        "the paint roller's key does nothing once the paint roller has left",
    );
    for _ in 1..UiGlassColor::ALL.len() {
        tour.press(&[NEXT_GLASS]);
    }
}

/// The layout rule that holds an area's text arrows to what it holds past its room, and the one that the value of the
/// field under the cursor reads.
const ARROWS_FOR_WHAT_IS_HELD_RULE: &str = "28:";
const CURSOR_VALUE_RULE: &str = "18:";

/// On a track's Instrument page, each of its tabs at the window's least size, pictured there, and at the pictures' size,
/// whose pictures are the track's tour's: the tab box shows its text arrows only where a row it holds stands past its
/// room, never for the blank lines that give it its tallest tab's height; and the value of the field Down reaches from
/// the first tab reads under the cursor.
fn the_instrument_pages_tab_box_shows_its_arrows_only_for_rows_past_its_room(
    walk: &mut UiMainPaths<'_>,
) {
    walk.tour.open_track_page(&first_track(), TrackHalf::Instrument);
    let tabs = crate::first_track_instrument_tabs();
    let hold_every_tab = |tour: &mut UiTour, size: &str, picture: fn(&mut UiTour, &str)| {
        for tab in &tabs {
            tour.click(tab);
            let broken = problems_of_rule(tour, ARROWS_FOR_WHAT_IS_HELD_RULE);
            tour.expect(
                broken.is_empty(),
                format!("the Instrument page's {tab}, {size}: {broken:?}"),
            );
            picture(tour, &format!("Instrument page {tab} {size}"));
        }
    };
    walk.tour.at_least_size(|tour| hold_every_tab(tour, "least size", UiTour::picture_named));
    hold_every_tab(walk.tour, "pictures' size", |_, _| {});
    walk.tour.click(tabs.first().map_or("", String::as_str));
    walk.tour.press(&[DOWN]);
    let unread = problems_of_rule(walk.tour, CURSOR_VALUE_RULE);
    walk.tour.expect(unread.is_empty(), format!("the Instrument page's first field: {unread:?}"));
    walk.leave();
}

/// The first mixer's page follows every layout rule at the window's least size and at the pictures'.
fn a_mixers_tiles_show_whole_at_the_least_size_and_the_pictures(walk: &mut UiMainPaths<'_>) {
    let mixers = rows_of_mode(UiDescriptionReader::new(), SidebarMode::Mixers);
    let (hint, names) = mixers.unwrap_or_default();
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint });
    walk.tour.click_row(names.first().map_or("", String::as_str));
    stop_at_both_sizes(walk, "a mixer's page");
}

/// The boxes of the first track's page follow every layout rule at the window's least size and at the pictures'.
fn a_tracks_boxes_show_whole_at_the_least_size_and_the_pictures(walk: &mut UiMainPaths<'_>) {
    walk.tour.open_track_page(&first_track(), TrackHalf::Track);
    stop_at_both_sizes(walk, "a track's page");
}

/// The page open now checked against the layout's rules at the window's least size and at the pictures', then left.
fn stop_at_both_sizes(walk: &mut UiMainPaths<'_>, name: &str) {
    walk.tour.at_least_size(|tour| {
        tour.stop_in_any_size();
    });
    walk.tour.stop_named(name);
    walk.leave();
}

/// The top bar's buttons where the person is, by their actions' names, from its left.
fn top_bar_actions(walk: &mut UiMainPaths<'_>) -> Vec<String> {
    let shown = walk.tour.door_window(|window| bar_buttons(&window.dispatcher(), &TOP_BAR_ORDER));
    shown.into_iter().map(|button| format!("{:?}", button.action)).collect()
}

/// The whole window by the arrows alone, from Arrange: Up past the glass's top reaches the top bar, whose every button
/// Left and Right reach and whose every button but those that sound, ask the system for a file or switch the box off
/// ENTER presses, whatever it opens closed by ESC; Left past its first reaches the sidebar's mode keys at its left,
/// Down from them the sidebar's list, and Up from the list's top the mode keys again; then the sidebar's foot.
fn the_whole_window_is_reached_by_the_arrows_alone(walk: &mut UiMainPaths<'_>) {
    let buttons = top_bar_actions(walk);
    let modes = crate::first_sidebar().modes.len();
    walk.press_times(UP, PRESSES_TO_AN_EDGE);
    let walked = walk.walk_along(|cursor| cursor.top_bar.clone());
    walk.tour.expect(walked == buttons, format!("the arrows reach {walked:?} of {buttons:?}"));
    for (at, name) in buttons.iter().enumerate() {
        if NEVER_PRESSED.iter().any(|id| format!("{id:?}") == *name) {
            continue;
        }
        walk.press_times(UP, PRESSES_TO_AN_EDGE);
        walk.press_times(LEFT, PRESSES_TO_AN_EDGE);
        walk.press_times(RIGHT, modes + at);
        let on = walk.keys_cursor().top_bar;
        walk.tour
            .expect(on.as_deref() == Some(name), format!("the arrows stop on {on:?}, not {name}"));
        walk.tour.press(&[ENTER]);
        while walk.can_go_back() {
            walk.tour.press(&[ESC]);
        }
        walk.arrange_still_opens(&format!("ENTER on {name}"));
    }
    walk.press_times(UP, PRESSES_TO_AN_EDGE);
    walk.press_times(LEFT, PRESSES_TO_AN_EDGE);
    let on_modes = walk.keys_cursor();
    walk.tour.expect(
        on_modes.top_bar.is_none() && on_modes.mode.is_some(),
        format!("Left past the top bar's first reaches the mode keys, not {on_modes:?}"),
    );
    walk.tour.press(&[DOWN]);
    let on_list = walk.keys_cursor();
    walk.tour.expect(on_list.mode.is_none(), "Down from the mode keys leaves them");
    walk.press_times(UP, PRESSES_TO_AN_EDGE);
    let back = walk.keys_cursor().mode;
    walk.tour.expect(back.is_some(), "Up from the sidebar's list reaches the mode keys");
    walk.tour.press(&[DOWN]);
    the_sidebars_foot_is_reached_by_the_arrows_alone(walk);
}

/// From a scene's header the keys cross Left to the sidebar and back, climb Up to the top bar and run Right to the
/// power button, its last key, and at each step one thing at most shows the keys' cursor, so that ENTER never presses
/// what the person cannot see is chosen (the scene's header stayed lit while the power button took ENTER).
fn the_keys_leave_a_scene_for_the_power_button_one_thing_under_the_cursor_at_each_step(
    walk: &mut UiMainPaths<'_>,
) {
    let Some(UiArrangeFirsts { scene, .. }) = UiArrangeFirsts::needed(walk) else {
        return;
    };
    walk.tour.click_place(scene.target, SINGLE_CLICK);
    walk.tour.press(&[LEFT]);
    walk.caption();
    walk.tour.press(&[RIGHT]);
    walk.caption();
    for key in [UP, RIGHT] {
        for _ in 0..PRESSES_TO_AN_EDGE {
            walk.tour.press(&[key]);
            walk.caption();
        }
    }
    let on = walk.keys_cursor().top_bar;
    walk.tour.expect(on.as_deref() == Some("Power"), format!("the top bar's last key is {on:?}"));
    walk.tour.press(&[DOWN]);
    // Climbing the sidebar's list showed each row's page over Arrange, which ESC closes.
    while walk.can_go_back() {
        walk.tour.press(&[ESC]);
    }
    walk.arrange_still_opens("the keys' climb from a scene to the power button");
}

/// In the Patterns mode, Down off its list's end reaches the foot's buttons, every one of which Left and Right reach,
/// Right from the last going to the glass and Left from the glass's edge coming back.
fn the_sidebars_foot_is_reached_by_the_arrows_alone(walk: &mut UiMainPaths<'_>) {
    let modes = crate::first_sidebar().modes;
    let patterns = modes.iter().position(|mode| mode.id == SidebarMode::Patterns);
    let (hint, row) =
        patterns.and_then(|at| sidebar_rows().into_iter().nth(at)).unwrap_or_default();
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint });
    walk.tour.click_row(row.as_deref().unwrap_or_default());
    walk.press_times(DOWN, PRESSES_TO_AN_EDGE);
    // The foot's buttons as they stand while the keys are on it: its Delete acts on the list's row there.
    let offered = walk.tour.door_window(|window| window.foot_buttons());
    let foot = walk.walk_along(|cursor| cursor.foot.clone());
    let offered: Vec<String> =
        offered.iter().map(|button| format!("{:?}", button.action)).collect();
    walk.tour.expect(
        !foot.is_empty() && foot == offered,
        format!("the foot reached {foot:?} of {offered:?}"),
    );
    let on_glass = walk.keys_cursor();
    walk.tour
        .expect(on_glass.foot.is_none(), format!("Right from the foot's last stays {on_glass:?}"));
    // The pattern's page shown opens on its first drawing, the cursor on its first note, from which Left goes along the
    // steps to the first and on off the glass.
    walk.press_times(LEFT, PRESSES_TO_AN_EDGE);
    let again = walk.keys_cursor().foot;
    walk.tour.expect(again.is_some(), "Left from the glass's edge comes back to the foot");
    walk.tour.press(&[UP]);
    // Moving along the list showed each row's page over Arrange, which ESC closes.
    while walk.can_go_back() {
        walk.tour.press(&[ESC]);
    }
    walk.arrange_still_opens("the arrows' walk");
}

/// A name Arrange shows, by its words alone.
#[derive(Deserialize)]
struct UiNameText {
    text: String,
}

/// The words of every name Arrange shows.
fn arrange_names(walk: &mut UiMainPaths<'_>) -> Vec<String> {
    let names: Vec<UiNameText> = walk.tour.ask(&UiDoorStep::Names);
    names.into_iter().map(|name| name.text).collect()
}

/// A clip and an empty cell in its column, the first such: the clip's row, its column among the tracks, and the empty
/// cell's row.
fn clip_and_empty_cell() -> Option<(usize, usize, usize)> {
    let arrange = crate::test_arrange();
    let columns = arrange.tracks().count();
    (0..columns).find_map(|column| {
        let held = |row: &&UiSceneRow| row.cells[column].clip.is_some();
        let clip = arrange.scenes.iter().position(|row| held(&row))?;
        let empty = arrange.scenes.iter().position(|row| !held(&row))?;
        Some((clip, column, empty))
    })
}

/// Arrange's cursor put on a cell by the keys: on the first scene's header by a click, down its rows, then right along
/// its row to the cell's place, the "+" columns counted among the places.
fn go_to_cell(walk: &mut UiMainPaths<'_>, scene: UiTargetId, (row, column): (usize, usize)) {
    let arrange = crate::test_arrange();
    let place = crate::arrange::clip_place(&arrange, row, column);
    let Some(rights) = place.and_then(|place| crate::arrange::rights_to(&arrange, row, &place))
    else {
        return walk.tour.fault(format!("Arrange has no cell at row {row}, column {column}"));
    };
    walk.tour.click_place(scene, SINGLE_CLICK);
    walk.tour.press(&vec![DOWN; row]);
    walk.tour.press(&vec![RIGHT; rights]);
}

/// I on the first scene's header inserts a scene, one more name on Arrange, which Bksp deletes again; C on a
/// clip copies it, and V on an empty cell of its column pastes it, one more of its name, which Bksp deletes
/// again: Arrange then shows the names it showed before, and undoing the four edits leaves the set as it was.
fn a_scene_is_added_and_deleted_and_a_clip_copied_pasted_and_deleted(walk: &mut UiMainPaths<'_>) {
    let Some(UiArrangeFirsts {
        scene: UiArrangeThing { name: scene, target: scene_place }, ..
    }) = UiArrangeFirsts::needed(walk)
    else {
        return;
    };
    let before = arrange_names(walk);
    walk.tour.click_place(scene_place, SINGLE_CLICK);
    walk.tour.press(&[INSERT]);
    let added = arrange_names(walk).len();
    walk.tour.expect(added == before.len() + 1, format!("I on {scene} adds no scene"));
    walk.tour.press(&[DELETE]);
    let left = arrange_names(walk);
    walk.tour.expect(left == before, format!("Bksp leaves {left:?}"));
    let Some((held, column, empty)) = clip_and_empty_cell() else {
        return walk.tour.fault("no track has a clip and an empty cell");
    };
    let clip = crate::test_arrange().scenes[held].cells[column]
        .clip
        .as_ref()
        .map(|clip| clip.name.clone())
        .unwrap_or_default();
    let count = |names: &[String]| names.iter().filter(|name| **name == clip).count();
    go_to_cell(walk, scene_place, (held, column));
    walk.tour.press(&[COPY]);
    go_to_cell(walk, scene_place, (empty, column));
    walk.tour.press(&[PASTE]);
    let pasted = arrange_names(walk);
    walk.tour.expect(count(&pasted) == count(&before) + 1, format!("V pastes no {clip}"));
    walk.tour.press(&[DELETE]);
    let left = arrange_names(walk);
    walk.tour.expect(left == before, format!("Bksp on the pasted {clip} leaves {left:?}"));
    walk.tour.press(&[UNDO; ARRANGE_EDITS_MADE]);
    walk.arrange_still_opens("Arrange's edits");
}

/// Every button of the top bar pressed, but those that sound or ask the system for a file: whatever it opens is
/// closed by ESC, and Arrange still opens a track after each.
fn every_top_bar_button_answers_and_arrange_still_opens(walk: &mut UiMainPaths<'_>) {
    let actions = TOP_BAR_ORDER.into_iter().flat_map(|bar| bar.commands());
    for id in actions.filter(|id| !NEVER_PRESSED.contains(id)) {
        let hint = hint(id);
        let _: Value = walk.tour.ask(&UiDoorStep::Button { hint });
        let caption = walk.caption();
        if !caption.is_empty() {
            walk.kinds.insert(kind_of(&caption));
        }
        while walk.can_go_back() {
            walk.tour.press(&[ESC]);
        }
        walk.arrange_still_opens(&format!("{id:?}"));
    }
}

/// The top bar's Export opens a dialog on the glass listing every export, its cursor moved by the arrows; its Cancel
/// button closes it (OK is never pressed: it asks the system for a folder).
fn the_export_dialog_lists_every_export_and_cancel_closes_it(walk: &mut UiMainPaths<'_>) {
    let hint_of = hint;
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: hint_of(Command::Export) });
    let shown: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
    let rows = shown.as_ref().map(|shown| shown.rows.len()).unwrap_or_default();
    walk.tour.expect(rows == ExportKind::ALL.len(), format!("Export opens {shown:?}"));
    walk.tour.press(&[DOWN, DOWN]);
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: hint_of(Command::Cancel) });
    let left: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
    walk.tour.expect(left.is_none(), "Cancel leaves the Export dialog open");
    walk.arrange_still_opens("the Export dialog");
}

/// Each way of asking to quit a set with unsaved changes asks first, and its "Quit without saving" quits, chosen by OK
/// clicked or by ENTER: Quit from the menu bar and the window's close button. OK clicked quit nothing before, the
/// click closing the dialog before OK was pressed. The edit made for it is undone after.
fn the_quit_dialogs_quit_without_saving_quits_by_ok_and_by_enter(walk: &mut UiMainPaths<'_>) {
    let ok = hint(Command::ChooseInDialog);
    walk.tour.door_window(|window| window.perform(chosen(Command::InsertScene)));
    let asks = [("Quit", chosen(Command::Quit)), ("the close button", UiUserInput::Closing)];
    for (way, asked) in asks {
        for answer in [UiQuitAnswer::Ok, UiQuitAnswer::Enter] {
            let quits = walk.tour.door().quits();
            let input = asked.clone();
            walk.tour.door_window(move |window| window.perform(input));
            walk.tour.press(&[NOTHING]);
            let shown: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
            walk.tour
                .expect(shown.is_some(), format!("{way} quits a set with unsaved changes unasked"));
            match answer {
                UiQuitAnswer::Ok => {
                    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: ok.clone() });
                }
                UiQuitAnswer::Enter => walk.tour.press(&[ENTER]),
            }
            let quit = walk.tour.door().quits() == quits + 1;
            walk.tour.expect(
                quit,
                format!("Quit without saving by {answer:?} after {way} does not quit"),
            );
        }
    }
    walk.tour.press(&[UNDO]);
}

/// The starting set's pattern clicked in the sidebar, the keys moved into the glass and its Roll chosen: the cursor
/// is in the roll, on the pattern's first note, never on the tab's word, so that Space takes that note away, undone
/// after (the user, 2026-12-14, where the cursor stood on the word "Roll" and the keys seemed to do nothing). What is
/// walked after it is walked in that new set.
fn the_starting_sets_pattern_takes_a_note_on_its_roll_chosen_from_the_glass(
    walk: &mut UiMainPaths<'_>,
) {
    let window = UiWindow::on_set(None).expect("a new set opens");
    let (hint, patterns) =
        rows_of_mode(UiDescriptionReader::of(window), SidebarMode::Patterns).unwrap_or_default();
    walk.tour.door_window(|window| window.perform(chosen(Command::NewSet)));
    walk.tour.press(&[NOTHING]);
    // The edits the walk undid leave the set changed since it opened, so that New asks first; YES starts it.
    let asked: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
    if asked.is_some() {
        walk.tour.press(&[ENTER]);
    }
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint });
    walk.tour.click_row(patterns.first().map_or("", String::as_str));
    walk.tour.press(&[RIGHT]);
    walk.tour.click(ROLL_TAB);
    let before = walk.tour.stop().shown.text;
    walk.tour.press(&[SPACE]);
    let edited = walk.tour.stop().shown.text;
    walk.tour.expect(edited != before, "Space on the starting set's Roll changes nothing shown");
    walk.tour.press(&[UNDO]);
}

/// How the quit dialog's first answer is chosen.
#[derive(Clone, Copy, Debug)]
enum UiQuitAnswer {
    Ok,
    Enter,
}

/// An action chosen, as the menu bar and the buttons send it.
fn chosen(action: Command) -> UiUserInput {
    UiUserInput::Action(UiChosenAction { action })
}

/// The song's list, opened by a click on the top bar's song button, stays open while the pointer crosses from the
/// button onto its rows, and closes once the pointer leaves both; Arrange still opens a track after.
fn the_song_list_closes_when_the_pointer_leaves_it(walk: &mut UiMainPaths<'_>) {
    let hint = hint(Command::Songs);
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint });
    let leaving: Option<crate::UiPointerLeaving> = walk.tour.ask(&UiDoorStep::PointerLeaves);
    let is_closed =
        leaving.as_ref().is_some_and(|leaving| leaving.stays_between && leaving.left.is_none());
    walk.tour.expect(
        is_closed,
        format!("the song list does not close as the pointer leaves: {leaving:?}"),
    );
    while walk.can_go_back() {
        walk.tour.press(&[ESC]);
    }
    walk.arrange_still_opens("the song list left by the pointer");
}

/// F1 opens Help on the keys list, Right shows its About tab at the same size, and ESC closes it; F1 opens it and F1
/// again closes it; Arrange opens a track after each.
fn the_keys_list_opens_and_closes_and_arrange_still_opens(walk: &mut UiMainPaths<'_>) {
    for closing in [ESC, KEYS_LIST] {
        walk.tour.press(&[KEYS_LIST]);
        let shown: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
        walk.tour.expect(shown.is_some(), "F1 opens no keys list");
        walk.tour.press(&[RIGHT]);
        let about: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
        let is_about = about.as_ref().is_some_and(|about| {
            !about.rows.is_empty() && shown.as_ref().is_some_and(|keys| keys.rows != about.rows)
        });
        walk.tour.expect(is_about, format!("Right on Help shows no About: {about:?}"));
        let size = |shown: &Option<crate::UiSubwindowShown>| {
            shown.as_ref().map(|shown| (shown.width.round(), shown.height.round()))
        };
        let is_same_size = size(&shown) == size(&about);
        walk.tour
            .expect(is_same_size, format!("Help's size changes with its tab: {shown:?} {about:?}"));
        walk.tour.press(&[closing]);
        let left: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
        walk.tour.expect(left.is_none(), format!("{closing} leaves the keys list open"));
        walk.arrange_still_opens(&format!("the keys list closed by {closing}"));
    }
}

/// The sidebar's rows, as the page shows them.
#[derive(Deserialize)]
struct UiSidebarRows {
    rows: Vec<String>,
}

fn sidebar_rows_shown(walk: &mut UiMainPaths<'_>) -> Vec<String> {
    let sidebar: UiSidebarRows = walk.tour.ask(&UiDoorStep::Sidebar);
    sidebar.rows
}

/// The label of the glass's first field, the highest and then the leftmost.
fn first_field(walk: &mut UiMainPaths<'_>) -> String {
    let places: UiFieldBoxes = walk.tour.ask(&UiDoorStep::Boxes);
    let mut fields: Vec<(String, UiPixelPosition)> = places.fields.into_iter().collect();
    fields.sort_by(|(_, one), (_, other)| {
        one.top.total_cmp(&other.top).then(one.left.total_cmp(&other.left))
    });
    fields.into_iter().next().map(|(label, _)| label).unwrap_or_default()
}

/// With a scale's page open and the Patterns mode then chosen, a click on the scale's first field, ESC closing the
/// picker where it opens one, and Left reach a row of the patterns, nothing but a text box typed into holding the web
/// engine's focus at each step (the user, 2026-12-14). Arrange still opens a track after.
fn left_from_a_field_reaches_the_rows_of_a_mode_just_chosen(walk: &mut UiMainPaths<'_>) {
    let sidebar = crate::first_sidebar();
    let hint = |id: SidebarMode| {
        let mode = sidebar.modes.iter().find(|mode| mode.id == id);
        mode.map(|mode| mode.hint.clone()).unwrap_or_default()
    };
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: hint(SidebarMode::Scales) });
    let scale = sidebar_rows_shown(walk).into_iter().next().unwrap_or_default();
    walk.tour.click_row(&scale);
    walk.tour.stop();
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: hint(SidebarMode::Patterns) });
    walk.tour.stop();
    let first = first_field(walk);
    walk.tour.click(&first);
    walk.tour.stop();
    let picker: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
    if picker.is_some() {
        walk.tour.press(&[ESC]);
        walk.tour.stop();
    }
    walk.tour.press(&[LEFT]);
    let cursor: UiCursorWords = walk.tour.ask(&UiDoorStep::Cursor);
    walk.tour.expect(
        cursor.sidebar.is_some(),
        format!("Left from {first}, the scale's first field, reaches no pattern: {cursor:?}"),
    );
    walk.tour.stop();
    walk.leave();
    walk.arrange_still_opens("Left from a field after a mode was chosen");
}

/// In the Scales mode, a click on the foot's Add adds a scale and opens its page; back on the list, N asks its new
/// name, typed into the dialog's box, ENTER renames it; Backspace deletes it, nothing using it, without a question,
/// the list's cursor going to the next scale, whose page shows. Arrange still opens a track after.
fn a_scale_is_added_renamed_and_deleted_from_the_sidebar(walk: &mut UiMainPaths<'_>) {
    let sidebar = crate::first_sidebar();
    let scales = sidebar.modes.into_iter().find(|mode| mode.id == SidebarMode::Scales);
    let mode_hint = scales.map(|mode| mode.hint).unwrap_or_default();
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: mode_hint });
    let before = sidebar_rows_shown(walk);
    let foot = walk.tour.door_window(|window| window.foot_buttons());
    let add = foot.into_iter().find(|button| button.action == Command::Add);
    let add_hint = add.map(|button| button.hint).unwrap_or_default();
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: add_hint });
    let caption = walk.caption();
    walk.tour.expect(!caption.is_empty(), "the foot's Add on the Scales list opens no page");
    walk.leave();
    let added = sidebar_rows_shown(walk).into_iter().find(|row| !before.contains(row));
    walk.tour.expect(added.is_some(), "the foot's Add on the Scales list adds no scale");
    walk.tour.click_row(&added.unwrap_or_default());
    walk.tour.press(&[RENAME]);
    let _: Value = walk.tour.ask(&UiDoorStep::TypeBox { text: RENAMED.to_string() });
    walk.tour.press(&[ENTER]);
    let rows = sidebar_rows_shown(walk);
    walk.tour
        .expect(rows.iter().any(|row| row == RENAMED), format!("N leaves the scales {rows:?}"));
    walk.tour.click_row(RENAMED);
    walk.tour.press(&[DELETE]);
    let rows = sidebar_rows_shown(walk);
    walk.tour.expect(rows == before, format!("Backspace leaves the scales {rows:?}"));
    let caption = walk.caption();
    walk.tour.expect(!caption.is_empty(), "the cursor on the next scale shows no page");
    walk.leave();
    walk.arrange_still_opens("a scale added, renamed and deleted");
}

/// As many kinds of page were opened as Arrange and the sidebar lead to: a track's, a scene's and a clip's from
/// Arrange, and a page of each of the sidebar's modes that lists a row.
fn every_kind_of_page_the_set_leads_to_was_opened(walk: &mut UiMainPaths<'_>) {
    let arrange = crate::test_arrange();
    let modes = sidebar_rows().into_iter().filter(|(_, row)| row.is_some()).count();
    let has_clip = arrange.scenes.iter().flat_map(|row| &row.cells).any(|cell| cell.clip.is_some());
    let arranged = [!arrange.scenes.is_empty(), arrange.tracks().next().is_some(), has_clip];
    let held_kinds = arranged.into_iter().filter(|is_held| *is_held).count() + modes;
    let opened = walk.kinds.len();
    walk.tour.expect(
        opened >= held_kinds,
        format!(
            "{opened} kinds of page opened ({:?}) of {held_kinds} the set leads to",
            walk.kinds
        ),
    );
}
