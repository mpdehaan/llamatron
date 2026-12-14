// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tour: the headless page started once, on Arrange, and walked as a person walks it: every track, scene and clip
//! of Arrange, the song's settings, each mode of the sidebar and each row of each group of its list, the first page of
//! each kind on each tab of each side and in each view, and the window's own features on the way. At each stop every
//! rule of the window as a whole is held (`window.rs`), and what is wrong is told with the page and the tab it was
//! found at. On every tab of the first page of each kind each choice field's dropdown is opened and closed and each
//! arrow pressed from each field, and the page has its picture saved for a person to look at. While iterating,
//! `TOUR_PAGES=words make -f Makefile.dev test-page` walks whole only the pages whose names hold the words.

use std::collections::BTreeSet;
use std::fmt::Display;
use std::path::PathBuf;
use std::{env, fs};

use llamatron_ux::actions::{standing, UiActionId};
use llamatron_ux::description::legend::UiKeyLegend;
use llamatron_ux::window::UiWindow;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{PICTURES, PICTURE_EXTENSION};
use crate::window::{stop_problems, UiBaseline, UiCovering, UiStopReport, UiWindowFacts};
use crate::{arrange, boot, details, from_crate, lists, main_paths, menus, UiDoorStep, UiPageDoor};

/// The variable whose words, while iterating, limit the pages walked whole to those whose names hold them.
const ONLY_PAGES: &str = "TOUR_PAGES";
/// The place the tour starts at, named as a stop.
const ARRANGE: &str = "Arrange";
/// What the button that switches a page's view says under the pointer.
const VIEW_SWITCH: &str = "Steps or piano roll (Tab)";
/// A pattern's view of its steps, and the marks of an open and a closed section before its title.
const STEPS_VIEW: &str = "Steps";
/// How a kit pattern's page names it on its glass, whose steps have no sections.
const KIT_PATTERN: &str = "Editing Kit Pattern";
const OPEN_MARK: &str = "-";
const CLOSED_MARK: &str = "+";

/// A click's answer: what went wrong where nothing has the words clicked.
#[derive(Deserialize)]
struct UiClickResult {
    error: Option<String>,
}

/// The arrows walked over a page's controls: those never reached from where the cursor opened, and the places not led
/// back from.
#[derive(Deserialize)]
struct UiReached {
    missing: Vec<String>,
    stuck: Vec<String>,
}

/// Where a page's kind ends in its caption ("Editing Clip: (intro, bass)"), a caption with none being its kind whole.
const KIND_END: char = ':';
/// What parts the words of a kind of page or of a tab in the tour's records of what it walked.
const KEY_JOIN: &str = "|";

/// The headless page walked from stop to stop: Arrange's stop, which every other is held against; the name of the
/// page being walked, none on Arrange; the kinds of page walked whole and the tabs checked; where the tour stands, by
/// its page and tab; and what was found wrong.
pub(crate) struct UiTour {
    door: UiPageDoor,
    baseline: UiBaseline,
    page: String,
    kinds: BTreeSet<String>,
    tabs: BTreeSet<String>,
    place: String,
    problems: Vec<String>,
}

/// A page's kind, as its caption says it.
fn kind_of(opened: &UiStopReport) -> String {
    opened.covering.caption.split(KIND_END).next().unwrap_or_default().to_string()
}

impl UiTour {
    /// The headless page started on Arrange, its boot skipped, its first stop the baseline, its picture saved.
    fn start() -> UiTour {
        let mut door = UiPageDoor::headless();
        boot::skip_the_boot(&mut door);
        let first: UiStopReport = door.ask(&UiDoorStep::Stop);
        let (baseline, problems) = UiBaseline::of(&first);
        let place = ARRANGE.to_string();
        let (kinds, tabs) = (BTreeSet::new(), BTreeSet::new());
        let page = String::new();
        let mut tour = UiTour { door, baseline, page, kinds, tabs, place, problems };
        fs::create_dir_all(from_crate(PICTURES)).expect("the pictures' folder is made");
        tour.stop();
        tour
    }

    /// Every control the page shows reached by the arrows from where its cursor opened, and the cursor led back there.
    fn reach(&mut self) {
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

    /// The page's answer to one step.
    pub(crate) fn ask<T: DeserializeOwned>(&mut self, step: &UiDoorStep) -> T {
        self.door.ask(step)
    }

    /// Something read from the window the page shows, as it stands.
    pub(crate) fn door_window<T: Send + 'static>(
        &self,
        read: impl FnOnce(&mut UiWindow) -> T + Send + 'static,
    ) -> T {
        self.door.read_window(read)
    }

    /// Keys pressed in turn, untimed.
    pub(crate) fn press(&mut self, keys: &[&str]) {
        let keys = keys.iter().map(|key| (*key).to_string()).collect();
        let _: Value = self.ask(&UiDoorStep::Keys { keys });
    }

    /// The thing on the glass, or else in the sidebar, with these words clicked; a problem where none is.
    pub(crate) fn click(&mut self, text: &str) {
        self.click_by(&UiDoorStep::Click { text: text.to_string() });
    }

    /// The sidebar's row with these words clicked; a problem where none is.
    pub(crate) fn click_row(&mut self, text: &str) {
        self.click_by(&UiDoorStep::ClickRow { text: text.to_string() });
    }

    fn click_by(&mut self, step: &UiDoorStep) {
        let clicked: UiClickResult = self.ask(step);
        if let Some(error) = clicked.error {
            self.fault(error);
        }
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

    /// The window as it stands, held to every rule of the window as a whole; the tour's place named after it.
    pub(crate) fn stop(&mut self) -> UiStopReport {
        let report: UiStopReport = self.ask(&UiDoorStep::Stop);
        self.place = self.place_name(&report);
        let facts = self.door.read_window(|window| {
            let legend = UiKeyLegend::of(window);
            UiWindowFacts {
                legend: legend.keys.into_iter().map(|key| key.title).collect(),
                legend_lines: legend.lines,
                preview: standing(window, UiActionId::PreviewPattern),
            }
        });
        for problem in stop_problems(&report, &self.baseline, &facts) {
            self.fault(problem);
        }
        report
    }

    /// The page just opened walked under its name: its stop; where it is the first page of its kind (pages of a kind
    /// share their tabs, so every rule of a tab is held there once), the page walked whole; then the back arrow,
    /// which goes straight to Arrange. The page's first stop is given back.
    pub(crate) fn walk_page(&mut self, name: &str) -> UiStopReport {
        self.page = name.to_string();
        let opened = self.stop();
        if self.is_first_of_kind(name, &opened) {
            self.walk_whole(name, &opened);
        }
        let home: UiCovering = self.ask(&UiDoorStep::Back);
        self.page.clear();
        self.expect(
            home.back.is_empty() && home.caption.is_empty(),
            format!("the back arrow does not go straight to Arrange: {home:?}"),
        );
        self.stop();
        opened
    }

    /// Whether the page is the first of its kind (its caption's kind, and its sides' and tabs' titles) walked, among
    /// the pages the tour walks whole: every page, or while iterating only those whose names hold `TOUR_PAGES`.
    fn is_first_of_kind(&mut self, name: &str, opened: &UiStopReport) -> bool {
        let is_walked = env::var(ONLY_PAGES).iter().all(|words| name.contains(words.as_str()));
        let kind =
            [&[kind_of(opened)], &opened.sides[..], &opened.tabs[..]].concat().join(KEY_JOIN);
        is_walked && self.kinds.insert(kind)
    }

    /// The page walked whole: its picture; every control reached by the arrows; each tab of each side shown; its
    /// other view.
    fn walk_whole(&mut self, name: &str, opened: &UiStopReport) {
        self.save_picture(name);
        self.reach();
        let kind = kind_of(opened);
        if opened.sides.is_empty() {
            self.walk_tabs(&kind, opened);
        }
        for side in &opened.sides {
            self.click(side);
            let at = self.stop();
            self.walk_tabs(&[kind.as_str(), side].join(KEY_JOIN), &at);
        }
        if opened.shown.view.is_some() {
            self.switch_view(opened);
        }
    }

    /// Each tab of the side shown, each but the one chosen clicked and shown chosen, and checked where no tab of the
    /// same title in the same row of tabs on a page of the same kind was (`side` names the kind and the side).
    fn walk_tabs(&mut self, side: &str, at: &UiStopReport) {
        let row = [&[side.to_string()], &at.tabs[..]].concat().join(KEY_JOIN);
        let chosen = at.shown.chosen.clone().unwrap_or_default();
        self.check_tab(&row, &chosen);
        for tab in at.tabs.iter().filter(|tab| **tab != chosen) {
            self.click(tab);
            let shown = self.stop().shown;
            self.expect(
                shown.chosen.as_ref() == Some(tab),
                format!("{tab} is not chosen: {shown:?}"),
            );
            self.check_tab(&row, tab);
        }
    }

    /// The page's other view shown by the button at the glass's top right, its switch clear of the tab box.
    fn switch_view(&mut self, opened: &UiStopReport) {
        let _: Value = self.ask(&UiDoorStep::Button { hint: VIEW_SWITCH.to_string() });
        let switched = self.stop();
        let other = switched.shown;
        let is_other = other.view.is_some() && other.view != opened.shown.view;
        self.expect(
            is_other && other.text != opened.shown.text,
            format!("{VIEW_SWITCH} shows {other:?}"),
        );
        let is_clear = opened.shown.is_switch_clear && other.is_switch_clear;
        self.expect(is_clear, "the view's switch covers the tab box");
        if other.view.as_deref() == Some(STEPS_VIEW) {
            let is_kit = switched.covering.caption.starts_with(KIT_PATTERN);
            self.open_and_close_each_section(is_kit);
        }
    }

    /// Each section of a pattern's steps, every one the tracker lists (a kit's steps have none), shown with its mark,
    /// closed or opened by a click and by ENTER, and left as it was.
    fn open_and_close_each_section(&mut self, is_kit: bool) {
        let sections: Vec<String> = self.ask(&UiDoorStep::Sections);
        self.expect(
            sections.is_empty() == is_kit,
            format!("the steps show the sections {sections:?}"),
        );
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
    fn check_tab(&mut self, row: &str, tab: &str) {
        if !self.tabs.insert([row, tab].join(KEY_JOIN)) {
            return;
        }
        let mut problems: Vec<String> = self.ask(&UiDoorStep::Dropdowns);
        problems.extend(self.ask::<Vec<String>>(&UiDoorStep::Arrows));
        for problem in problems {
            self.fault(problem);
        }
    }

    /// A picture of the window saved in the scratch folder, named after what it shows.
    fn save_picture(&mut self, name: &str) {
        let _: String = self.ask(&UiDoorStep::Picture { path: picture_path(name) });
    }

    /// A stop named by its page (Arrange where no page stands; the page walked, or else its caption), its tab and its
    /// view.
    fn place_name(&self, report: &UiStopReport) -> String {
        let caption = report.covering.caption.as_str();
        let page = match (caption.is_empty(), self.page.is_empty()) {
            (true, _) => ARRANGE,
            (false, true) => caption,
            (false, false) => self.page.as_str(),
        };
        let shown = &report.shown;
        let parts = [Some(page), shown.chosen.as_deref(), shown.view.as_deref()];
        parts.into_iter().flatten().collect::<Vec<_>>().join(" / ")
    }

    /// Nothing found wrong on the way.
    fn finish(self) {
        assert!(self.problems.is_empty(), "{:#?}", self.problems);
    }
}

/// Where a picture named so is saved.
pub(crate) fn picture_path(name: &str) -> PathBuf {
    let file_name: String = name
        .chars()
        .map(|letter| if letter.is_alphanumeric() { letter.to_ascii_lowercase() } else { '_' })
        .collect();
    from_crate(PICTURES).join(file_name).with_extension(PICTURE_EXTENSION)
}

/// The main paths a person takes, walked whole on every run and in the commit check, never filtered (main_paths.rs).
#[test]
fn every_main_path_opens_moves_between_and_leaves_pages() {
    let mut tour = UiTour::start();
    main_paths::walk_every_main_path(&mut tour);
    tour.finish();
}

// The tour runs as four, each on a headless page of its own, side by side.
#[test]
fn a_tour_of_arrange_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = UiTour::start();
    tour.save_picture(ARRANGE);
    boot::the_boot_and_the_shutdown_play_to_their_ends(&mut tour);
    boot::the_boot_left_alone_plays_smoothly_into_the_window(&mut tour);
    tour.reach();
    arrange::every_name_carries_its_whole_and_one_too_long_ends_in_a_cut(&mut tour);
    arrange::each_plus_stands_in_the_middle_of_its_cell(&mut tour);
    arrange::the_grid_scrolls_under_its_headers_beside_its_scenes_and_draws_every_row_whole(
        &mut tour,
    );
    menus::the_systems_cut_copy_and_paste_stay_in_a_text_box_and_reach_llamatron_elsewhere(
        &mut tour,
    );
    arrange::the_corners_gear_opens_the_current_songs_page(&mut tour);
    menus::the_top_bars_buttons_answer_a_click_and_the_keys_from_the_page(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_every_track_and_scene_page_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = UiTour::start();
    details::a_tracks_page(&mut tour);
    details::every_track_and_scene_of_arrange_opens_its_own_page_naming_it(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_every_clip_page_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = UiTour::start();
    details::every_clip_of_arrange_opens_its_own_page_naming_its_track_and_scene(&mut tour);
    tour.finish();
}

#[test]
fn a_tour_of_the_sidebar_and_its_pages_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = UiTour::start();
    lists::a_click_on_each_modes_icon_shows_its_heading_and_its_list_and_each_row_opens_its_page_on_enter(
        &mut tour,
    );
    lists::the_pattern_groups_name_opens_a_picker_whose_click_shows_that_groups_patterns_and_closes_it(
        &mut tour,
    );
    lists::the_sidebars_list_keeps_its_cursor_in_view_as_it_moves_down(&mut tour);
    lists::the_arrows_move_the_keys_between_the_glass_and_the_sidebar_whose_arrows_reach_its_icons_group_and_filter_box(
        &mut tour,
    );
    lists::a_digit_chooses_its_icons_mode_and_the_brackets_step_a_mode(&mut tour);
    lists::a_click_gives_the_keys_to_where_it_lands_the_arrows_moving_on_from_there(&mut tour);
    lists::j_on_a_sidebar_row_opens_its_page(&mut tour);
    lists::one_click_on_a_row_just_after_a_mode_changes_shows_its_page(&mut tour);
    details::every_draw_opens_its_own_page_of_its_settings_then_its_slots(&mut tour);
    menus::the_top_bars_play_says_its_key_under_the_pointer_and_lights_when_pressed(&mut tour);
    menus::letters_typed_into_the_filter_box_stay_in_the_box_and_filter_the_sidebars_list(
        &mut tour,
    );
    tour.finish();
}
