// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The table of actions as the page shows it, on the tour: the keys list on `F1`, a button of a bar, a letter typed
//! into a text box, the system's Edit items as the web engine raises them, and the row of tabs that scrolls. The
//! system's Cut and Paste acting on a text box's text need the real window; choosing one of llamatron's own menu
//! items, the system's chooser and a file dropped need a person too.

use std::collections::BTreeSet;

use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::bars::TOP_BAR_ORDER;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::menus::SystemMenuItem;
use llamatron_model::objects::naming::MAX_NAME_LENGTH;
use llamatron_ux::actions::hint;
use llamatron_ux::description::arrange::UiSceneRow;
use llamatron_ux::description::button_bar::bar_buttons;
use llamatron_ux::description::page::UiPageDescription;
use llamatron_ux::window::UiWindow;
use serde::Deserialize;
use serde_json::Value;

use crate::constants::{DOWN, ENTER, LIT, RIGHT, SYSTEM_ITEM_EVENTS, TRACK_TABS, UNDO, UP};
use crate::lists::{choose_mode, close_list, PATTERNS, PATTERNS_KEY};
use crate::tour::UiTour;
use crate::window::UiStopReport;
use crate::{UiDoorStep, UiMarkScroll, UiPageDoor, UiScrolledPlace, UiSubwindowShown};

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
struct UiSystemItemRaised {
    is_question_taken: bool,
    is_choice_taken: bool,
}

/// The filter box's text.
#[derive(Deserialize)]
struct UiFilterText {
    text: String,
}

/// The system's Cut, Copy and Paste in the filter box, left to the box; on a clip of Arrange, where llamatron's Cut,
/// Copy and Paste act, taken by the page for llamatron, asked whether greyed and chosen.
const LEFT_TO_THE_BOX: UiSystemItemRaised =
    UiSystemItemRaised { is_question_taken: false, is_choice_taken: false };
const TAKEN_FOR_LLAMATRON: UiSystemItemRaised =
    UiSystemItemRaised { is_question_taken: true, is_choice_taken: true };

/// In the filter box the system's items are the box's; on Arrange's first clip they are llamatron's: Copy, then Cut,
/// which takes the clip out, then Paste, which puts it back in its cell, so that Arrange shows what it showed; the two
/// edits are undone.
pub(crate) fn the_systems_cut_copy_and_paste_stay_in_a_text_box_and_reach_llamatron_elsewhere(
    tour: &mut UiTour,
) {
    let before = tour.door_window(arrange_clips);
    let arrange = crate::test_arrange();
    let first_clip = arrange.scenes.iter().enumerate().find_map(|(at, row)| {
        let column = row.cells.iter().position(|cell| cell.clip.is_some())?;
        let place = crate::arrange::clip_place(&arrange, at, column)?;
        Some((row.header.name.clone(), crate::arrange::rights_to(&arrange, at, &place)?))
    });
    let Some((scene, rights)) = first_clip else {
        return tour.fault("the tests' set has no clip");
    };
    choose_mode(tour, PATTERNS);
    for event in SYSTEM_ITEM_EVENTS {
        tour.click(&scene);
        tour.press(&vec![RIGHT; rights]);
        let in_box = UiDoorStep::SystemItem { event: event.to_string(), in_box: true };
        let raised: UiSystemItemRaised = tour.ask(&in_box);
        tour.expect(raised == LEFT_TO_THE_BOX, format!("{event} in the box: {raised:?}"));
        let on_page = UiDoorStep::SystemItem { event: event.to_string(), in_box: false };
        let raised: UiSystemItemRaised = tour.ask(&on_page);
        tour.expect(raised == TAKEN_FOR_LLAMATRON, format!("{event} on a clip: {raised:?}"));
    }
    let after = tour.door_window(arrange_clips);
    tour.expect(after == before, format!("Copy, Cut and Paste on a clip leave {after:?}"));
    tour.press(&[UNDO, UNDO]);
    close_list(tour);
}

/// What each cell of Arrange shows, scene by scene: its clip's name and marks, none where it is empty.
fn arrange_clips(window: &mut UiWindow) -> Vec<Vec<Option<(String, String)>>> {
    let Some(UiPageDescription::Arrange(arrange)) = window.description().page else {
        return Vec::new();
    };
    let cells = |row: &UiSceneRow| {
        let clips = row.cells.iter().map(|cell| cell.clip.as_ref());
        clips.map(|clip| clip.map(|clip| (clip.name.clone(), clip.marks.clone()))).collect()
    };
    arrange.scenes.iter().map(cells).collect()
}

#[test]
#[ignore = "opens the real window and replaces the clipboard's text: run by make -f Makefile.dev test-window"]
fn the_systems_cut_and_paste_act_on_the_filter_boxs_text() {
    let mut door = UiPageDoor::in_window();
    door.press(&[PATTERNS_KEY]);
    let _: UiTyped = door.ask(&UiDoorStep::TypeFilter { text: FILTER_TEXT.to_string() });
    assert_eq!(door.ask::<UiFilterText>(&UiDoorStep::FilterBox).text, FILTER_TEXT);
    door.ask::<()>(&UiDoorStep::SystemItemChosen { item: SystemMenuItem::Cut });
    assert_eq!(
        door.ask::<UiFilterText>(&UiDoorStep::FilterBox).text,
        "",
        "Cut took the box's text"
    );
    door.ask::<()>(&UiDoorStep::SystemItemChosen { item: SystemMenuItem::Paste });
    assert_eq!(
        door.ask::<UiFilterText>(&UiDoorStep::FilterBox).text,
        FILTER_TEXT,
        "Paste put it back"
    );
}

/// On a page: F1 opens the keys list boxed inside the glass, pictured, its scroll mark shown only where
/// it is taller than the dialog, and so does the top bar's Keys button; ESC closes it, then the page.
pub(crate) fn f1_opens_the_keys_list_over_the_page_and_escape_closes_it_before_the_page_under_it(
    tour: &mut UiTour,
) {
    let is_keys_list = |shown: &Option<UiSubwindowShown>| {
        shown.as_ref().is_some_and(|shown| {
            shown.title == KEYS_LIST
                && shown.is_in_place
                && shown.rows.iter().any(|row| row.contains("ESC") && row.contains("Back"))
        })
    };
    let keys_button = UiDoorStep::Button { hint: KEYS_BUTTON.to_string() };
    let closers = [
        ("F1 again", UiDoorStep::Keys { keys: vec!["F1".to_string()] }),
        ("the Keys button again", UiDoorStep::Button { hint: KEYS_BUTTON.to_string() }),
        ("a click outside it", UiDoorStep::ClickShade),
    ];
    for (way, closer) in closers {
        let _: Value = tour.ask(&keys_button);
        let clicked: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
        tour.expect(is_keys_list(&clicked), format!("the Keys button opens {clicked:?}"));
        let _: Value = tour.ask(&closer);
        let closed: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
        tour.expect(closed.is_none(), format!("{way} leaves the keys list open"));
    }
    tour.press(&["F1"]);
    let shown: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    tour.expect(is_keys_list(&shown), format!("F1 opens {shown:?}"));
    tour.picture_named("the keys list over a track's page");
    let marked: UiMarkScroll =
        tour.ask(&UiDoorStep::ScrollMark { place: UiScrolledPlace::Dialog, across: false });
    tour.expect(marked.is_right(), format!("the keys list's scroll mark: {marked:?}"));
    tour.press(&["Escape"]);
    let closed: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    tour.expect(closed.is_none(), "ESC leaves the keys list open");
    let under = tour.stop().covering;
    tour.expect(!under.is_on_arrange, "ESC closes the page under the keys list with it");
    tour.press(&["Escape"]);
    let home = tour.stop().covering;
    tour.expect(home.is_on_arrange, "the second ESC does not go back to Arrange");
}

/// What typing into the filter box did: how many keys the page took from the box, the most characters the box takes,
/// and the rows the list shows.
#[derive(Deserialize)]
struct UiTyped {
    taken: u32,
    longest: u32,
    rows: u32,
}

pub(crate) fn letters_typed_into_the_filter_box_stay_in_the_box_and_filter_the_sidebars_list(
    tour: &mut UiTour,
) {
    choose_mode(tour, PATTERNS);
    let all: UiTyped = tour.ask(&UiDoorStep::TypeFilter { text: String::new() });
    let typed: UiTyped = tour.ask(&UiDoorStep::TypeFilter { text: "bass 1g".to_string() });
    tour.expect(typed.taken == 0, "a key typed into the box reaches the page or an action");
    let longest = crate::first_sidebar().filter_longest;
    tour.expect(
        typed.longest == longest,
        format!("the box takes {} characters, not the filter's {longest}", typed.longest),
    );
    tour.expect(
        typed.rows < all.rows,
        format!("the box shows {} rows of {}", typed.rows, all.rows),
    );
}

/// A button's classes after it was clicked.
#[derive(Deserialize)]
struct UiButtonClasses {
    classes: String,
}

pub(crate) fn the_top_bars_play_says_its_key_under_the_pointer_and_lights_when_pressed(
    tour: &mut UiTour,
) {
    let clicked: UiButtonClasses =
        tour.ask(&UiDoorStep::Button { hint: "Play (Space)".to_string() });
    tour.expect(clicked.classes.contains(LIT), format!("Play is not lit: {}", clicked.classes));
    tour.picture_named("Play lit");
}

/// The action of the top bar's button under the keys' cursor, none while the keys are elsewhere.
#[derive(Deserialize)]
struct UiTopBarCursor {
    top_bar: Option<String>,
}

/// The action of the top bar's button under the keys' cursor, none while the keys are elsewhere.
fn on_top_bar(tour: &mut UiTour) -> Option<String> {
    tour.ask::<UiTopBarCursor>(&UiDoorStep::Cursor).top_bar
}

/// What a top bar's button says under the pointer, from the table of actions.
fn hint_of(id: Command) -> String {
    hint(id)
}

/// From Arrange: Up from the page's top and past the line over it gives the keys to the top bar, on its first button;
/// Right moves along; Down gives them back and Up brings them to the button left; ENTER on the song's name opens its page,
/// as a click on it does; the song's ▾ drops down the songs, the current one, then "+ Add", under the song's button;
/// Export opens a dialog of every export.
pub(crate) fn the_top_bars_buttons_answer_a_click_and_the_keys_from_the_page(tour: &mut UiTour) {
    let song = crate::current_song();
    let buttons: Vec<String> = tour
        .door_window(|window| bar_buttons(&window.dispatcher(), &TOP_BAR_ORDER))
        .into_iter()
        .map(|button| format!("{:?}", button.action))
        .collect();
    tour.press(&[UP; PAST_THE_TOP]);
    let first = on_top_bar(tour);
    tour.expect(first.as_ref() == buttons.first(), format!("Up past the top reaches {first:?}"));
    tour.press(&[RIGHT, DOWN]);
    let below = on_top_bar(tour);
    tour.expect(below.is_none(), format!("Down from the top bar stays on {below:?}"));
    tour.press(&[UP; PAST_THE_TOP]);
    let again = on_top_bar(tour);
    tour.expect(
        again.as_ref() == buttons.get(1),
        format!("Up comes back to {again:?}, not where it was left"),
    );
    let settings = format!("{:?}", Command::SongSettings);
    let to_song = buttons.iter().position(|button| *button == settings).unwrap_or_default();
    tour.press(&vec![RIGHT; to_song.saturating_sub(1)]);
    tour.press(&["Enter"]);
    let by_keys = tour.stop();
    let is_song =
        |opened: &UiStopReport| !opened.covering.is_on_arrange && opened.shown.text.contains(&song);
    tour.expect(is_song(&by_keys), format!("ENTER on the song opens {:?}", by_keys.covering));
    let _: Value = tour.ask(&UiDoorStep::Back);
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint_of(Command::SongSettings) });
    let opened = tour.walk_page(&song);
    tour.expect(is_song(&opened), format!("the song clicked opens {:?}", opened.covering));
    the_songs_and_export_open_in_place(tour, &song);
}

/// The song's ▾ drops down the songs, the current one, then "+ Add", under the song's button; Export opens a dialog of
/// every export inside the glass.
fn the_songs_and_export_open_in_place(tour: &mut UiTour, song: &str) {
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint_of(Command::Songs) });
    let songs: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let rows = songs.as_ref().map(|shown| shown.rows.clone()).unwrap_or_default();
    let is_song_then_add = rows.split_last().is_some_and(|(_, songs)| songs == [song]);
    tour.expect(is_song_then_add, format!("the songs, then the row that adds one: {songs:?}"));
    tour.expect(
        songs.is_some_and(|shown| shown.is_in_place && shown.title == song),
        "the songs stand under the song",
    );
    tour.press(&["Escape"]);
    a_song_of_the_longest_name_shows_whole_in_the_songs_dropdown(tour);
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint_of(Command::Export) });
    let exported: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let is_every_export =
        exported.as_ref().is_some_and(|shown| shown.rows.len() == ExportKind::ALL.len());
    tour.expect(
        is_every_export && exported.is_some_and(|shown| shown.is_in_place),
        "Export opens a dialog of every export inside the glass",
    );
    tour.press(&["Escape"]);
    tour.stop();
}

/// A name as long as a name may be, of the widest letter.
pub(crate) fn longest_name() -> String {
    let widest_letter = 'm';
    let length = usize::try_from(MAX_NAME_LENGTH).unwrap_or_default();
    std::iter::repeat_n(widest_letter, length).collect()
}

/// A song added through the songs dropdown's last row under a name as long as a name may be shows whole when the
/// dropdown opens again, the dropdown wider than the song's button where it must be and still lined up under it
/// (3120); Undo takes the song out again.
fn a_song_of_the_longest_name_shows_whole_in_the_songs_dropdown(tour: &mut UiTour) {
    let longest = longest_name();
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint_of(Command::Songs) });
    let songs: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let add_row = songs.and_then(|shown| shown.rows.last().cloned()).unwrap_or_default();
    tour.click(&add_row);
    let _: Value = tour.ask(&UiDoorStep::TypeBox { text: longest.clone() });
    tour.press(&[ENTER]);
    let _: Value = tour.ask(&UiDoorStep::Button { hint: hint_of(Command::Songs) });
    let shown: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    let is_whole = shown.as_ref().is_some_and(|shown| {
        shown.rows.contains(&longest) && shown.cut.is_empty() && shown.is_in_place
    });
    tour.expect(is_whole, format!("the songs dropdown shows {longest} whole: {shown:?}"));
    tour.press(&["Escape", UNDO]);
}

/// The tabs a row shows, whether a chevron is seen before and after them, and whether the row fits the glass.
#[derive(Deserialize, Debug, PartialEq)]
struct UiTabEnds {
    tabs: Vec<String>,
    before: bool,
    after: bool,
    fits: bool,
}

/// The row of tabs after one click at a time on a chevron at one end, until that chevron goes.
fn tabs_clicked_through(tour: &mut UiTour, chevrons: i32) -> Vec<UiTabEnds> {
    let mut stops: Vec<UiTabEnds> = vec![tour.ask(&UiDoorStep::TabEnds { chevrons: 0 })];
    let has_more = |stop: &UiTabEnds| if chevrons < 0 { stop.before } else { stop.after };
    while stops.last().is_some_and(has_more) && stops.len() <= TRACK_TABS {
        stops.push(tour.ask(&UiDoorStep::TabEnds { chevrons }));
    }
    stops
}

/// On a track's page, its first tab chosen: a click on the chevron after the tabs shows the next tab, until the last
/// is shown and that chevron goes, one before the tabs seen from the first click on; and a click on that one shows
/// the tab before, back to the first.
pub(crate) fn tabs_that_do_not_fit_scroll_sideways_behind_a_chevron_at_each_end_that_has_more(
    tour: &mut UiTour,
) {
    let forward = tabs_clicked_through(tour, 1);
    let is_in_order = forward.iter().enumerate().all(|(clicks, stop)| {
        stop.fits
            && stop.before == (clicks > 0)
            && stop.after == (clicks + 1 < forward.len())
            && (clicks == 0 || forward[clicks - 1].tabs.get(1) == stop.tabs.first())
    });
    let seen: BTreeSet<&String> = forward.iter().flat_map(|stop| &stop.tabs).collect();
    let has_both = forward.iter().any(|stop| stop.before && stop.after);
    tour.expect(
        is_in_order && has_both && seen.len() == TRACK_TABS,
        format!("the chevron after the tabs shows them one by one: {forward:?}"),
    );
    let back = tabs_clicked_through(tour, -1);
    tour.expect(
        back.last() == forward.first(),
        format!("the chevron before the tabs brings the first back: {back:?}"),
    );
}
