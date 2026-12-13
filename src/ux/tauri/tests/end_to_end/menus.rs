// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of actions as the page shows it, on the tour: the keys list on `F1`, a button of a bar, a letter typed
//! into a text box, the system's Edit items as the web engine raises them, and the row of tabs that scrolls. The
//! system's Cut and Paste acting on a text box's text need the real window; choosing one of llamatron's own menu
//! items, the system's chooser and a file dropped need a person too.

use llamatron_ux::actions::menus::{exports, SystemItem};
use llamatron_ux::actions::{find, ActionId};
use llamatron_ux::sample_pages::sample_file::SampleFile;
use llamatron_ux::sample_pages::sidebar_sample::SidebarSample;
use llamatron_ux::testing::constants::SET_PAGE;
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{GREYED, KEYS_LIST_PICTURE, LIT, SYSTEM_ITEM_EVENTS, TRACK_TABS};
use crate::tour::{picture_path, Tour};
use crate::{DoorStep, PageDoor, SubwindowShown};

/// The title of Help, whose first tab is the keys list.
const KEYS_LIST: &str = "Help";
/// What the top bar's Help button says under the pointer.
const KEYS_BUTTON: &str = "Help (F1)";
/// More presses of Up than any page has rows, past its top onto the top bar.
const PAST_THE_TOP: usize = 40;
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
    let keys_button = DoorStep::Button { hint: KEYS_BUTTON.to_string() };
    let back_hint = find(ActionId::Back).map(|(_, back)| back.hint()).unwrap_or_default();
    let closers = [
        ("F1 again", DoorStep::Keys { keys: vec!["F1".to_string()] }),
        ("the Keys button again", DoorStep::Button { hint: KEYS_BUTTON.to_string() }),
        ("the button in its corner", DoorStep::Button { hint: back_hint }),
        ("a click outside it", DoorStep::ClickShade),
    ];
    for (way, closer) in closers {
        let _: Value = tour.ask(&keys_button);
        let clicked: Option<SubwindowShown> = tour.ask(&DoorStep::Subwindow);
        tour.expect(is_keys_list(&clicked), format!("the Keys button opens {clicked:?}"));
        let _: Value = tour.ask(&closer);
        let closed: Option<SubwindowShown> = tour.ask(&DoorStep::Subwindow);
        tour.expect(closed.is_none(), format!("{way} leaves the keys list open"));
    }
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
struct ButtonClasses {
    classes: String,
}

pub(crate) fn the_top_bars_play_says_its_key_under_the_pointer_and_lights_when_pressed(
    tour: &mut Tour,
) {
    let clicked: ButtonClasses = tour.ask(&DoorStep::Button { hint: "Play (Space)".to_string() });
    tour.expect(clicked.classes.contains(LIT), format!("Play is not lit: {}", clicked.classes));
}

/// The action of the top bar's button under the keys' cursor, none while the keys are elsewhere.
#[derive(Deserialize)]
struct TopBarCursor {
    top_bar: Option<String>,
}

/// The action of the top bar's button under the keys' cursor, none while the keys are elsewhere.
fn on_top_bar(tour: &mut Tour) -> Option<String> {
    tour.ask::<TopBarCursor>(&DoorStep::Cursor).top_bar
}

/// What a top bar's button says under the pointer, from the table of actions.
fn hint_of(id: ActionId) -> String {
    find(id).map(|(_, action)| action.hint()).unwrap_or_default()
}

/// From Arrange: Up from the page's top gives the keys to the top bar, on its first button, the song's name; Right
/// moves along; Down gives them back and Up brings them to the button left; ENTER on the gear opens the set's
/// File/Global page, as a click on it does; a click on the song's name opens its page; the song's ▾ drops down the
/// songs, the current one, then "+ Add", under the song's button; Export opens a dialog of every export; Save stands
/// greyed.
pub(crate) fn the_top_bars_buttons_answer_a_click_and_the_keys_from_the_page(tour: &mut Tour) {
    let song =
        SampleFile::Sidebar.read::<SidebarSample>().current_song().unwrap_or_default().to_string();
    tour.press(&["ArrowUp"; PAST_THE_TOP]);
    let first = on_top_bar(tour);
    tour.expect(
        first.as_deref() == Some("SongSettings"),
        format!("Up past the top reaches {first:?}"),
    );
    tour.press(&["ArrowRight", "ArrowDown"]);
    let below = on_top_bar(tour);
    tour.expect(below.is_none(), format!("Down from the top bar stays on {below:?}"));
    tour.press(&["ArrowUp"; PAST_THE_TOP]);
    let again = on_top_bar(tour);
    tour.expect(
        again.as_deref() == Some("Songs"),
        format!("Up comes back to {again:?}, not where it was left"),
    );
    tour.press(&["ArrowRight", "Enter"]);
    let by_keys = tour.stop().shown.text;
    tour.expect(by_keys.contains(SET_PAGE), format!("ENTER on the gear opens {by_keys}"));
    let _: Value = tour.ask(&DoorStep::Back);
    for (id, name) in [(ActionId::SetSettings, SET_PAGE), (ActionId::SongSettings, song.as_str())] {
        let _: Value = tour.ask(&DoorStep::Button { hint: hint_of(id) });
        let opened = tour.walk_page(name).shown.text;
        tour.expect(opened.contains(name), format!("{id:?} clicked opens {opened}"));
        let _: Value = tour.ask(&DoorStep::Back);
    }
    let _: Value = tour.ask(&DoorStep::Button { hint: hint_of(ActionId::Songs) });
    let songs: Option<SubwindowShown> = tour.ask(&DoorStep::Subwindow);
    let rows = songs.as_ref().map(|shown| shown.rows.clone()).unwrap_or_default();
    let is_song_then_add = rows.split_last().is_some_and(|(_, songs)| songs == [song.clone()]);
    tour.expect(is_song_then_add, format!("the songs, then the row that adds one: {songs:?}"));
    tour.expect(
        songs.is_some_and(|shown| shown.is_in_place && shown.title == song),
        "the songs stand under the song",
    );
    tour.press(&["Escape"]);
    let _: Value = tour.ask(&DoorStep::Button { hint: hint_of(ActionId::Export) });
    let exported: Option<SubwindowShown> = tour.ask(&DoorStep::Subwindow);
    let is_every_export =
        exported.as_ref().is_some_and(|shown| shown.rows.len() == exports().len());
    tour.expect(
        is_every_export && exported.is_some_and(|shown| shown.is_in_place),
        "Export opens a dialog of every export inside the glass",
    );
    tour.press(&["Escape"]);
    let save: ButtonClasses = tour.ask(&DoorStep::Button { hint: hint_of(ActionId::Save) });
    tour.expect(save.classes.contains(GREYED), format!("Save is not greyed: {}", save.classes));
    tour.stop();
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
