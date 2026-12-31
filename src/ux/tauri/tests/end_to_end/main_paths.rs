// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The main paths a person takes through the window, each done as a person does it and checked by what then shows,
//! walked by four tests side by side (tour.rs). Their paths come from what the window offers: Arrange's first track,
//! scene and clip opened by a double-click, by ENTER and by J in turn, a step of a clip's pattern edited by keys in a
//! box under its notes and undone; the first row of every sidebar mode, each opened one
//! of those ways; a track's number field stepped, cleared, typed and left at its end; every button of the top bar but
//! those that sound or ask the system for a file; the power button, the box switched off and woken by a click on a cell
//! and by a key, the window then as before; the keys from a scene's header to the top bar's last button, and at every
//! step one thing at most under the cursor and no button that has the web engine's focus; the keys list opened and
//! closed, Help's two tabs whole at the least size and a large one, its keys list reached whole by its chevrons at the
//! least size; the top bar whole at the least size, every button of it reached by the arrows there; a scale added from
//! the sidebar, renamed and deleted. Each page is left by ESC or by the llama, in turn, back to Arrange; Arrange must
//! open a track again after them. Every kind of page Arrange and the sidebar lead to must have been opened.

use std::collections::BTreeSet;
use std::path::Path;

use llamatron_core::editing::tab_name::TabName;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::availability::Availability;
use llamatron_model::commands::bars::TOP_BAR_ORDER;
use llamatron_model::commands::command::Command;
use llamatron_model::constants::tabs;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::generators::{accompaniment, arp, timing};
use llamatron_model::objects::global::glass_color::GlassColor;
use llamatron_model::objects::global::type_size::{TYPE_SIZE, TYPE_SIZES};
use llamatron_model::objects::pattern::rows::row_label;
use llamatron_model::objects::pattern::GROUPING;
use llamatron_model::pages::row_sections::RowSection;
use llamatron_model::pages::sidebar_modes::SidebarMode;
use llamatron_strings::text::labels::{
    MSG_FADES_TAB, MSG_KIND_LABEL, MSG_TIME_SHORT_LABEL, MSG_VELOCITY_PERCENT_LABEL,
};
use llamatron_strings::text::synths::MSG_PRESET_LABEL;
use llamatron_ux::actions::hint;
use llamatron_ux::description::button_bar::bar_buttons;
use llamatron_ux::description::details::{
    UiDetailsDescription, UiFieldControl, UiFieldDescription,
};
use llamatron_ux::testing::constants::ENGINE_FIELD;
use llamatron_ux::testing::live_pages::details;
use llamatron_ux::testing::{item_names, UiDescriptionReader};
use llamatron_ux::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use llamatron_ux::window::targets::UiTargetId;
use llamatron_ux::window::UiWindow;
use serde::Deserialize;
use serde_json::Value;

use crate::arrange::open_dropped;
use crate::constants::{
    DOUBLE_CLICK, DOWN, JUMP, KIT_PATTERN, KIT_PICTURES, LEAST_SIZE, LEFT, MANY_TRACKS_SCENE,
    MANY_TRACKS_SET, MELODIC_PATTERN, NEXT_GLASS, NOTHING, PICTURES_WINDOW, REMOVE_STEP_KEY,
    RENAME, RIGHT, ROLL_PICTURES, SINGLE_CLICK, UNDO, UP,
};
use crate::details::{
    cut_columns, open_tests_clip, UiColumnRow, UiFieldBoxes, UiGlassType, UiPixelPosition,
};
use crate::dialog_tabs::{problems_of_rule, NOTHING_RUNS_PAST_RULE};
use crate::lists::{choose_mode, cursor_after, UiCursorWords};
use crate::pattern_in_use::open_from_sidebar;
use crate::tour::{kind_of, UiTour};
use crate::window::UiTopBarShown;
use crate::{first_track, least_window, status, UiDoorStep, UiPageBox};

/// The keys a person opens and leaves with, as the web engine names them.
const ENTER: &str = "Enter";
const ESC: &str = "Escape";
const SPACE: &str = " ";
const KEYS_LIST: &str = "F1";
/// The windows that the buttons of a track's page open, each of which the user guide shows.
const TRACK_WINDOWS: [TabName; 5] =
    [tabs::CC_LANES, tabs::CHORDS, tabs::ARP, tabs::ACCOMPANIMENT, tabs::TIMING];
/// The fields of the window Style that a step up changes, and the modes that the window is in after each step.
const STYLE_MODES: [(&str, &[&str]); 2] = [
    (MSG_PRESET_LABEL, &[accompaniment::MSG_GUITAR]),
    (
        accompaniment::MSG_MODE_LABEL,
        &[accompaniment::MSG_KEYS_BAND, accompaniment::MSG_STRUM, accompaniment::MSG_VOICE_LEADING],
    ),
];
pub(crate) const DELETE: &str = "Backspace";
/// The name a scale added by the walk is renamed to.
const RENAMED: &str = "walked scale";
/// The keys that step a value up and down and clear it, and digits that type a number past any number field's end.
const STEP_UP: &str = "]";
const STEP_DOWN: &str = "[";
const CLEAR: &str = "Backspace";
/// The digit typed four times, past the end of the number field's range, and how many times it is typed.
const PAST_THE_END: (i64, usize) = (9, 4);
/// The edits the number field's path makes, which it undoes so that the set is left as it was.
const EDITS_MADE: usize = 3;
/// Help's tabs, by their titles, each with the key that shows it from the other.
const HELP_TABS: [(&str, &str); 2] = [("Keyboard Navigation", LEFT), ("About", RIGHT)];
/// The sizes Help is held whole at: the window's least, and the pictures' size.
fn help_sizes() -> Vec<(u32, u32)> {
    vec![least_window(), PICTURES_WINDOW]
}

/// What a pattern's notes are drawn on, a melodic one's and a kit's, as the pictures of them are named.
const ROLL: &str = "Roll";
const KIT: &str = "Kit";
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
/// MIDI, which list the files of a folder of the computer; New, which starts another set, and is pressed
/// where a walk goes on in the new one; and Power, which switches the box off and has a walk of its own (boot.rs).
const NEVER_PRESSED: [Command; 5] =
    [Command::NewSet, Command::Play, Command::Open, Command::ImportMidi, Command::Power];

/// The top bar's button the keys press, which opens a dialog.
const PRESSED_BY_ENTER: Command = Command::Export;

/// The ways a person opens what they point at.
#[derive(Clone, Copy, Debug)]
enum UiWayIn {
    DoubleClick,
    Enter,
    Jump,
}

const WAYS_IN: [UiWayIn; 3] = [UiWayIn::DoubleClick, UiWayIn::Enter, UiWayIn::Jump];

/// The walk: the tour's door, the kinds of page opened (by their captions' kinds), and whether the next page is left
/// by ESC or by the llama.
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

    /// Back to Arrange from a page, by ESC (as many times as pages were shown since Arrange) or by the llama, in turn.
    fn leave(&mut self) {
        let by = if self.is_left_by_escape { "ESC" } else { "the llama" };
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

    /// ESC pressed until nothing is left to go back from.
    fn back_to_arrange(&mut self) {
        while self.can_go_back() {
            self.tour.press(&[ESC]);
        }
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
        let track = thing(&track.name, track.target);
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
}

/// Each sidebar mode's title, and its first row, where it has one.
fn sidebar_rows() -> Vec<(String, Option<String>)> {
    let mut reader = UiDescriptionReader::new();
    let first_row = |reader: &mut UiDescriptionReader, title: &str| {
        reader.show_mode(title);
        let rows = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
        // A row by the words the glass shows it by, as a groove's "(no groove)"; a group's heading opens no page.
        let first = rows.into_iter().find(|row| row.group.is_none())?;
        first.cells.first().cloned()
    };
    let with_first_row = |mode: SidebarMode| {
        let row = first_row(&mut reader, mode.title());
        (mode.title().to_string(), row)
    };
    SidebarMode::ALL.into_iter().map(with_first_row).collect()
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
    every_sidebar_modes_first_row_opens(&mut walk);
    every_top_bar_button_answers_and_arrange_still_opens(&mut walk);
    the_export_dialog_lists_every_export_and_cancel_closes_it(&mut walk);
    the_keys_list_opens_and_closes_and_arrange_still_opens(&mut walk);
    a_scale_is_added_renamed_and_deleted_from_the_sidebar(&mut walk);
    left_from_a_field_reaches_the_rows_of_a_mode_just_chosen(&mut walk);
    a_click_on_the_questions_quit_quits(&mut walk);
    every_kind_of_page_the_set_leads_to_was_opened(&mut walk);
}

/// Every region of the window reached by the arrows alone.
pub(crate) fn reach_every_region_by_the_arrows(tour: &mut UiTour) {
    let mut walk = UiMainPaths::new(tour);
    the_whole_window_is_reached_by_the_arrows_alone(&mut walk);
    the_keys_leave_a_scene_for_silence_one_thing_under_the_cursor_at_each_step(&mut walk);
}

/// A pattern's drawings, the top bar, the status, a track's tiles and two of its windows, a mixer's tiles, a scene's
/// page and its windows, two windows of a clip, a scale's page and Help shown whole from the window's least size to its
/// larger ones.
pub(crate) fn show_pages_whole_at_every_size(tour: &mut UiTour) {
    let mut walk = UiMainPaths::new(tour);
    a_patterns_drawings_keep_their_rules_at_every_size_and_type_size(&mut walk);
    every_part_stands_where_it_stood_once_the_type_is_changed_and_changed_back(&mut walk);
    walk.tour.at_least_size(the_top_bar_shows_every_button_whole_and_the_arrows_reach_each);
    if let Some(UiArrangeFirsts { clip, .. }) = UiArrangeFirsts::needed(&mut walk) {
        status::every_message_is_read_over_the_page(walk.tour, clip.target);
    }
    an_instruments_tiles_show_whole_at_the_least_size_and_the_pictures(&mut walk);
    a_tracks_windows_show_whole_at_the_least_size_and_the_pictures(&mut walk);
    a_mixers_tiles_show_whole_at_the_least_size_and_the_pictures(&mut walk);
    a_scenes_page_and_windows_show_whole_at_the_least_size_and_the_pictures(&mut walk);
    a_clips_windows_show_whole_at_the_least_size_and_the_pictures(&mut walk);
    a_scales_page_shows_whole_at_the_least_size_and_the_pictures(&mut walk);
    helps_tabs_show_every_text_whole_at_the_least_size_and_a_large_one(&mut walk);
    helps_keys_list_is_reached_whole_by_its_chevrons_at_the_least_size(&mut walk);
    a_scene_of_many_tracks_shows_whole_at_both_sizes(&mut walk);
    tour.expect_no_idle_rule();
}

/// A pattern edited on its Roll, in the boxes under its notes and in its dialogs, by keys and by clicks, and listened
/// to; from the starting set's pattern on, in the new set opened for it.
pub(crate) fn edit_a_pattern_by_keys_and_clicks(tour: &mut UiTour) {
    let mut walk = UiMainPaths::new(tour);
    a_patterns_step_is_edited_by_keys_in_a_box_under_its_notes(&mut walk);
    a_kits_drawing_shows_on_every_glass_listened_to(&mut walk);
    the_starting_sets_pattern_takes_a_note_on_its_roll_chosen_from_the_glass(&mut walk);
    crate::roll::the_roll_takes_a_note_dragged_and_stretched_by_the_mouse(walk.tour);
    walk.tour.listen_on_every_glass(ROLL_PICTURES);
    crate::chord_window::a_chords_window_stays_one_size_as_each_list_changes_it(walk.tour);
    crate::dialog_tabs::a_patterns_page_and_manipulates_tabs_show_whole_at_the_least_size(
        walk.tour,
    );
}

/// Arrange's first track, scene and clip opened, each by one of the ways in.
fn arranges_first_track_scene_and_clip_open_by_each_way_in(walk: &mut UiMainPaths<'_>) {
    let Some(UiArrangeFirsts { track, scene, clip }) = UiArrangeFirsts::needed(walk) else {
        return;
    };
    for (thing, way) in [track, scene, clip].into_iter().zip(WAYS_IN) {
        walk.open(&thing.name, way, UiPlace::Glass(thing.target));
    }
}

/// Each mode of the sidebar that has a row chosen by its icon, and its first row opened, the modes taking the ways in in
/// turn; Arrange still opens a track after.
fn every_sidebar_modes_first_row_opens(walk: &mut UiMainPaths<'_>) {
    let rows = sidebar_rows().into_iter().filter_map(|(title, row)| Some((title, row?)));
    for ((title, row), way) in rows.zip(WAYS_IN.into_iter().cycle()) {
        choose_mode(walk.tour, &title);
        walk.open(&row, way, UiPlace::Sidebar);
    }
    walk.arrange_still_opens("every mode");
}

/// The window opens with no dialog over it.
fn the_window_opens_on_no_dialog(walk: &mut UiMainPaths<'_>) {
    let shown: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
    walk.tour.expect(shown.is_none(), format!("the window opens on a dialog: {shown:?}"));
}

/// The sidebar's heading, which names the mode shown, of all that the sidebar's answer contains.
#[derive(Deserialize)]
struct UiSidebarHeading {
    heading: String,
}

fn sidebar_heading(walk: &mut UiMainPaths<'_>) -> String {
    let sidebar: UiSidebarHeading = walk.tour.ask(&UiDoorStep::Sidebar);
    sidebar.heading
}

/// Whether a digit types a number into a field.
fn is_number_field(field: &&UiFieldDescription) -> bool {
    matches!(field.control, UiFieldControl::Gauge { .. } | UiFieldControl::Stepped)
}

/// Ctrl+L pressed on Arrange's glass, the cursor on a clip, shows the second mode; Ctrl+M on the first track's page with
/// the cursor on a field a digit types into shows the third, and the page stays, and a digit there types into the
/// field, the mode staying.
fn a_control_key_chooses_a_mode_from_the_glass_and_from_a_number_field(walk: &mut UiMainPaths<'_>) {
    let mut titles = SidebarMode::ALL.into_iter().map(SidebarMode::title).skip(1);
    let second_heading = titles.next().unwrap_or_default();
    let third_heading = titles.next().unwrap_or_default();
    let Some(UiArrangeFirsts { clip, .. }) = UiArrangeFirsts::needed(walk) else {
        return;
    };
    walk.tour.click_place(clip.target, SINGLE_CLICK);
    walk.tour.press(&[SECOND_MODE]);
    let heading = sidebar_heading(walk);
    walk.tour.expect(heading == second_heading, format!("Ctrl+L on a clip shows {heading:?}"));
    let first_tab = first_track_tab();
    let typed = first_tab.as_ref().and_then(|tab| tab.fields().find(is_number_field));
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
    let number = first_tab.as_ref().and_then(|tab| tab.fields().find(is_number_field));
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

/// A clip's pattern's steps edited in the box Velocity under its Roll: Up from the box's button puts the cursor on the
/// box's lowest row, Accent, and Up again on Velocity, where [ steps the cursor's step's value, and undo puts it back;
/// F1 opens the keys list over it.
fn a_patterns_step_is_edited_by_keys_in_a_box_under_its_notes(walk: &mut UiMainPaths<'_>) {
    let Some(UiArrangeFirsts { clip, .. }) = UiArrangeFirsts::needed(walk) else {
        return;
    };
    walk.tour.click_place(clip.target, SINGLE_CLICK);
    walk.tour.press(&[ENTER]);
    walk.tour.click(RowSection::Velocity.label());
    walk.tour.press(&[UP, UP]);
    let shown = |walk: &mut UiMainPaths<'_>| walk.tour.stop().shown.text;
    let before = shown(walk);
    walk.tour.press(&[STEP_DOWN]);
    let edited = shown(walk);
    walk.tour.expect(edited != before, "[ on a step's Velocity changes nothing shown");
    walk.tour.press(&[UNDO]);
    let undone = shown(walk);
    walk.tour.expect(undone == before, "undo on a pattern's steps leaves them changed");
    walk.leave();
    // On the page of the pattern alone one button is named Timing; the page of the clip has its generator's too.
    open_from_sidebar(walk.tour, &clip.name);
    a_click_on_a_row_of_choices_opens_its_picker_under_the_cell(walk);
    walk.tour.press(&[KEYS_LIST]);
    walk.tour.name_look("the keys list over a pattern");
    walk.tour.press(&[KEYS_LIST]);
    walk.leave();
}

/// In the box Timing under a pattern's Roll, the blank step before the cursor's removed so that the first step has a
/// note, one click on the first cell of the row Dot opens its choices in a dropdown just under the cell, lined up
/// with it (3373 B); ESC closes it, and undo puts the blank step back.
fn a_click_on_a_row_of_choices_opens_its_picker_under_the_cell(walk: &mut UiMainPaths<'_>) {
    walk.tour.press(&[LEFT, REMOVE_STEP_KEY]);
    walk.tour.click(RowSection::Timing.label());
    let label = row_label(PatternRowWords::DOT).to_string();
    let clicked: UiRowCellClicked =
        walk.tour.ask(&UiDoorStep::ClickRowCell { label: label.clone() });
    if let Some(error) = clicked.error {
        return walk.tour.fault(error);
    }
    let shown = clicked.subwindow;
    let is_under = shown.as_ref().is_some_and(|shown| shown.is_in_place && !shown.rows.is_empty());
    walk.tour.expect(is_under, format!("the picker of {label} is under no cell: {shown:?}"));
    walk.tour.name_look("a step's choices under its cell");
    walk.tour.press(&[ESC]);
    let closed: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
    walk.tour.expect(closed.is_none(), format!("ESC leaves the picker of {label} open"));
    walk.tour.press(&[UNDO]);
}

/// What a click on a row's cell left open: the subwindow, none where it opened none; or why no cell was clicked.
#[derive(Deserialize)]
struct UiRowCellClicked {
    subwindow: Option<crate::UiSubwindowShown>,
    error: Option<String>,
}

/// The list of a mode of the sidebar opened, and its items' names, as a window on the same set describes them.
pub(crate) fn open_mode(
    tour: &mut UiTour,
    mut reader: UiDescriptionReader,
    shown: SidebarMode,
) -> Vec<String> {
    choose_mode(tour, shown.title());
    reader.show_mode(shown.title());
    reader.sidebar().map(|sidebar| item_names(&sidebar.list)).unwrap_or_default()
}

/// A melodic pattern's Roll and a kit pattern's Kit, as the sidebar opens them, at the window's least size at every type
/// size, and in larger windows at the type's first size: the roll fills the glass (layout rule 19), no scroll box or
/// status cuts a text (rules 16 and 38), and every text is on the drawing's lines with the cursor's outline around its
/// cell's value (rule 30); the window left at the pictures' size and the type size it opens with.
fn a_patterns_drawings_keep_their_rules_at_every_size_and_type_size(walk: &mut UiMainPaths<'_>) {
    for (drawing, pattern) in [(ROLL, MELODIC_PATTERN), (KIT, KIT_PATTERN)] {
        open_from_sidebar(walk.tour, pattern);
        let least = least_window();
        let _: String = walk.tour.ask(&UiDoorStep::Size { width: least.0, height: least.1 });
        walk.tour.press(&[SMALLER_TYPE; TYPE_SIZES.len()]);
        for percent in TYPE_SIZES {
            hold_a_patterns_drawing(walk, drawing, least, percent);
            walk.tour.press(&[LARGER_TYPE]);
        }
        let starting = TYPE_SIZE.default_value();
        let first = TYPE_SIZES.iter().position(|each| *each == starting);
        let larger = TYPE_SIZES.len() - 1 - first.unwrap_or_default();
        walk.tour.press(&vec![SMALLER_TYPE; larger]);
        for (width, height) in LARGER_PATTERN_WINDOWS {
            let _: String = walk.tour.ask(&UiDoorStep::Size { width, height });
            hold_a_patterns_drawing(walk, drawing, (width, height), starting);
        }
        let _: String = walk
            .tour
            .ask(&UiDoorStep::Size { width: PICTURES_WINDOW.0, height: PICTURES_WINDOW.1 });
    }
    walk.leave();
}

/// Checks a pattern's drawing, as the window shows it at a size and a type size, against the rules of a pattern's
/// drawings.
fn hold_a_patterns_drawing(
    walk: &mut UiMainPaths<'_>,
    drawing: &str,
    (width, height): (u32, u32),
    percent: i64,
) {
    let report = walk.tour.read_stop();
    let broken: Vec<&String> = report
        .layout_problems()
        .iter()
        .filter(|each| PATTERN_RULES.iter().any(|rule| each.starts_with(rule)))
        .collect();
    let at = format!("a pattern's {drawing} at {width} by {height}, type {percent}%: {broken:?}");
    walk.tour.expect(broken.is_empty(), at);
    walk.tour.name_look(&format!("a pattern's {drawing} {width} wide type {percent}"));
}

/// The time signatures chosen over a pattern's notes, each with the grouping chosen for it (UX-77's examples, and 9/8
/// counted 2+2+2+3); the sidebar's tour stops at the songs' own 4/4.
const SHOWN_METERS: [(&str, Option<&str>); 4] =
    [("3/4", None), ("6/8", None), ("7/8", None), ("9/8", Some("2+2+2+3"))];
/// A field of choices over a pattern's notes given a value as a person gives it: a click on the field opens its
/// picker, and a click on the value's row chooses it.
fn choose_over_notes(tour: &mut UiTour, label: &str, value: &str) {
    tour.click(label);
    tour.click(value);
    let field: UiFieldShown = tour.ask(&UiDoorStep::Field { label: label.to_string() });
    let is_shown = field.value.as_deref() == Some(value);
    tour.expect(is_shown, format!("{label} shows {:?}, not {value}", field.value));
}

/// A melodic pattern's Roll, as the sidebar opens it, a stop in each meter other than the songs', for a person to see the
/// lines of its bars, groups, beats and steps.
pub(crate) fn a_patterns_roll_is_shown_in_each_meter(tour: &mut UiTour) {
    open_from_sidebar(tour, MELODIC_PATTERN);
    for (meter, grouping) in SHOWN_METERS {
        choose_over_notes(tour, MSG_TIME_SHORT_LABEL, meter);
        if let Some(grouping) = grouping {
            choose_over_notes(tour, GROUPING.label(), grouping);
        }
        tour.stop_named(&format!("pattern {ROLL} in {meter}"));
    }
}

/// A kit pattern's Kit, as the sidebar opens it, shown while the pattern is listened to, on every glass color.
fn a_kits_drawing_shows_on_every_glass_listened_to(walk: &mut UiMainPaths<'_>) {
    open_from_sidebar(walk.tour, KIT_PATTERN);
    walk.tour.listen_on_every_glass(KIT_PICTURES);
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

/// On Arrange, the first track's page, a dropdown opened on it, a pattern's Roll, and Help's keys list over a page, at
/// the pictures' size: the type made a size larger and then smaller again, or smaller and then
/// larger again, leaves every element of the window the place and size it had on the page as it opened.
fn every_part_stands_where_it_stood_once_the_type_is_changed_and_changed_back(
    walk: &mut UiMainPaths<'_>,
) {
    expect_parts_unmoved_by_the_type(walk.tour, "Arrange");
    walk.tour.open_track_page(&first_track());
    expect_parts_unmoved_by_the_type(walk.tour, "a track's page");
    walk.tour.press(&[KEYS_LIST]);
    expect_parts_unmoved_by_the_type(walk.tour, "Help over a track's page");
    walk.tour.press(&[ESC]);
    walk.tour.click(ENGINE_FIELD);
    expect_parts_unmoved_by_the_type(walk.tour, "the Engine's picker");
    walk.tour.press(&[ESC]);
    walk.leave();
    open_from_sidebar(walk.tour, MELODIC_PATTERN);
    expect_parts_unmoved_by_the_type(walk.tour, "a pattern's Roll");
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
/// at the pictures' size, the window left at the pictures' size.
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
            walk.tour.name_look(&format!("Help {tab} {width} wide"));
        }
    }
    walk.tour.press(&[ESC]);
}

/// Help's keys list at the window's least size, opened by F1, behaves as a column group's row of columns: from its
/// first end, each click on its after-chevron moves it by one whole column until its last end, every column reached
/// whole on the way, none ever cut at either end, and no chevron ever over its text; ESC closes it.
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
    tour.name_look("the keys list's last end at the least size");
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

/// Where the keys' cursor is outside the glass: on a button of the top bar or of the sidebar's foot, by its action.
#[derive(Deserialize, Debug)]
struct UiKeysCursor {
    top_bar: Option<String>,
    foot: Option<String>,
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
}

/// The buttons of the bar that the keys' cursor is on, from its first to its last by Right.
fn walk_along(tour: &mut UiTour, read: fn(&UiKeysCursor) -> Option<String>) -> Vec<String> {
    tour.press(&[LEFT; PRESSES_TO_AN_EDGE]);
    let mut walked: Vec<String> = Vec::new();
    while let Some(on) = read(&tour.ask(&UiDoorStep::Cursor)) {
        if walked.last() == Some(&on) || walked.len() > PRESSES_TO_AN_EDGE {
            break;
        }
        walked.push(on);
        tour.press(&[RIGHT]);
    }
    walked
}

/// The layout rules of the top bar, by the start of their problems: nothing runs past the bar or over another (3), it
/// starts and ends on the edges of the context bar (13) and has as much room at one end as at the other (14), and its
/// buttons are one height on one line (33).
const WHOLE_TOP_BAR_RULES: [&str; 4] = [NOTHING_RUNS_PAST_RULE, "13:", "14:", "33:"];

/// On Arrange at the window's size as it is: the top bar shows every button the window offers and follows its layout
/// rules, the arrows reach each button in its order, and the glass has its next color by its key.
fn the_top_bar_shows_every_button_whole_and_the_arrows_reach_each(tour: &mut UiTour) {
    let offered = top_bar_actions(tour);
    let shown: UiTopBarShown = tour.ask(&UiDoorStep::TopBar);
    let drawn = shown.button_names();
    tour.expect(drawn == offered, format!("the top bar shows {drawn:?} of {offered:?}"));
    let broken: Vec<String> =
        WHOLE_TOP_BAR_RULES.iter().flat_map(|rule| problems_of_rule(tour, rule)).collect();
    tour.expect(broken.is_empty(), format!("the top bar breaks {broken:?}"));
    tour.name_look("Top bar at the least size");
    tour.press(&[UP; PRESSES_TO_AN_EDGE]);
    let walked = walk_along(tour, |cursor| cursor.top_bar.clone());
    tour.expect(walked == offered, format!("the arrows reach {walked:?}, not {offered:?}"));
    tour.press(&[DOWN, NEXT_GLASS]);
    let after: UiTopBarShown = tour.ask(&UiDoorStep::TopBar);
    tour.expect(shown.glass != after.glass, "the key of the next glass color changes none");
    tour.press(&vec![NEXT_GLASS; GlassColor::ALL.len() - 1]);
}

/// The first track's page, the cursor on the first field of its first tile, follows every layout rule at the window's
/// least size and at the pictures'.
fn an_instruments_tiles_show_whole_at_the_least_size_and_the_pictures(walk: &mut UiMainPaths<'_>) {
    walk.tour.open_track_page(&first_track());
    walk.tour.press(&[DOWN]);
    stop_at_both_sizes(walk, "an instrument's page");
}

/// The first mixer's page follows every layout rule at the window's least size and at the pictures'.
fn a_mixers_tiles_show_whole_at_the_least_size_and_the_pictures(walk: &mut UiMainPaths<'_>) {
    let names = open_mode(walk.tour, UiDescriptionReader::new(), SidebarMode::Mixers);
    walk.tour.click_row(names.first().map_or("", String::as_str));
    stop_at_both_sizes(walk, "a mixer's page");
}

/// The windows of the first track follow every layout rule at the window's least size, Timing with one of its boxes on,
/// Arp with its Offsets on and Style in each of its modes too, and at the pictures'.
fn a_tracks_windows_show_whole_at_the_least_size_and_the_pictures(walk: &mut UiMainPaths<'_>) {
    for window in TRACK_WINDOWS {
        walk.tour.open_track_page(&first_track());
        show_window_whole(walk, "a track's", &window.label());
    }
    walk.tour.open_track_page(&first_track());
    walk.tour.click(timing::MSG_TAB_LABEL);
    walk.tour.at_least_size(|tour| {
        show_switch_on(tour, timing::MSG_RUSH_HEADING, "Timing with Rush on least size");
        tour.press(&[NEXT_GLASS]);
        tour.name_look("Timing over the blue page least size");
        tour.press(&[NEXT_GLASS]);
    });
    walk.leave();
    walk.tour.open_track_page(&first_track());
    walk.tour.click(arp::MSG_TAB_LABEL);
    walk.tour.at_least_size(|tour| {
        tour.turn_on_switches();
        tour.stop_in_any_size();
        tour.name_look("Arp with Offsets on least size");
        tour.press(&[UNDO, UNDO]);
    });
    walk.leave();
    walk.tour.open_track_page(&first_track());
    walk.tour.click(accompaniment::MSG_TAB_LABEL);
    walk.tour.at_least_size(each_mode_of_style_shows_whole);
    walk.leave();
}

/// The window Style follows every layout rule in each of its modes: the guitar's with a preset, which turns its boxes on,
/// and then the others, all undone.
fn each_mode_of_style_shows_whole(tour: &mut UiTour) {
    for (stepped, modes) in STYLE_MODES {
        // The click opens the field's list, and ESC closes it with the cursor on the field.
        tour.click(stepped);
        tour.press(&[ESC]);
        for mode in modes {
            tour.press(&[STEP_UP]);
            tour.stop_in_any_size();
            tour.name_look(&format!("Style in {mode} mode on{LEAST_SIZE}"));
        }
    }
    tour.press(&[UNDO; STYLE_MODES.len()]);
}

/// A switch of the tab shown clicked, its box on beside the others that are off, and undone.
fn show_switch_on(tour: &mut UiTour, switch: &str, look: &str) {
    let _: Value = tour.ask(&UiDoorStep::ClickToggle { label: switch.to_string() });
    tour.name_look(look);
    tour.press(&[UNDO]);
}

/// The first scene's page, with its settings over the notes of its tracks, and its windows follow every layout rule at
/// the window's least size, Fades with one of its boxes on too, and at the pictures'.
fn a_scenes_page_and_windows_show_whole_at_the_least_size_and_the_pictures(
    walk: &mut UiMainPaths<'_>,
) {
    let Some(UiArrangeFirsts { scene, .. }) = UiArrangeFirsts::needed(walk) else { return };
    let owner = "a scene's";
    walk.tour.click_place(scene.target, DOUBLE_CLICK);
    show_at_both_sizes(walk, &format!("{owner} notes"));
    for window in [tabs::FADES, tabs::RESET_DRAWS] {
        walk.tour.click_place(scene.target, DOUBLE_CLICK);
        show_window_whole(walk, owner, &window.label());
    }
    walk.tour.click_place(scene.target, DOUBLE_CLICK);
    walk.tour.click(MSG_FADES_TAB);
    walk.tour.at_least_size(|tour| {
        show_switch_on(tour, MSG_VELOCITY_PERCENT_LABEL, "Fades with Velocity on least size");
    });
    walk.leave();
}

/// The page of a scene of many tracks, some of which play one note together, at the pictures' size, and in the window's
/// least size on the glass's other color.
fn a_scene_of_many_tracks_shows_whole_at_both_sizes(walk: &mut UiMainPaths<'_>) {
    open_dropped(walk.tour, Path::new(MANY_TRACKS_SET));
    walk.tour.click(MANY_TRACKS_SCENE);
    walk.tour.press(&[ENTER]);
    walk.tour.stop_in_any_size();
    walk.tour.name_look("the notes of many tracks");
    walk.tour.at_least_size(|tour| {
        tour.press(&[NEXT_GLASS]);
        tour.stop_in_any_size();
        tour.name_look(&format!("the notes of many tracks on Blue{LEAST_SIZE}"));
        tour.press(&[NEXT_GLASS]);
    });
    walk.leave();
}

/// The windows Fades and Timing of the tests' clip follow every layout rule at the window's least size and at the
/// pictures'.
fn a_clips_windows_show_whole_at_the_least_size_and_the_pictures(walk: &mut UiMainPaths<'_>) {
    for window in [tabs::FADES, tabs::TIMING] {
        open_tests_clip(walk.tour);
        show_window_whole(walk, "a clip's", &window.label());
    }
}

/// The window that a button of the page opens at the window's least size and at the pictures', then Back to Arrange.
fn show_window_whole(walk: &mut UiMainPaths<'_>, owner: &str, title: &str) {
    walk.tour.click(title);
    show_at_both_sizes(walk, &format!("{owner} {title}"));
}

/// What is open, a page or a window, at the window's least size and at the pictures', then Back to Arrange.
fn show_at_both_sizes(walk: &mut UiMainPaths<'_>, name: &str) {
    let show = |tour: &mut UiTour, size: &str| {
        tour.stop_in_any_size();
        tour.name_look(&format!("{name}{size}"));
    };
    walk.tour.at_least_size(|tour| show(tour, LEAST_SIZE));
    show(walk.tour, "");
    walk.leave();
}

/// The page of the sidebar's first scale, its notes on a keyboard, at the window's least size and at the pictures',
/// with the list of its kinds of scale, which scrolls, open and then closed.
fn a_scales_page_shows_whole_at_the_least_size_and_the_pictures(walk: &mut UiMainPaths<'_>) {
    choose_mode(walk.tour, SidebarMode::Scales.title());
    let scale = sidebar_rows_shown(walk).into_iter().next().unwrap_or_default();
    walk.tour.click_row(&scale);
    walk.tour.click(MSG_KIND_LABEL);
    walk.tour.at_least_size(|tour| {
        tour.stop_in_any_size();
    });
    walk.tour.press(&[ESC]);
    stop_at_both_sizes(walk, "a scale's page");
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
fn top_bar_actions(tour: &mut UiTour) -> Vec<String> {
    let shown =
        tour.door_window(|window| bar_buttons(&window.dispatcher(), &window.shown_top_bars()));
    shown.into_iter().map(|button| format!("{:?}", button.action)).collect()
}

/// The whole window by the arrows alone, from Arrange: Up past the page's top reaches the top bar, whose every button
/// Left and Right reach, and ENTER presses the one the keys are on, whatever it opens closed by ESC; then the foot of a
/// list opened.
fn the_whole_window_is_reached_by_the_arrows_alone(walk: &mut UiMainPaths<'_>) {
    let buttons = top_bar_actions(walk.tour);
    walk.press_times(UP, PRESSES_TO_AN_EDGE);
    let walked = walk_along(walk.tour, |cursor| cursor.top_bar.clone());
    walk.tour.expect(walked == buttons, format!("the arrows reach {walked:?} of {buttons:?}"));
    walk.press_times(LEFT, PRESSES_TO_AN_EDGE);
    let pressed = format!("{PRESSED_BY_ENTER:?}");
    let at = buttons.iter().position(|name| *name == pressed).unwrap_or_default();
    walk.press_times(RIGHT, at);
    walk.tour.press(&[ENTER]);
    let opened: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
    walk.tour.expect(opened.is_some(), format!("ENTER on {pressed} opens nothing"));
    walk.back_to_arrange();
    walk.arrange_still_opens(&format!("ENTER on {pressed}"));
    walk.tour.press(&[DOWN]);
    the_sidebars_foot_is_reached_by_the_arrows_alone(walk);
}

/// From a scene's header the keys cross Left to the sidebar and back, climb Up to the top bar and run Right to Silence,
/// its last button, and at each step one thing at most shows the keys' cursor, so that ENTER never presses what the
/// person cannot see is chosen.
fn the_keys_leave_a_scene_for_silence_one_thing_under_the_cursor_at_each_step(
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
        let mut on: Option<UiCursorWords> = None;
        for _ in 0..PRESSES_TO_AN_EDGE {
            let now = cursor_after(walk.tour, &[key]);
            walk.caption();
            if on.replace(now.clone()) == Some(now) {
                break;
            }
        }
    }
    let on = walk.keys_cursor().top_bar;
    let last = format!("{:?}", Command::Silence);
    walk.tour.expect(on.as_ref() == Some(&last), format!("the top bar's last button is {on:?}"));
    walk.tour.press(&[DOWN]);
    walk.back_to_arrange();
    walk.arrange_still_opens("the keys' climb from a scene to Silence");
}

/// In the Patterns mode, Down off its list's end reaches the foot's buttons, every one of which Left and Right reach,
/// Right from the last going to the glass and Left from the glass's edge coming back.
fn the_sidebars_foot_is_reached_by_the_arrows_alone(walk: &mut UiMainPaths<'_>) {
    choose_mode(walk.tour, SidebarMode::Patterns.title());
    walk.tour.click_row(MELODIC_PATTERN);
    walk.press_times(DOWN, PRESSES_TO_AN_EDGE);
    // The foot's buttons as they stand while the keys are on it: its Delete acts on the list's row there.
    let offered = walk.tour.door_window(|window| window.foot_buttons());
    let foot = walk_along(walk.tour, |cursor| cursor.foot.clone());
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
    // Moving along the list showed each row's page, from which ESC goes back to Arrange.
    walk.back_to_arrange();
    walk.arrange_still_opens("the arrows' walk");
}

/// Every button of the top bar pressed, but those that sound or ask the system for a file: whatever it opens is
/// closed by ESC, and Arrange still opens a track after them all.
fn every_top_bar_button_answers_and_arrange_still_opens(walk: &mut UiMainPaths<'_>) {
    let actions = TOP_BAR_ORDER.into_iter().flat_map(|bar| bar.commands());
    for id in actions.filter(|id| !NEVER_PRESSED.contains(id)) {
        let hint = hint(id);
        let _: Value = walk.tour.ask(&UiDoorStep::Button { hint });
        let caption = walk.caption();
        if !caption.is_empty() {
            walk.kinds.insert(kind_of(&caption));
        }
        walk.back_to_arrange();
        let left = walk.caption();
        walk.tour.expect(left.is_empty(), format!("ESC after {id:?} leaves {left} open"));
    }
    walk.arrange_still_opens("the top bar's buttons");
}

/// The top bar's Export opens a dialog on the glass listing every export, its cursor moved by the arrows; its Cancel
/// button closes it (OK is never pressed: it lists a folder of the computer).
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

/// Quit from the menu bar with unsaved changes asks first, and a click on the question's Quit quits: the click presses
/// the button before it closes the dialog. The edit made for it is undone after.
fn a_click_on_the_questions_quit_quits(walk: &mut UiMainPaths<'_>) {
    walk.tour.door_window(|window| window.perform(chosen(Command::InsertScene)));
    let quits = walk.tour.door().quits();
    walk.tour.door_window(|window| window.perform(chosen(Command::Quit)));
    walk.tour.press(&[NOTHING]);
    let shown: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
    walk.tour.expect(shown.is_some(), "Quit quits a set with unsaved changes unasked");
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: hint(Command::Yes) });
    let has_quit = walk.tour.door().quits() == quits + 1;
    walk.tour.expect(has_quit, "a click on the question's Quit does not quit");
    walk.tour.press(&[UNDO]);
}

/// The top bar's `+` starts a new set, whose starting pattern is clicked in the sidebar and the keys moved into the
/// glass: the cursor is in the roll, on the pattern's first note, so that Space takes that note away, undone after.
/// What is walked after it is walked in that new set.
fn the_starting_sets_pattern_takes_a_note_on_its_roll_chosen_from_the_glass(
    walk: &mut UiMainPaths<'_>,
) {
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: hint(Command::NewSet) });
    let _: Value = walk.tour.ask(&UiDoorStep::Button { hint: hint(Command::Yes) });
    let window = UiWindow::on_set(None).expect("a new set opens");
    let patterns = open_mode(walk.tour, UiDescriptionReader::of(window), SidebarMode::Patterns);
    walk.tour.click_row(patterns.first().map_or("", String::as_str));
    walk.tour.press(&[RIGHT]);
    let drawing =
        |tour: &UiTour| tour.door_window(|window| details(window).and_then(|page| page.grid));
    let before = drawing(walk.tour);
    walk.tour.press(&[SPACE]);
    let edited = drawing(walk.tour);
    walk.tour.expect(edited != before, "Space on the starting set's Roll changes nothing shown");
    walk.tour.press(&[UNDO]);
}

/// An action chosen, as the menu bar and the buttons send it.
fn chosen(action: Command) -> UiUserInput {
    UiUserInput::Action(UiChosenAction { action })
}

/// F1 opens Help on the keys list, Right shows its About tab at the same size, and ESC closes it; Arrange opens a track
/// after.
fn the_keys_list_opens_and_closes_and_arrange_still_opens(walk: &mut UiMainPaths<'_>) {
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
    walk.tour.press(&[ESC]);
    let left: Option<crate::UiSubwindowShown> = walk.tour.ask(&UiDoorStep::Subwindow);
    walk.tour.expect(left.is_none(), "ESC leaves the keys list open");
    walk.arrange_still_opens("the keys list closed");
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

/// With a scale's page open and the Patterns mode then chosen, which shows a pattern's page, a click on the page's first
/// field, ESC closing the picker where it opens one, and Left reach a row of the patterns, nothing but a text box typed
/// into having the web engine's focus at each step. Arrange still opens a track after.
fn left_from_a_field_reaches_the_rows_of_a_mode_just_chosen(walk: &mut UiMainPaths<'_>) {
    choose_mode(walk.tour, SidebarMode::Scales.title());
    let scale = sidebar_rows_shown(walk).into_iter().next().unwrap_or_default();
    walk.tour.click_row(&scale);
    walk.tour.stop();
    choose_mode(walk.tour, SidebarMode::Patterns.title());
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
        format!("Left from {first}, the page's first field, reaches no pattern: {cursor:?}"),
    );
    walk.tour.stop();
    walk.leave();
    walk.arrange_still_opens("Left from a field after a mode was chosen");
}

/// In the Scales mode, a click on the foot's Add adds a scale and opens its page; back on the list, N asks its new
/// name, typed into the dialog's box, ENTER renames it; Backspace deletes it, nothing using it, without a question,
/// the list's cursor going to the next scale, whose page shows. Arrange still opens a track after.
fn a_scale_is_added_renamed_and_deleted_from_the_sidebar(walk: &mut UiMainPaths<'_>) {
    choose_mode(walk.tour, SidebarMode::Scales.title());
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
