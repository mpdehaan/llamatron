// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tour: the headless page started once, on Arrange, and walked as a person walks it: every track, scene and clip
//! of Arrange, the song's settings, each mode of the sidebar and each row of each group of its list, the first page of
//! each kind on each tab of each side and in each view, and the window's own features on the way. At each stop every
//! rule of the window as a whole is held (`window.rs`), and what is wrong is told with the page and the tab it was
//! found at. On every tab of the first page of each kind each choice field's dropdown is opened and closed and each
//! arrow pressed from each field. Every page a set has is opened and every place on it pressed (`every_page.rs`), and a
//! value of every kind changed by keys and by the pointer (`edits.rs`), and every drag made by the mouse (`drags.rs`). A
//! record of the window (`pictures.rs`) pictures a look once a tour: each tab of a page walked whole, by its kind, side,
//! tab and labels, and each stop or picture named for the state it shows; every other stop, and every stop of any other
//! run, checks the rules alone. While iterating, `TOUR_PAGES=words make -f Makefile.dev test-page` walks whole only the
//! pages whose names contain the words.

use std::collections::BTreeSet;
use std::env;
use std::fmt::Display;

use llamatron_model::commands::command::Command;
use llamatron_model::pages::track_half::TrackHalf;
use llamatron_model::pages::PATTERN_DRAWINGS;
use llamatron_ux::testing::live_pages::window_with_every_generator;
use llamatron_ux::testing::test_window;
use llamatron_ux::window::glass::UiGlassColor;
use llamatron_ux::window::targets::UiTargetId;
use llamatron_ux::window::testing::{every_drag, UiDragRoom};
use llamatron_ux::window::UiWindow;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;

use crate::arrange::UiSetShare;
use crate::constants::{
    ARRANGE_KEY, DOWN, ENTER, LARGER_TYPE, LIGHTS_CALL, LISTEN, MOST_ANSWERS, NEXT_GLASS,
    STEPS_TO_THE_LARGEST_TYPE, TYPE_OF_TAB,
};
use crate::window::{stop_problems, UiBaseline, UiCovering, UiStopReport, UiWindowFacts};
use crate::{
    arrange, arrange_in_use, boot, components, details, drags, edits, every_page, instrument_tiles,
    instrument_work, joined_tabs, keyboard, lists, long_plugin_name, main_paths, menus,
    midi_device, page_buttons, pattern_in_use, roll, roll_behind, single_tab, top_box, wizard_band,
    wizard_form, UiDoorStep, UiPageDoor,
};

/// The variable whose words, while iterating, limit the pages walked whole to those whose names hold them.
const ONLY_PAGES: &str = "TOUR_PAGES";
/// The place the tour starts at, named as a stop.
const ARRANGE: &str = "Arrange";
/// The tab of a pattern's page that shows its steps, and the marks of an open and a closed section before its title.
pub(crate) const STEPS_TAB: &str = "Grid";
const OPEN_MARK: &str = "▾";
const CLOSED_MARK: &str = "▸";

/// A key's or a click's answer: what went wrong where nothing has the words clicked, and what then holds the web
/// engine's focus, where anything but the page or a text box typed into does.
#[derive(Deserialize)]
struct UiClickResult {
    error: Option<String>,
    focused: Option<String>,
}

/// An arrow pressed until the cursor stopped: what the cursor was on after each press that moved it, and what held the
/// web engine's focus after any press, where anything but the page or a text box typed into did.
#[derive(Deserialize)]
struct UiKeyStops<T> {
    stops: Vec<T>,
    holders: Vec<String>,
}

/// The arrows walked over a page's controls: those never reached from where the cursor opened, and the places not led
/// back from.
#[derive(Deserialize)]
struct UiReached {
    missing: Vec<String>,
    stuck: Vec<String>,
}

/// Where a page's kind ends in its part of the path ("TRACK: bass"), a part with none being its kind whole.
const KIND_END: char = ':';
/// What parts the words of a kind of page or of a tab in the tour's records of what it walked.
const KEY_JOIN: &str = "|";

/// The headless page walked from stop to stop: Arrange's stop, which every other is held against; the name of the
/// page being walked, none on Arrange; the kinds of page walked whole and the tabs checked; where the tour stands, by
/// its page and tab; the layout rules that have looked at nothing at every stop; and what was found wrong.
pub(crate) struct UiTour {
    door: UiPageDoor,
    baseline: UiBaseline,
    page: String,
    kinds: BTreeSet<String>,
    tabs: BTreeSet<String>,
    place: String,
    idle_rules: BTreeSet<u32>,
    problems: Vec<String>,
}

/// A page's kind, as its caption says it.
pub(crate) fn kind_of(caption: &str) -> String {
    caption.split(KIND_END).next().unwrap_or_default().to_string()
}

impl UiTour {
    /// The headless page started on Arrange, its boot skipped, its first stop the baseline.
    fn start() -> UiTour {
        UiTour::start_after(test_window(), boot::skip_the_boot)
    }

    /// The headless page started on Arrange on the tests' set with a named generator of every kind, its boot skipped.
    fn start_with_every_generator() -> UiTour {
        UiTour::start_after(window_with_every_generator(), boot::skip_the_boot)
    }

    /// The headless page started on Arrange once its boot has played as a walk of it plays it, its first stop the
    /// baseline.
    fn start_after(window: UiWindow, boot: fn(&mut UiPageDoor)) -> UiTour {
        let mut door = UiPageDoor::headless(window);
        boot(&mut door);
        let first: UiStopReport = door.ask(&UiDoorStep::Stop);
        let (baseline, problems) = UiBaseline::of(&first);
        let place = ARRANGE.to_string();
        let (kinds, tabs) = (BTreeSet::new(), BTreeSet::new());
        let page = String::new();
        let idle_rules = first.idle_rules().clone();
        let mut tour = UiTour { door, baseline, page, kinds, tabs, place, idle_rules, problems };
        tour.stop();
        tour
    }

    /// The door the tour walks through, for a walk of the box's power.
    pub(crate) fn door(&mut self) -> &mut UiPageDoor {
        &mut self.door
    }

    /// Every control the page shows reached by the arrows from where its cursor opened, and the cursor led back there.
    pub(crate) fn reach(&mut self) {
        let reached: UiReached = self.ask(&UiDoorStep::Reach);
        for control in reached.missing {
            self.fault(format!(
                "{control} is not reached by the arrows from where the cursor opens"
            ));
        }
        for place in reached.stuck {
            self.fault(format!("the arrows do not lead back from {place}"));
        }
    }

    /// Every control reached by the arrows from where the page's cursor opened; on a pattern's page, which opens in the
    /// drawing of its first tab, whose keys its kind decides (2935 A), from its first tab of settings.
    pub(crate) fn reach_from_settings(&mut self, opened: &UiStopReport) {
        let is_drawing = |title: &String| PATTERN_DRAWINGS.iter().any(|tab| tab.label() == *title);
        if opened.shown.chosen.as_ref().is_some_and(is_drawing) {
            if let Some(settings) = opened.tabs.iter().find(|tab| !is_drawing(tab)) {
                self.click(settings);
            }
        }
        self.reach();
    }

    /// The page's answer to one step.
    pub(crate) fn ask<T: DeserializeOwned>(&mut self, step: &UiDoorStep) -> T {
        self.door.ask(step)
    }

    /// Steps taken in the window's least size, the window coming back to the pictures' size after.
    pub(crate) fn at_least_size(&mut self, steps: impl FnOnce(&mut UiTour)) {
        self.at_size(crate::least_window(), steps);
    }

    /// Steps taken in a window of one size, the window coming back to the pictures' size after.
    pub(crate) fn at_size(&mut self, size: (u32, u32), steps: impl FnOnce(&mut UiTour)) {
        let (width, height) = size;
        let _: String = self.ask(&UiDoorStep::Size { width, height });
        steps(self);
        let (width, height) = crate::constants::PICTURES_WINDOW;
        let _: String = self.ask(&UiDoorStep::Size { width, height });
    }

    /// Something read from the window the page shows, as it stands.
    pub(crate) fn door_window<T: Send + 'static>(
        &self,
        read: impl FnOnce(&mut UiWindow) -> T + Send + 'static,
    ) -> T {
        self.door.read_window(read)
    }

    /// Keys pressed in turn, untimed; nothing but a text box typed into holds the web engine's focus after.
    pub(crate) fn press(&mut self, keys: &[&str]) {
        let keys: Vec<String> = keys.iter().map(|key| (*key).to_string()).collect();
        let pressed: UiClickResult = self.ask(&UiDoorStep::Keys { keys: keys.clone() });
        self.check_focus(pressed.focused, &format!("{keys:?}"));
    }

    /// An arrow pressed until the cursor stops moving: what the cursor was on after each press that moved it, in order;
    /// nothing but a text box typed into holds the web engine's focus after any press.
    pub(crate) fn press_until_stopped<T: DeserializeOwned>(&mut self, key: &str) -> Vec<T> {
        let pressed: UiKeyStops<T> =
            self.ask(&UiDoorStep::KeyUntilStopped { key: key.to_string() });
        for holder in pressed.holders {
            self.check_focus(Some(holder), key);
        }
        pressed.stops
    }

    /// A fault where anything but a text box the person types into holds the web engine's focus, which would take the
    /// arrows from llamatron.
    fn check_focus(&mut self, focused: Option<String>, after: &str) {
        if let Some(element) = focused {
            self.fault(format!("{element} holds the web engine's focus after {after}"));
        }
    }

    /// The thing on the glass, or else in the sidebar, with these words clicked; a problem where none is.
    pub(crate) fn click(&mut self, text: &str) {
        self.click_by(&UiDoorStep::Click { text: text.to_string() });
    }

    /// The type of a part clicked on the part's tile, by the title of its tab, which opens the list of its types; a
    /// problem where the tile shows none.
    pub(crate) fn click_type_on_tile(&mut self, tab: &str) {
        self.click(&format!("{tab}{TYPE_OF_TAB}"));
    }

    /// The sidebar's row with these words clicked; a problem where none is.
    pub(crate) fn click_row(&mut self, text: &str) {
        self.click_by(&UiDoorStep::ClickRow { text: text.to_string() });
    }

    /// The place a target names clicked a number of times in a row (two a double click); a problem where none is.
    pub(crate) fn click_place(&mut self, target: UiTargetId, count: u32) {
        self.click_by(&UiDoorStep::ClickPlace { target, count });
    }

    /// A track's Track or Instrument page opened from Arrange, shown first by its key: a click on the track's name puts
    /// the cursor on the upper half of its header, Down takes it to the lower half for the Instrument page, and ENTER
    /// opens the half's page.
    pub(crate) fn open_track_page(&mut self, track: &str, half: TrackHalf) {
        self.press(&[ARRANGE_KEY]);
        self.click(track);
        if half == TrackHalf::Instrument {
            self.press(&[DOWN]);
        }
        self.press(&[ENTER]);
    }

    /// A row of the sidebar or a mode icon pressed as a person's mouse presses it, held while the page answers.
    pub(crate) fn press_in_sidebar(&mut self, text: &str) {
        self.click_by(&UiDoorStep::PressInSidebar { text: text.to_string() });
    }

    /// A click by a door's step; nothing but a text box typed into holds the web engine's focus after.
    fn click_by(&mut self, step: &UiDoorStep) {
        let clicked: UiClickResult = self.ask(step);
        if let Some(error) = clicked.error {
            self.fault(error);
        }
        self.check_focus(clicked.focused, &format!("{step:?}"));
    }

    /// Every layout rule has looked at something at a stop of the tour, so that none passes for want of the thing it
    /// holds, such as one whose class was renamed.
    pub(crate) fn expect_no_idle_rule(&mut self) {
        let idle = self.idle_rules.clone();
        self.expect(idle.is_empty(), format!("the layout rules {idle:?} looked at nothing"));
    }

    /// A problem found where the tour stands, unless what is checked is right.
    pub(crate) fn expect(&mut self, is_right: bool, problem: impl Display) {
        if !is_right {
            self.fault(problem);
        }
    }

    /// A problem found where the tour stands.
    pub(crate) fn fault(&mut self, problem: impl Display) {
        self.problems.push(format!("{}: {problem}", self.place));
    }

    /// The window as it stands, the layout rules that looked at something there idle no longer.
    pub(crate) fn read_stop(&mut self) -> UiStopReport {
        let report: UiStopReport = self.ask(&UiDoorStep::Stop);
        self.idle_rules.retain(|rule| report.idle_rules().contains(rule));
        report
    }

    /// The window as it stands, held to every rule of the window as a whole; the tour's place named after it.
    pub(crate) fn stop(&mut self) -> UiStopReport {
        let report = self.read_stop();
        self.place = self.place_name(&report);
        let facts = self.door.read_window(|window| UiWindowFacts {
            preview: window.availability(Command::PreviewPattern),
        });
        for problem in stop_problems(&report, &self.baseline, &facts) {
            self.fault(problem);
        }
        report
    }

    /// The page as it is, checked against the layout's rules alone, in a window of any size, whose regions the pictures'
    /// window has in other places; the tour's place named after it.
    pub(crate) fn stop_in_any_size(&mut self) -> UiStopReport {
        let report = self.read_stop();
        self.place = self.place_name(&report);
        for problem in report.layout_problems() {
            self.fault(problem);
        }
        report
    }

    /// A stop whose look, the state named (none for a page's tab) with the page's kind, tab and labels, is
    /// pictured where the tour has not pictured it yet.
    fn picture_stop(&mut self, state: &str) -> UiStopReport {
        let report = self.stop();
        let shown = &report.shown;
        let tab = shown.chosen.clone();
        let look = [
            vec![state.to_string(), kind_of(&report.covering.caption), tab.unwrap_or_default()],
            shown.labels.clone(),
        ];
        self.door.picture(&look.concat().join(KEY_JOIN), &self.place);
        report
    }

    /// The window as it stands, a stop named by the state it shows, wherever it is, pictured once a tour.
    pub(crate) fn stop_named(&mut self, name: &str) -> UiStopReport {
        self.page = name.to_string();
        let report = self.picture_stop(name);
        self.page.clear();
        report
    }

    /// A dropdown or dialog standing open, named by what it shows: its picture in the record, once a tour, the rules of
    /// the window as a whole, which hold with nothing open over the page, left to the stops.
    pub(crate) fn picture_named(&mut self, name: &str) {
        self.place = name.to_string();
        self.door.picture(name, name);
    }

    /// What the page shows while it is listened to, pictured under its name on the first glass color, and on each
    /// other color once a tour, since another color changes only the glass's colors; the glass back on its first color
    /// after.
    pub(crate) fn picture_listened_to_on_every_glass(&mut self, name: &str) {
        self.press(&[LISTEN]);
        for glass in UiGlassColor::ALL {
            let look = if glass == UiGlassColor::default() {
                format!("{name} listening")
            } else {
                format!("listening on {glass:?}")
            };
            self.picture_named(&look);
            self.press(&[NEXT_GLASS]);
        }
        self.press(&[LISTEN]);
    }

    /// The page just opened walked under its name: its stop; where it is the first page of its kind (pages of a kind
    /// share their tabs, so every rule of a tab is held there once), the page walked whole; then Back to Arrange,
    /// which goes straight to Arrange. The page opens with its cursor inside its tab box. The page's first stop is
    /// given back.
    pub(crate) fn walk_page(&mut self, name: &str) -> UiStopReport {
        self.page = name.to_string();
        let opened = self.picture_stop("");
        self.expect(
            opened.shown.is_cursor_seen,
            format!("the cursor on {name}'s page lies outside the glass"),
        );
        if self.is_first_of_kind(name, &opened) {
            self.walk_whole(&opened);
        }
        let home: UiCovering = self.ask(&UiDoorStep::Back);
        self.page.clear();
        self.expect(
            home.back.is_empty() && home.caption.is_empty(),
            format!("Back to Arrange does not go straight to Arrange: {home:?}"),
        );
        self.stop();
        opened
    }

    /// Whether the page is the first of its kind (its caption's kind, and its tabs' titles) walked, among
    /// the pages the tour walks whole: every page, or while iterating only those whose names hold `TOUR_PAGES`.
    fn is_first_of_kind(&mut self, name: &str, opened: &UiStopReport) -> bool {
        let is_walked = env::var(ONLY_PAGES).iter().all(|words| name.contains(words.as_str()));
        let kind = [&[kind_of(&opened.covering.caption)], &opened.tabs[..]].concat().join(KEY_JOIN);
        is_walked && self.kinds.insert(kind)
    }

    /// The page walked whole: every control reached by the arrows; each tab shown; a pattern's
    /// steps' sections each opened and closed.
    fn walk_whole(&mut self, opened: &UiStopReport) {
        self.reach_from_settings(opened);
        self.walk_tabs(&kind_of(&opened.covering.caption), opened);
        if opened.tabs.iter().any(|tab| tab == STEPS_TAB) {
            self.click(STEPS_TAB);
            self.open_and_close_each_section();
        }
    }

    /// Each tab of the page shown, each but the one chosen clicked and shown chosen, and checked where no tab of the
    /// same title in the same row of tabs on a page of the same kind was (`side` names the kind).
    fn walk_tabs(&mut self, side: &str, at: &UiStopReport) {
        let row = [&[side.to_string()], &at.tabs[..]].concat().join(KEY_JOIN);
        let chosen = at.shown.chosen.clone().unwrap_or_default();
        self.check_tab(&row, &chosen);
        for tab in at.tabs.iter().filter(|tab| **tab != chosen) {
            self.click(tab);
            let shown = self.picture_stop("").shown;
            self.expect(
                shown.chosen.as_ref() == Some(tab),
                format!("{tab} is not chosen: {shown:?}"),
            );
            self.check_tab(&row, tab);
        }
    }

    /// Each section of a pattern's steps, every one the page lists, shown with its mark, closed or opened by a click
    /// and by ENTER, and left as it was.
    fn open_and_close_each_section(&mut self) {
        let sections: Vec<String> = self.ask(&UiDoorStep::Sections);
        self.expect(!sections.is_empty(), format!("the steps show the sections {sections:?}"));
        for shown in &sections {
            let (mark, title) = shown.split_at(shown.find(' ').unwrap_or_default());
            let flipped = if mark == OPEN_MARK { CLOSED_MARK } else { OPEN_MARK };
            let other = format!("{flipped}{title}");
            self.click(shown);
            self.press(&["Enter"]);
            self.click(shown);
            self.click(&other);
        }
    }

    /// The tab shown: each choice field opened by a click, a dropdown of its choices just below or above it, the page
    /// under it as it was, closed by ESC; and each arrow from each field landing where the fields stand. A tab of a
    /// row of tabs already checked is not checked again.
    pub(crate) fn check_tab(&mut self, row: &str, tab: &str) {
        if !self.tabs.insert([row, tab].join(KEY_JOIN)) {
            return;
        }
        let mut problems: Vec<String> = self.ask(&UiDoorStep::Dropdowns);
        problems.extend(self.ask::<Vec<String>>(&UiDoorStep::Arrows));
        for problem in problems {
            self.fault(problem);
        }
    }

    /// Every gauge and switch of the page shown used by the pointer and the keys, each change taken back.
    pub(crate) fn use_settings(&mut self) {
        for problem in self.ask::<Vec<String>>(&UiDoorStep::UseSettings) {
            self.fault(problem);
        }
    }

    /// A stop named by its page (the page walked or the stop's own name; else its caption, Arrange where no page
    /// stands) and its tab.
    fn place_name(&self, report: &UiStopReport) -> String {
        let caption = report.covering.caption.as_str();
        let page = match (self.page.is_empty(), caption.is_empty()) {
            (false, _) => self.page.as_str(),
            (true, true) => ARRANGE,
            (true, false) => caption,
        };
        let shown = &report.shown;
        let parts = [Some(page), shown.chosen.as_deref()];
        parts.into_iter().flatten().collect::<Vec<_>>().join(" / ")
    }

    /// Nothing found wrong on the way.
    fn finish(self) {
        assert!(self.problems.is_empty(), "{:#?}", self.problems);
    }
}

// The main paths a person takes, walked whole on every run and in the commit check, never filtered (main_paths.rs), by
// four tests side by side, each on a headless page of its own.
#[test]
fn every_kind_of_page_opens_by_each_way_in_and_is_left_for_arrange() {
    let mut tour = UiTour::start();
    main_paths::open_and_leave_every_kind_of_page(&mut tour);
    tour.finish();
}

#[test]
fn every_region_of_the_window_is_reached_by_the_arrows_alone() {
    let mut tour = UiTour::start();
    main_paths::reach_every_region_by_the_arrows(&mut tour);
    tour.finish();
}

#[test]
fn a_patterns_drawings_the_top_bar_and_help_show_whole_at_every_size() {
    let mut tour = UiTour::start();
    main_paths::show_pages_whole_at_every_size(&mut tour);
    tour.finish();
}

#[test]
fn a_patterns_page_takes_keys_and_clicks_on_its_drawings_and_in_its_dialogs() {
    let mut tour = UiTour::start();
    main_paths::edit_a_pattern_by_keys_and_clicks(&mut tour);
    tour.finish();
}

/// The boot the window starts with, left alone, draws each frame within its budget and ends in the window. Its budget
/// is the page's own time between frames, which every other test running beside it lengthens, as a loaded computer
/// does every program's: a person runs it by hand, alone (`make -f Makefile.dev test-boot-frames`), and the tours
/// beside the main paths leave it out.
#[test]
fn the_boot_left_alone_draws_each_frame_within_its_budget() {
    let smooth = boot::the_boot_left_alone_plays_smoothly_into_the_window;
    let timed = UiTour::start_after(test_window(), smooth);
    timed.finish();
}

/// The boot the window starts with, pictured at each stage, ends in the window; the power button, only a cosmetic
/// simulation (3402 A), then plays its shutdown and leaves the box off until a click or a key brings it back with the
/// boot.
#[test]
fn the_boot_plays_into_the_window_and_the_power_button_switches_the_box_off_until_a_click_or_a_key()
{
    let stages = boot::the_boot_plays_each_stage_into_the_window;
    let mut tour = UiTour::start_after(test_window(), stages);
    let cell = crate::test_arrange().tracks().next().map(|track| track.name.clone());
    let cell = cell.unwrap_or_default();
    boot::the_power_button_plays_the_shutdown_and_a_click_or_a_key_brings_the_box_back(
        &mut tour, &cell,
    );
    tour.finish();
}

/// The lights and the clock are asked for again at the next key after a call for them fails, so that they do not stand
/// still for good.
#[test]
fn the_lights_and_the_clock_go_on_after_a_call_for_them_fails() {
    let mut tour = UiTour::start();
    assert!(is_asked_for_lights_after_a_key(&mut tour), "a key's answer asks for the lights");
    assert!(is_asked_for_lights_after_a_key(&mut tour), "and so does the next, after a failure");
}

/// Whether the page asks for the lights after a key, the call for them then failing.
fn is_asked_for_lights_after_a_key(tour: &mut UiTour) -> bool {
    tour.door().fail_next(LIGHTS_CALL);
    tour.press(&[DOWN]);
    (0..MOST_ANSWERS).any(|_| {
        let _: Value = tour.ask(&UiDoorStep::Cursor);
        tour.door().has_failed()
    })
}

// The tours run side by side, each on a headless page of its own.
#[test]
fn a_tour_of_arrange_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = UiTour::start();
    tour.stop_named(ARRANGE);
    tour.reach();
    arrange::the_cursor_on_either_half_of_a_tracks_header_is_pictured(&mut tour);
    arrange::a_scene_dragged_onto_another_takes_its_place(&mut tour);
    arrange::every_name_carries_its_whole_and_one_too_long_ends_in_a_cut(&mut tour);
    arrange::a_songs_name_too_long_for_its_tile_ends_in_a_cut(&mut tour);
    tour.at_least_size(
        arrange::the_grid_scrolls_under_its_headers_beside_its_scenes_and_draws_every_row_whole,
    );
    menus::the_systems_cut_copy_and_paste_stay_in_a_text_box_and_reach_llamatron_elsewhere(
        &mut tour,
    );
    arrange::the_corners_gear_opens_the_current_songs_page(&mut tour);
    menus::the_top_bars_buttons_answer_a_click_and_the_keys_from_the_page(&mut tour);
    tour.finish();
}

#[test]
fn arrange_plays_loops_mutes_renames_and_undoes_and_changes_only_the_boxes_it_must() {
    let mut tour = UiTour::start();
    arrange_in_use::arrange_is_used_as_a_person_uses_it(&mut tour);
    tour.at_least_size(arrange_in_use::arrange_is_used_as_a_person_uses_it);
    tour.press(&[LARGER_TYPE; STEPS_TO_THE_LARGEST_TYPE]);
    arrange_in_use::arrange_is_used_as_a_person_uses_it(&mut tour);
    tour.finish();
}

#[test]
fn a_patterns_roll_and_grid_are_used_as_a_person_uses_them() {
    let mut tour = UiTour::start();
    pattern_in_use::a_patterns_page_is_used_at_both_sizes(&mut tour);
    tour.finish();
}

#[test]
fn a_roll_shows_its_chords_a_pattern_compared_and_the_whole_pattern() {
    let mut tour = UiTour::start();
    roll_behind::a_roll_shows_what_is_behind_its_notes_at_both_sizes(&mut tour);
    tour.finish();
}

/// A share of every set walked on a headless page of its own.
fn walk_every_set_of(share: UiSetShare) {
    let mut tour = UiTour::start();
    arrange::on_every_set_the_arrows_reach_each_plus_in_view_and_each_plus_is_in_its_cells_middle(
        &mut tour, share,
    );
    tour.finish();
}

#[test]
fn on_the_first_share_of_every_set_arranges_arrows_reach_each_plus_in_view_in_its_cells_middle() {
    walk_every_set_of(UiSetShare::First);
}

#[test]
fn on_the_second_share_of_every_set_arranges_arrows_reach_each_plus_in_view_in_its_cells_middle() {
    walk_every_set_of(UiSetShare::Second);
}

#[test]
fn on_the_third_share_of_every_set_arranges_arrows_reach_each_plus_in_view_in_its_cells_middle() {
    walk_every_set_of(UiSetShare::Third);
}

#[test]
fn on_the_fourth_share_of_every_set_arranges_arrows_reach_each_plus_in_view_in_its_cells_middle() {
    walk_every_set_of(UiSetShare::Fourth);
}

#[test]
fn a_tour_of_the_track_and_scene_pages_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = UiTour::start();
    details::a_tracks_page(&mut tour);
    details::the_first_track_of_each_kind_and_the_first_scene_open_their_pages_naming_them(
        &mut tour,
    );
    details::every_engine_shows_each_of_its_instrument_tabs(&mut tour);
    crate::step_dialogs::the_instrument_pages_keyswitch_map_opens_with_its_note_picker(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_a_midi_devices_page_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour =
        UiTour::start_after(midi_device::window_with_a_stereo_synth(), boot::skip_the_boot);
    midi_device::a_track_shows_its_midi_device_in_its_block(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_a_plugin_with_a_long_name_shows_its_row_inside_its_block_and_opens_its_menu() {
    let window = long_plugin_name::window_with_a_long_plugin_name();
    let mut tour = UiTour::start_after(window, boot::skip_the_boot);
    long_plugin_name::the_row_stays_in_its_block_and_opens_its_menu(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_the_engines_that_show_their_settings_in_their_block_keeps_every_rule_of_the_window() {
    let mut tour = UiTour::start();
    instrument_tiles::an_engines_block_of_settings_is_shown_beside_a_chosen_effect(&mut tour);
    instrument_tiles::the_effects_row_is_as_tall_on_every_sounds_page_as_on_a_synths(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_the_clip_pages_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = UiTour::start();
    details::the_first_clip_of_each_kind_opens_its_own_page_naming_its_track_and_scene(&mut tour);
    details::a_pattern_dragged_over_a_clips_patterns_is_drawn_landing_before_the_row(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_the_sidebar_and_its_pages_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = UiTour::start();
    lists::a_pattern_dragged_over_another_groups_heading_is_drawn_outlining_the_heading(&mut tour);
    lists::a_click_on_each_modes_icon_shows_its_heading_and_its_list_whose_rows_open_their_pages(
        &mut tour,
    );
    lists::a_swinging_grooves_page_shows_its_amounts(&mut tour);
    lists::a_click_on_a_groups_heading_folds_it_leaving_the_glass_as_it_is(&mut tour);
    lists::the_sidebars_list_keeps_its_cursor_in_view_as_it_moves_down(&mut tour);
    lists::the_sidebars_scroll_mark_shows_where_a_long_list_stands_and_none_beside_a_short_one(
        &mut tour,
    );
    lists::a_dialogs_list_shows_the_cursors_row_whole_down_to_its_last(&mut tour);
    lists::a_list_of_groups_ends_on_a_whole_row_wherever_its_cursor_stands(&mut tour);
    lists::the_arrows_move_the_keys_between_the_glass_and_the_sidebar_whose_arrows_reach_its_icons_and_search_box(
        &mut tour,
    );
    lists::a_control_key_chooses_its_icons_mode_and_the_brackets_step_a_mode(&mut tour);
    lists::a_click_gives_the_keys_to_where_it_lands_the_arrows_moving_on_from_there(&mut tour);
    lists::one_click_on_a_row_just_after_a_mode_changes_shows_its_page(&mut tour);
    menus::the_top_bars_play_says_its_key_under_the_pointer_and_lights_when_pressed(&mut tour);
    menus::letters_typed_into_the_filter_box_stay_in_the_box_and_filter_the_sidebars_list(
        &mut tour,
    );
    tour.finish();
}

#[test]
fn a_tour_of_a_patterns_roll_and_grid_in_each_meter_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = UiTour::start();
    main_paths::a_patterns_roll_and_grid_are_pictured_in_each_meter(&mut tour);
    roll::a_drum_voices_roll_is_pictured_as_it_opens(&mut tour);
    tour.finish();
}

/// Every part the built-in synth offers, chosen as a person chooses it, and the top bar's dropdown and dialogs, Import
/// MIDI's opened by a file dropped, each at a stop of its own whose picture is named by what it shows.
#[test]
fn a_tour_of_every_synth_part_and_the_top_bars_dialogs_stops_at_each_keeping_every_rule() {
    let mut tour = UiTour::start();
    components::every_part_and_dialog_shows_at_a_stop_of_its_own(&mut tour);
    crate::import_midi::a_midi_file_dropped_on_the_window_opens_import_midi(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_an_instruments_tiles_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = UiTour::start();
    instrument_tiles::every_tile_of_a_synth_and_of_a_kit_shows_its_part_at_both_sizes(&mut tour);
    tour.finish();
}

#[test]
fn a_key_on_an_instruments_page_makes_and_draws_only_what_it_changes() {
    let mut tour = UiTour::start();
    instrument_work::a_page_draws_only_what_a_key_changes(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_the_song_wizards_band_tab_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = UiTour::start();
    wizard_band::the_band_tab_of_three_styles_shows_whole_at_both_sizes(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_the_song_wizards_genre_form_and_apply_tabs_keeps_every_rule_of_the_window() {
    let mut tour = UiTour::start();
    wizard_form::the_genre_form_and_apply_tabs_show_whole_at_both_sizes(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_the_tabs_of_a_clip_and_of_an_instrument_finds_their_buttons_in_place() {
    let mut tour = UiTour::start();
    page_buttons::a_pages_buttons_are_in_one_place_on_every_tab_that_has_them(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_a_patterns_tabs_finds_each_as_a_card_before_the_next() {
    let mut tour = UiTour::start();
    joined_tabs::each_tab_continues_into_the_corner_cut_from_the_next(&mut tour);
    tour.finish();
}

/// Every page of a set, by the model's own list of them, in the pictures' window.
#[test]
fn every_place_of_every_page_is_seen_whole_and_takes_a_click() {
    let mut tour = UiTour::start_with_every_generator();
    every_page::every_page_takes_the_pointer_in_every_place(&mut tour);
    tour.finish();
}

/// Every page of a set, by the model's own list of them, in the window's least size.
#[test]
fn every_place_of_every_page_is_seen_whole_and_takes_a_click_in_the_least_window() {
    let mut tour = UiTour::start_with_every_generator();
    tour.at_least_size(every_page::every_page_takes_the_pointer_in_every_place);
    tour.finish();
}

#[test]
fn no_chevron_covers_a_page_of_any_kind_in_the_largest_type_and_the_least_window() {
    let mut tour = UiTour::start_with_every_generator();
    tour.at_least_size(every_page::no_chevron_is_over_a_page_in_the_largest_type);
    tour.finish();
}

#[test]
fn a_box_scrolled_to_its_last_row_stays_there_as_the_cursor_goes_on_to_the_buttons() {
    let mut tour = UiTour::start();
    tour.at_least_size(details::a_scrolled_box_stays_where_it_is_as_the_cursor_leaves_it);
    tour.finish();
}

#[test]
fn every_setting_edited_as_a_row_takes_keys_and_the_pointer_in_every_cell() {
    let mut tour = UiTour::start_with_every_generator();
    edits::every_row_takes_keys_and_the_pointer(&mut tour);
    tour.at_least_size(edits::every_row_takes_keys_and_the_pointer);
    tour.finish();
}

#[test]
fn every_drag_lands_where_it_is_let_go_and_escape_puts_it_back() {
    let (window, cases) = every_drag();
    let mut tour = UiTour::start_after(window, boot::skip_the_boot);
    drags::every_drag_lands_where_it_is_let_go(&mut tour, &cases);
    drags::an_effects_slot_is_dragged_by_the_heading_of_its_box(&mut tour, &cases);
    tour.finish();
}

#[test]
fn every_drag_lands_where_it_is_let_go_and_escape_puts_it_back_in_the_least_window() {
    let (window, mut cases) = every_drag();
    cases.retain(|case| case.room == UiDragRoom::AnyWindow);
    let mut tour = UiTour::start_after(window, boot::skip_the_boot);
    tour.at_least_size(|tour| drags::every_drag_lands_where_it_is_let_go(tour, &cases));
    tour.finish();
}

#[test]
fn every_kind_of_field_takes_a_value_by_keys_and_one_by_the_pointer() {
    let mut tour = UiTour::start_with_every_generator();
    edits::every_kind_of_field_is_changed_by_keys_and_by_the_pointer(&mut tour);
    tour.finish();
}

#[test]
fn a_step_of_the_grid_a_sections_heading_and_a_cell_of_a_table_take_keys_and_the_pointer() {
    let mut tour = UiTour::start_with_every_generator();
    edits::a_step_is_changed_by_keys_and_by_the_pointer(&mut tour);
    edits::a_sections_heading_clicked_takes_the_next_key(&mut tour);
    edits::a_tables_cell_is_changed_by_keys_and_by_the_pointer(&mut tour);
    tour.at_least_size(edits::a_step_is_changed_by_keys_and_by_the_pointer);
    tour.at_least_size(edits::a_tables_cell_is_changed_by_keys_and_by_the_pointer);
    tour.finish();
}

#[test]
fn the_arrows_go_from_a_pages_name_through_the_rows_of_its_box_and_on_in_both_sizes() {
    let mut tour = UiTour::start_with_every_generator();
    top_box::the_arrows_go_through_the_box_over_the_columns(&mut tour);
    tour.at_least_size(top_box::the_arrows_go_through_the_box_over_the_columns);
    tour.finish();
}

#[test]
fn a_page_of_one_tab_has_no_row_of_tabs_in_both_sizes() {
    let mut tour = UiTour::start_with_every_generator();
    single_tab::a_generator_of_every_kind_has_no_row_of_tabs(&mut tour);
    single_tab::an_instruments_blocks_change_with_its_engine(&mut tour);
    tour.at_least_size(|tour| {
        single_tab::a_generator_of_every_kind_has_no_row_of_tabs(tour);
        single_tab::an_instruments_blocks_change_with_its_engine(tour);
    });
    tour.finish();
}

#[test]
fn a_tour_of_the_keys_finds_each_arrow_landing_where_the_layout_says_after_every_mouse_action() {
    let mut tour = UiTour::start();
    keyboard::after_every_kind_of_mouse_action_the_arrows_land_where_the_layout_says(&mut tour);
    tour.finish();
}
