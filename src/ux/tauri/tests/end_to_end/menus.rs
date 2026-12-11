// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of actions as the page shows it, on the headless page: the keys list on `F1`, a button of a bar, a
//! letter typed into a text box, and the row of tabs that scrolls. The system's menu bar is read back by the test
//! `menu_bar`; choosing one of its items, the system's chooser and a file dropped need the real window and a person.

use std::fs;

use llamatron_ux::sample_pages::sample_file::SampleFile;
use llamatron_ux::sample_pages::sample_start::SampleStart;
use serde::Deserialize;

use crate::constants::{KEYS_LIST_PICTURE, LIT, PICTURES, PICTURE_EXTENSION, TRACK_TABS};
use crate::{from_crate, DoorStep, PageDoor};

/// The keys list's title.
const KEYS_LIST: &str = "Keys on this page";

/// What the subwindow shows: its title, and its rows' words.
#[derive(Deserialize, Debug)]
struct SubwindowShown {
    title: String,
    rows: Vec<String>,
}

/// What the page's door says of the breadcrumbs, among what covers the page area.
#[derive(Deserialize)]
struct Crumbs {
    breadcrumbs: Vec<String>,
}

fn on_track_page() -> PageDoor {
    PageDoor::headless_on(Some(SampleStart::File(SampleFile::TrackSettings)))
}

#[test]
fn f1_opens_the_keys_list_over_the_page_and_escape_closes_it_before_the_page_under_it() {
    let mut door = on_track_page();
    door.press(&["F1"]);
    let shown: Option<SubwindowShown> = door.ask(&DoorStep::Subwindow);
    let shown = shown.expect("the keys list is open");
    assert_eq!(shown.title, KEYS_LIST);
    assert!(shown.rows.iter().any(|row| row.contains("ESC") && row.contains("Back")), "{shown:?}");
    let pictures = from_crate(PICTURES);
    fs::create_dir_all(&pictures).expect("the pictures' folder is made");
    let path = pictures.join(KEYS_LIST_PICTURE).with_extension(PICTURE_EXTENSION);
    let _: String = door.ask(&DoorStep::Picture { path });
    door.press(&["Escape"]);
    assert!(door.ask::<Option<SubwindowShown>>(&DoorStep::Subwindow).is_none());
    assert!(
        !door.ask::<Crumbs>(&DoorStep::Covering).breadcrumbs.is_empty(),
        "the track's page stays"
    );
    door.press(&["Escape"]);
    assert!(door.ask::<Crumbs>(&DoorStep::Covering).breadcrumbs.is_empty(), "then Arrange");
}

/// What typing into the filter box did: how many keys the page took from the box, and the rows the list shows.
#[derive(Deserialize)]
struct Typed {
    taken: u32,
    rows: u32,
}

#[test]
fn letters_typed_into_the_filter_box_stay_in_the_box_and_filter_the_sidebars_list() {
    let mut door = PageDoor::headless();
    let all: Typed = door.ask(&DoorStep::TypeFilter { text: String::new() });
    let typed: Typed = door.ask(&DoorStep::TypeFilter { text: "bass 1g".to_string() });
    assert_eq!(typed.taken, 0, "no key typed into the box reaches the page or an action");
    assert!(typed.rows < all.rows, "{} rows of {}", typed.rows, all.rows);
}

/// A button's classes after it was clicked.
#[derive(Deserialize)]
struct Clicked {
    classes: String,
}

#[test]
fn the_top_bars_play_says_its_key_under_the_pointer_and_lights_when_pressed() {
    let mut door = PageDoor::headless();
    let clicked: Clicked = door.ask(&DoorStep::Button { hint: "Play (Space)".to_string() });
    assert!(clicked.classes.contains(LIT), "{}", clicked.classes);
}

/// Which ends of the row of tabs have more tabs past them, and whether the row fits the glass.
#[derive(Deserialize, Debug, PartialEq)]
struct TabEnds {
    before: bool,
    after: bool,
    fits: bool,
}

#[test]
fn tabs_that_do_not_fit_scroll_sideways_behind_a_chevron_at_each_end_that_has_more() {
    let mut door = on_track_page();
    let first: TabEnds = door.ask(&DoorStep::TabEnds { chevrons: 0 });
    assert_eq!(first, TabEnds { before: false, after: true, fits: true });
    let last: TabEnds = door.ask(&DoorStep::TabEnds { chevrons: TRACK_TABS });
    assert_eq!(last, TabEnds { before: true, after: false, fits: true });
}
