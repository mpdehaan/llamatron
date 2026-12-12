// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of actions as the page shows it, on the tour: the keys list on `F1`, a button of a bar, a letter typed
//! into a text box, the system's Edit items as the web engine raises them, and the row of tabs that scrolls. The
//! system's Cut and Paste acting on a text box's text need the real window; choosing one of llamatron's own menu
//! items, the system's chooser and a file dropped need a person too.

use llamatron_ux::actions::menus::SystemItem;
use serde::Deserialize;

use crate::constants::{KEYS_LIST_PICTURE, LIT, SYSTEM_ITEM_EVENTS, TRACK_TABS};
use crate::tour::{picture_path, Tour};
use crate::{DoorStep, PageDoor, SubwindowShown};

/// The keys list's title.
const KEYS_LIST: &str = "Keys";
/// What the top bar's Keys button says under the pointer.
const KEYS_BUTTON: &str = "Keys (F1)";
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

pub(crate) fn the_systems_cut_copy_and_paste_stay_in_a_text_box_and_reach_llamatron_elsewhere(
    tour: &mut Tour,
) {
    for event in SYSTEM_ITEM_EVENTS {
        let in_box = DoorStep::SystemItem { event: event.to_string(), in_box: true };
        let raised: SystemItemRaised = tour.ask(&in_box);
        tour.expect(raised == LEFT_TO_THE_BOX, format!("{event} in the box: {raised:?}"));
        let on_page = DoorStep::SystemItem { event: event.to_string(), in_box: false };
        let raised: SystemItemRaised = tour.ask(&on_page);
        tour.expect(raised == GREYED_FOR_LLAMATRON, format!("{event} on the page: {raised:?}"));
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

/// On a page: F1 opens the keys list boxed inside the glass, whose picture is saved, and so does the top bar's Keys
/// button; ESC closes it, then the page.
pub(crate) fn f1_opens_the_keys_list_over_the_page_and_escape_closes_it_before_the_page_under_it(
    tour: &mut Tour,
) {
    let is_keys_list = |shown: &Option<SubwindowShown>| {
        shown.as_ref().is_some_and(|shown| {
            shown.title == KEYS_LIST
                && shown.is_in_place
                && shown.rows.iter().any(|row| row.contains("ESC") && row.contains("Back"))
        })
    };
    let _: serde_json::Value = tour.ask(&DoorStep::Button { hint: KEYS_BUTTON.to_string() });
    let clicked: Option<SubwindowShown> = tour.ask(&DoorStep::Subwindow);
    tour.expect(is_keys_list(&clicked), format!("the Keys button opens {clicked:?}"));
    tour.press(&["Escape"]);
    tour.press(&["F1"]);
    let shown: Option<SubwindowShown> = tour.ask(&DoorStep::Subwindow);
    tour.expect(is_keys_list(&shown), format!("F1 opens {shown:?}"));
    let _: String = tour.ask(&DoorStep::Picture { path: picture_path(KEYS_LIST_PICTURE) });
    tour.press(&["Escape"]);
    let closed: Option<SubwindowShown> = tour.ask(&DoorStep::Subwindow);
    tour.expect(closed.is_none(), "ESC leaves the keys list open");
    let back = tour.stop().covering.back;
    tour.expect(!back.is_empty(), "ESC closes the page under the keys list with it");
    tour.press(&["Escape"]);
    let home = tour.stop().covering.back;
    tour.expect(home.is_empty(), "the second ESC does not go back to Arrange");
}

/// What typing into the filter box did: how many keys the page took from the box, and the rows the list shows.
#[derive(Deserialize)]
struct Typed {
    taken: u32,
    rows: u32,
}

pub(crate) fn letters_typed_into_the_filter_box_stay_in_the_box_and_filter_the_sidebars_list(
    tour: &mut Tour,
) {
    let all: Typed = tour.ask(&DoorStep::TypeFilter { text: String::new() });
    let typed: Typed = tour.ask(&DoorStep::TypeFilter { text: "bass 1g".to_string() });
    tour.expect(typed.taken == 0, "a key typed into the box reaches the page or an action");
    tour.expect(
        typed.rows < all.rows,
        format!("the box shows {} rows of {}", typed.rows, all.rows),
    );
}

/// A button's classes after it was clicked.
#[derive(Deserialize)]
struct Clicked {
    classes: String,
}

pub(crate) fn the_top_bars_play_says_its_key_under_the_pointer_and_lights_when_pressed(
    tour: &mut Tour,
) {
    let clicked: Clicked = tour.ask(&DoorStep::Button { hint: "Play (Space)".to_string() });
    tour.expect(clicked.classes.contains(LIT), format!("Play is not lit: {}", clicked.classes));
}

/// Which ends of the row of tabs have more tabs past them, and whether the row fits the glass.
#[derive(Deserialize, Debug, PartialEq)]
struct TabEnds {
    before: bool,
    after: bool,
    fits: bool,
}

/// On a track's page, its first tab chosen.
pub(crate) fn tabs_that_do_not_fit_scroll_sideways_behind_a_chevron_at_each_end_that_has_more(
    tour: &mut Tour,
) {
    let first: TabEnds = tour.ask(&DoorStep::TabEnds { chevrons: 0 });
    let at_first = TabEnds { before: false, after: true, fits: true };
    tour.expect(first == at_first, format!("the row of tabs at its first: {first:?}"));
    let last: TabEnds = tour.ask(&DoorStep::TabEnds { chevrons: TRACK_TABS });
    let at_last = TabEnds { before: true, after: false, fits: true };
    tour.expect(last == at_last, format!("the row of tabs at its last: {last:?}"));
}
