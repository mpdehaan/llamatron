// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tour: the headless page started once, on Arrange, and walked as a person walks it: every track, scene and clip
//! of Arrange, the song's settings, each mode of the sidebar and each row of each group of its list, each page they
//! open on each tab of each side and in each view, and the window's own features on the way. At each stop every rule
//! of the window as a whole is held (`window.rs`), and what is wrong is told with the page and the tab it was found at.
//! On the first page of each kind, its first choice field's picker is opened and closed and its picture saved for a
//! person to look at.

use std::collections::BTreeSet;
use std::fmt::Display;
use std::fs;
use std::path::PathBuf;

use llamatron_ux::actions::{standing, ActionId};
use llamatron_ux::description::legend::KeyLegend;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{PICTURES, PICTURE_EXTENSION};
use crate::window::{stop_problems, Baseline, Covering, StopReport, WindowFacts};
use crate::{arrange, details, from_crate, lists, menus, DoorStep, PageDoor, SubwindowShown};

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
struct Clicked {
    error: Option<String>,
}

/// The arrows walked over a page's controls: those never reached from where the cursor opened, and the places not led
/// back from.
#[derive(Deserialize)]
struct Reached {
    missing: Vec<String>,
    stuck: Vec<String>,
}

/// Where a page's kind ends in its caption ("Editing Clip: (intro, bass)"), a caption with none being its kind whole.
const KIND_END: char = ':';

/// The headless page walked from stop to stop: Arrange's stop, which every other is held against; the name of the
/// page being walked, none on Arrange; the kinds of page walked; where the tour stands, by its page and tab; and what
/// was found wrong.
pub(crate) struct Tour {
    door: PageDoor,
    baseline: Baseline,
    page: String,
    kinds: BTreeSet<String>,
    place: String,
    problems: Vec<String>,
}

impl Tour {
    /// The headless page started on Arrange, its first stop the baseline, its picture saved.
    fn start() -> Tour {
        let mut door = PageDoor::headless();
        let first: StopReport = door.ask(&DoorStep::Stop);
        let (baseline, problems) = Baseline::of(&first);
        let place = ARRANGE.to_string();
        let kinds = BTreeSet::new();
        let page = String::new();
        let mut tour = Tour { door, baseline, page, kinds, place, problems };
        fs::create_dir_all(from_crate(PICTURES)).expect("the pictures' folder is made");
        tour.save_picture(ARRANGE);
        tour.stop();
        tour.reach();
        tour
    }

    /// Every control the page shows reached by the arrows from where its cursor opened, and the cursor led back there.
    fn reach(&mut self) {
        let reached: Reached = self.ask(&DoorStep::Reach);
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
    pub(crate) fn ask<T: DeserializeOwned>(&mut self, step: &DoorStep) -> T {
        self.door.ask(step)
    }

    /// Keys pressed in turn.
    pub(crate) fn press(&mut self, keys: &[&str]) {
        self.door.press(keys);
    }

    /// The thing on the glass, or else in the sidebar, with these words clicked; a problem where none is.
    pub(crate) fn click(&mut self, text: &str) {
        self.click_by(&DoorStep::Click { text: text.to_string() });
    }

    /// The sidebar's row with these words clicked; a problem where none is.
    pub(crate) fn click_row(&mut self, text: &str) {
        self.click_by(&DoorStep::ClickRow { text: text.to_string() });
    }

    fn click_by(&mut self, step: &DoorStep) {
        let clicked: Clicked = self.ask(step);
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
    pub(crate) fn stop(&mut self) -> StopReport {
        let report: StopReport = self.ask(&DoorStep::Stop);
        self.place = self.place_name(&report);
        let facts = self.door.read_window(|window| {
            let legend = KeyLegend::of(window);
            WindowFacts {
                legend: legend.keys.into_iter().map(|key| key.title).collect(),
                legend_lines: legend.lines,
                preview: standing(window, ActionId::PreviewPattern),
            }
        });
        for problem in stop_problems(&report, &self.baseline, &facts) {
            self.fault(problem);
        }
        let past = report.keys_past_the_legend(&facts.legend);
        self.expect(past.is_empty(), format!("the legend cannot show {past:?}"));
        report
    }

    /// The page just opened walked under its name: its stop; where it is the first page of its kind, its picture and
    /// its first choice field's picker; each tab of each side; its other view; then the back arrow, which goes straight
    /// to Arrange. The page's first stop is given back.
    pub(crate) fn walk_page(&mut self, name: &str) -> StopReport {
        self.page = name.to_string();
        let opened = self.stop();
        self.reach();
        let kind = opened.covering.caption.split(KIND_END).next().unwrap_or_default();
        if self.kinds.insert(kind.to_string()) {
            self.save_picture(name);
            if let Some(label) = &opened.choice {
                self.open_picker(label);
            }
        }
        if opened.sides.is_empty() {
            self.walk_tabs(&opened);
        }
        for side in &opened.sides {
            self.click(side);
            let at = self.stop();
            self.walk_tabs(&at);
        }
        if opened.shown.view.is_some() {
            self.switch_view(&opened);
        }
        let home: Covering = self.ask(&DoorStep::Back);
        self.page.clear();
        self.expect(
            home.back.is_empty() && home.caption.is_empty(),
            format!("the back arrow does not go straight to Arrange: {home:?}"),
        );
        self.stop();
        opened
    }

    /// Each tab of the side shown but the one chosen clicked, and shown chosen.
    fn walk_tabs(&mut self, at: &StopReport) {
        let others = at.tabs.iter().filter(|tab| at.shown.chosen.as_ref() != Some(*tab));
        for tab in others {
            self.click(tab);
            let shown = self.stop().shown;
            self.expect(
                shown.chosen.as_ref() == Some(tab),
                format!("{tab} is not chosen: {shown:?}"),
            );
        }
    }

    /// The page's other view shown by the button at the glass's top right, its switch clear of the tab box.
    fn switch_view(&mut self, opened: &StopReport) {
        let _: Value = self.ask(&DoorStep::Button { hint: VIEW_SWITCH.to_string() });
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
        let sections: Vec<String> = self.ask(&DoorStep::Sections);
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

    /// The choice field's picker opened by a click: titled by its label, listing its choices; closed by ESC.
    fn open_picker(&mut self, label: &str) {
        self.click(label);
        let picker: Option<SubwindowShown> = self.ask(&DoorStep::Subwindow);
        let is_its_own =
            picker.as_ref().is_some_and(|picker| picker.title == label && !picker.rows.is_empty());
        self.expect(is_its_own, format!("the choice field {label} opens {picker:?}"));
        self.press(&["Escape"]);
        let closed: Option<SubwindowShown> = self.ask(&DoorStep::Subwindow);
        self.expect(closed.is_none(), format!("ESC leaves the picker of {label} open"));
    }

    /// A picture of the window saved in the scratch folder, named after what it shows.
    fn save_picture(&mut self, name: &str) {
        let _: String = self.ask(&DoorStep::Picture { path: picture_path(name) });
    }

    /// A stop named by its page (Arrange where no page stands; the page walked, or else its caption), its tab and its
    /// view.
    fn place_name(&self, report: &StopReport) -> String {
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

#[test]
fn a_tour_of_every_page_tab_and_view_keeps_every_rule_of_the_window_at_every_stop() {
    let mut tour = Tour::start();
    arrange::every_name_carries_its_whole_and_one_too_long_ends_in_a_cut(&mut tour);
    arrange::each_plus_stands_in_the_middle_of_its_cell(&mut tour);
    arrange::the_grid_scrolls_under_its_headers_beside_its_scenes_and_draws_every_row_whole(
        &mut tour,
    );
    menus::the_systems_cut_copy_and_paste_stay_in_a_text_box_and_reach_llamatron_elsewhere(
        &mut tour,
    );
    details::a_tracks_page(&mut tour);
    details::every_track_scene_and_clip_of_arrange_opens_its_own_page_naming_it(&mut tour);
    arrange::the_corners_gear_opens_the_current_songs_page(&mut tour);
    lists::a_click_on_each_modes_icon_shows_its_heading_and_its_list_and_each_row_opens_its_page_on_enter(
        &mut tour,
    );
    lists::the_pattern_groups_name_opens_a_picker_whose_click_shows_that_groups_patterns_and_closes_it(
        &mut tour,
    );
    lists::the_sidebars_list_keeps_its_cursor_in_view_as_it_moves_down(&mut tour);
    lists::shift_tab_moves_the_keys_between_the_glass_and_the_sidebar_whose_arrows_reach_its_icons_group_and_filter_box(
        &mut tour,
    );
    lists::a_digit_chooses_its_icons_mode_and_the_brackets_step_a_mode(&mut tour);
    lists::a_click_gives_the_keys_to_where_it_lands_the_arrows_moving_on_from_there(&mut tour);
    lists::j_on_a_sidebar_row_opens_its_page(&mut tour);
    details::every_draw_section_opens_and_closes_on_a_click_and_on_space_and_enter_showing_its_lines(&mut tour);
    menus::the_top_bars_play_says_its_key_under_the_pointer_and_lights_when_pressed(&mut tour);
    menus::letters_typed_into_the_filter_box_stay_in_the_box_and_filter_the_sidebars_list(
        &mut tour,
    );
    tour.finish();
}
