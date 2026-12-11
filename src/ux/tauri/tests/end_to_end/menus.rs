// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of actions as the page shows it, on the headless page: the keys list on `F1`, a button of a bar, a
//! letter typed into a text box, the system's Edit items as the web engine raises them, and the row of tabs that
//! scrolls. The system's Cut and Paste acting on a text box's text need the real window; choosing one of llamatron's
//! own menu items, the system's chooser and a file dropped need a person too.

use std::fs;

use llamatron_ux::actions::menus::SystemItem;
use llamatron_ux::sample_pages::sample_start::SampleStart;
use llamatron_ux::testing::constants::SAMPLE_TRACK_PAGE;
use serde::Deserialize;

use crate::constants::{
    KEYS_LIST_PICTURE, LIT, PICTURES, PICTURE_EXTENSION, SYSTEM_ITEM_EVENTS, TRACK_TABS,
};
use crate::{from_crate, DoorStep, PageDoor};

/// The keys list's title.
const KEYS_LIST: &str = "Keys on this page";
/// What is typed into the filter box, cut from it and pasted back.
const FILTER_TEXT: &str = "bass 1";

/// Whether the page took the web engine's question whether a system's item is greyed, and the item chosen.
#[derive(Deserialize, Debug, PartialEq)]
struct SystemItemRaised {
    is_question_taken: bool,
    is_choice_taken: bool,
}

/// The filter box's text.
#[derive(Deserialize)]
struct FilterText {
    text: String,
}

/// The system's Cut, Copy and Paste in the filter box, left to the box; on the page while llamatron's actions are
/// greyed, greyed, and taken by the page for llamatron when chosen.
const LEFT_TO_THE_BOX: SystemItemRaised =
    SystemItemRaised { is_question_taken: false, is_choice_taken: false };
const GREYED_FOR_LLAMATRON: SystemItemRaised =
    SystemItemRaised { is_question_taken: false, is_choice_taken: true };

#[test]
fn the_systems_cut_copy_and_paste_stay_in_a_text_box_and_reach_llamatron_elsewhere() {
    let mut door = PageDoor::headless();
    for event in SYSTEM_ITEM_EVENTS {
        let in_box = DoorStep::SystemItem { event: event.to_string(), in_box: true };
        assert_eq!(door.ask::<SystemItemRaised>(&in_box), LEFT_TO_THE_BOX, "{event} in the box");
        let on_page = DoorStep::SystemItem { event: event.to_string(), in_box: false };
        assert_eq!(
            door.ask::<SystemItemRaised>(&on_page),
            GREYED_FOR_LLAMATRON,
            "{event} on the page"
        );
    }
}

#[test]
#[ignore = "opens the real window and replaces the clipboard's text: run by make -f Makefile.dev test-window"]
fn the_systems_cut_and_paste_act_on_the_filter_boxs_text() {
    let mut door = PageDoor::in_window();
    let _: Typed = door.ask(&DoorStep::TypeFilter { text: FILTER_TEXT.to_string() });
    assert_eq!(door.ask::<FilterText>(&DoorStep::FilterBox).text, FILTER_TEXT);
    door.ask::<()>(&DoorStep::SystemItemChosen { item: SystemItem::Cut });
    assert_eq!(door.ask::<FilterText>(&DoorStep::FilterBox).text, "", "Cut took the box's text");
    door.ask::<()>(&DoorStep::SystemItemChosen { item: SystemItem::Paste });
    assert_eq!(door.ask::<FilterText>(&DoorStep::FilterBox).text, FILTER_TEXT, "Paste put it back");
}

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
    PageDoor::headless_on(Some(SampleStart::Page(SAMPLE_TRACK_PAGE.to_string())))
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
