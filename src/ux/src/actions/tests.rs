// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Walks of the table of actions, over every sample the window opens on.

use std::collections::HashSet;

use llamatron_strings::named;
use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{
    PageName, MSG_EXPORT_CATEGORIES, MSG_MIDI_EXPORT_CHOICES, MSG_MIDI_EXPORT_HEADING,
};
use llamatron_strings::text::window::{
    MSG_WINDOW_COPY, MSG_WINDOW_CUT, MSG_WINDOW_DELETE, MSG_WINDOW_FRACTURE,
    MSG_WINDOW_INSERT_SCENE, MSG_WINDOW_KEYS_LIST, MSG_WINDOW_MENU_APP, MSG_WINDOW_MENU_EDIT,
    MSG_WINDOW_MENU_FILE, MSG_WINDOW_MENU_HELP, MSG_WINDOW_MENU_WINDOW, MSG_WINDOW_NOT_BUILT,
    MSG_WINDOW_OPEN, MSG_WINDOW_PASTE, MSG_WINDOW_PLAY, MSG_WINDOW_REDO, MSG_WINDOW_SILENCE,
    MSG_WINDOW_UNDO,
};

use crate::actions::edit::SystemItem;
use crate::actions::{ActionId, ActionPlace, ActionStanding, MenuPlace, UserAction};
use crate::description::menu_bar::{MenuBarDescription, MenuDescription, MenuEntry};
use crate::description::page::PageDescription;
use crate::description::subwindow::SubwindowDescription;
use crate::keys::constants::{ENTER, F1};
use crate::keys::resolver::action_for;
use crate::sample_pages::sample_start::SampleStart;
use crate::testing::constants::{SAMPLE_SCENE, SAMPLE_TRACK, SAMPLE_TRACK_PAGE};
use crate::testing::DescriptionReader;
use crate::window::input::{ChosenAction, ClickCount, UserInput};
use crate::window::UxWindow;

/// The tracker's export categories the File menu's Export lists by their own words, by their place in its list.
const LIVE_SET_CATEGORY: usize = 0;
const WAV_CATEGORY: usize = 2;

/// The window opened on every sample, then again with something playing and with the keys list open over it.
fn every_window() -> impl Iterator<Item = (String, UxWindow)> {
    SampleStart::all().flat_map(|sample| {
        let mut playing = UxWindow::on_sample(Some(sample.clone()));
        playing.play();
        let mut listing = UxWindow::on_sample(Some(sample.clone()));
        if let Some(keys_list) = action_for(&listing, F1) {
            keys_list.perform(&mut listing);
        }
        let name = sample.name().to_string();
        [
            (name.clone(), UxWindow::on_sample(Some(sample))),
            (format!("{name}, playing"), playing),
            (format!("{name}, keys list open"), listing),
        ]
    })
}

#[test]
fn every_action_is_in_a_menu_or_on_a_bar_or_has_a_key() {
    for action in UserAction::all() {
        let is_placed = !matches!(action.place, ActionPlace::KeyAlone);
        assert!(is_placed || !action.keys.is_empty(), "{:?} cannot be reached", action.id);
    }
}

#[test]
fn no_two_actions_share_a_name_and_every_one_has_a_title() {
    let mut names = Vec::new();
    for action in UserAction::all() {
        assert!(!names.contains(&action.id), "{:?} is in the table twice", action.id);
        names.push(action.id);
        assert!(!action.title.is_empty(), "{:?} has no title", action.id);
    }
}

#[test]
fn no_two_actions_that_a_key_reaches_at_once_share_the_key() {
    for (name, window) in every_window() {
        let mut taken = HashSet::new();
        let reached = UserAction::all().filter(|action| {
            action.is_reached(&window) && action.standing(&window) == ActionStanding::Applies
        });
        for chord in reached.flat_map(|action| action.keys) {
            assert!(taken.insert(chord.name), "{name}: two actions take {}", chord.name);
        }
    }
}

/// The titles of the keys list's rows, opened with `F1` over what the reader shows; none where it does not open.
fn keys_listed(reader: &mut DescriptionReader) -> Vec<String> {
    reader.press(F1);
    let Some(SubwindowDescription::Open { look, .. }) = reader.subwindow() else {
        return Vec::new();
    };
    let PageDescription::List(list) = look.as_ref() else {
        return Vec::new();
    };
    list.rows.iter().filter_map(|row| row.cells.last()).map(|cell| cell.text.clone()).collect()
}

/// Arrange, the cursor put on a named header by a click.
fn on_arranges(header: &str) -> DescriptionReader {
    let mut reader = DescriptionReader::new();
    assert!(reader.click(header, ClickCount::Single), "{header} is on Arrange");
    reader
}

#[test]
fn the_keys_list_names_exactly_the_actions_with_keys_that_apply_where_the_cursor_is() {
    let on_track = keys_listed(&mut on_arranges(SAMPLE_TRACK));
    let expected = [
        MSG_ABOUT_TITLE,
        MSG_WINDOW_OPEN,
        MSG_WINDOW_KEYS_LIST,
        MSG_WINDOW_PLAY,
        MSG_WINDOW_SILENCE,
        MSG_WINDOW_FRACTURE,
    ];
    assert_eq!(on_track, expected);
    let on_scene = keys_listed(&mut on_arranges(SAMPLE_SCENE));
    assert!(on_scene.contains(&MSG_WINDOW_INSERT_SCENE.to_string()));
}

/// The standing of a button of the page's bar; none where the bar has no such button.
fn page_button(reader: &DescriptionReader, id: ActionId) -> Option<ActionStanding> {
    let buttons = &reader.info_bar()?.buttons;
    buttons.iter().find(|button| button.action == id).map(|button| button.standing)
}

#[test]
fn arranges_bar_greys_what_does_not_apply_where_the_cursor_is_and_no_other_page_shows_it() {
    let on_track = on_arranges(SAMPLE_TRACK);
    assert_eq!(page_button(&on_track, ActionId::Fracture), Some(ActionStanding::Applies));
    assert_eq!(page_button(&on_track, ActionId::InsertScene), Some(ActionStanding::Greyed));
    assert_eq!(page_button(&on_track, ActionId::SceneView), Some(ActionStanding::Greyed));
    let buttons: Vec<ActionId> = on_track
        .info_bar()
        .iter()
        .flat_map(|bar| &bar.buttons)
        .map(|button| button.action)
        .collect();
    assert_eq!(buttons, [ActionId::InsertScene, ActionId::Fracture, ActionId::SceneView]);
    let track_page = Some(SampleStart::Page(SAMPLE_TRACK_PAGE.to_string()));
    let on_track_page = DescriptionReader::opened_on(track_page);
    assert_eq!(page_button(&on_track_page, ActionId::Fracture), None);
}

#[test]
fn new_stands_first_at_the_sidebars_foot_in_the_patterns_mode() {
    let reader = DescriptionReader::new();
    let foot = reader.sidebar().map(|sidebar| sidebar.buttons.clone()).unwrap_or_default();
    let actions: Vec<ActionId> = foot.iter().map(|button| button.action).collect();
    assert_eq!(actions, [ActionId::New, ActionId::Group, ActionId::Ungroup, ActionId::Sort]);
}

#[test]
fn a_button_whose_action_is_not_built_says_so_under_the_pointer_and_every_other_does_something() {
    let not_built = |action: &UserAction| {
        action.hint().ends_with(&named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, "".into())]))
    };
    for action in UserAction::all() {
        assert_eq!(not_built(action), action.does.is_none(), "{:?}", action.id);
    }
    let fracture = UserAction::find(ActionId::Fracture).expect("Fracture is in the table");
    assert!(not_built(fracture));
}

#[test]
fn a_patterns_page_shows_the_pattern_bar_whose_first_button_switches_between_its_two_views() {
    let mut reader = DescriptionReader::new();
    assert!(reader.click_cell(SAMPLE_TRACK, SAMPLE_SCENE, ClickCount::Double));
    reader.press(ENTER);
    let view = |reader: &DescriptionReader| reader.info_bar().and_then(|bar| bar.view.clone());
    assert_eq!(view(&reader).as_deref(), Some("Piano roll"));
    assert_eq!(page_button(&reader, ActionId::StepsOrPianoRoll), Some(ActionStanding::Applies));
    let roll = reader.details_text();
    reader.send(UserInput::Action(ChosenAction { action: ActionId::StepsOrPianoRoll }));
    assert_eq!(view(&reader).as_deref(), Some("Steps"));
    assert_ne!(reader.details_text(), roll);
}

#[test]
fn a_click_on_a_sidebar_mode_shows_its_heading_and_its_own_list() {
    let mut reader = DescriptionReader::new();
    assert!(reader.click_mode("Grooves"));
    let sidebar = reader.sidebar().expect("the sidebar is described");
    assert!(sidebar.modes.iter().any(|mode| mode.is_chosen && mode.title == "Grooves"));
    assert!(sidebar.list.rows.iter().any(|row| row.name() == "swing 54"));
    assert!(sidebar.group.is_none());
    assert!(sidebar.buttons.is_empty(), "no mode but Patterns has its buttons yet");
}

/// A menu's entry by its title: an item's title and whether it is greyed, or a menu under it.
fn entry<'a>(menu: &'a MenuDescription, title: &str) -> Option<&'a MenuEntry> {
    menu.entries.iter().find(|entry| entry_title(entry) == title)
}

fn entry_title(entry: &MenuEntry) -> &str {
    match entry {
        MenuEntry::Item(item) => item.title.as_str(),
        MenuEntry::Menu(menu) => menu.title.as_str(),
    }
}

/// The titles of a menu's entries, in order.
fn titles(menu: &MenuDescription) -> Vec<&str> {
    menu.entries.iter().map(entry_title).collect()
}

/// A menu on the bar, or under another, by its title.
fn menu<'a>(menus: &'a [MenuDescription], title: &str) -> &'a MenuDescription {
    menus.iter().find(|menu| menu.title == title).expect("the menu is on the bar")
}

fn under<'a>(menu: &'a MenuDescription, title: &str) -> &'a MenuDescription {
    match entry(menu, title) {
        Some(MenuEntry::Menu(under)) => under,
        _ => panic!("{title} opens a menu"),
    }
}

/// Whether a menu's item is greyed.
fn is_greyed(menu: &MenuDescription, title: &str) -> bool {
    matches!(entry(menu, title), Some(MenuEntry::Item(item)) if item.is_greyed)
}

#[test]
fn the_menu_bar_holds_only_what_the_user_chose_in_the_trackers_words() {
    let MenuBarDescription { menus } = UxWindow::default().menu_bar();
    let on_bar: Vec<&str> = menus.iter().map(|menu| menu.title.as_str()).collect();
    let expected = [
        MSG_WINDOW_MENU_APP,
        MSG_WINDOW_MENU_FILE,
        MSG_WINDOW_MENU_EDIT,
        MSG_WINDOW_MENU_WINDOW,
        MSG_WINDOW_MENU_HELP,
    ];
    assert_eq!(on_bar, expected);
    assert_eq!(titles(menu(&menus, MSG_WINDOW_MENU_APP)), [MSG_ABOUT_TITLE, PageName::QUIT]);
    let file = menu(&menus, MSG_WINDOW_MENU_FILE);
    assert_eq!(titles(file), [MSG_WINDOW_OPEN, PageName::SAVE, PageName::EXPORT]);
    let edit = [
        MSG_WINDOW_UNDO,
        MSG_WINDOW_REDO,
        MSG_WINDOW_CUT,
        MSG_WINDOW_COPY,
        MSG_WINDOW_PASTE,
        MSG_WINDOW_DELETE,
    ];
    assert_eq!(titles(menu(&menus, MSG_WINDOW_MENU_EDIT)), edit);
    assert!(menu(&menus, MSG_WINDOW_MENU_WINDOW).entries.is_empty(), "the system's own");
    assert_eq!(titles(menu(&menus, MSG_WINDOW_MENU_HELP)), [MSG_WINDOW_KEYS_LIST]);
    let export = under(file, PageName::EXPORT);
    let categories = [
        MSG_EXPORT_CATEGORIES[LIVE_SET_CATEGORY],
        MSG_MIDI_EXPORT_HEADING,
        MSG_EXPORT_CATEGORIES[WAV_CATEGORY],
    ];
    assert_eq!(titles(export), categories, "the tracker's categories but PDF, in its order");
    assert_eq!(titles(under(export, MSG_MIDI_EXPORT_HEADING)), MSG_MIDI_EXPORT_CHOICES);
}

#[test]
fn save_and_every_edit_item_are_greyed_while_the_window_holds_no_set() {
    let MenuBarDescription { menus } = UxWindow::default().menu_bar();
    let file = menu(&menus, MSG_WINDOW_MENU_FILE);
    assert!(is_greyed(file, PageName::SAVE));
    assert!(!is_greyed(file, MSG_WINDOW_OPEN));
    let edit = menu(&menus, MSG_WINDOW_MENU_EDIT);
    assert!(titles(edit).iter().all(|title| is_greyed(edit, title)));
}

#[test]
fn cut_copy_paste_and_delete_are_the_systems_and_none_is_taken_while_no_set_is_held() {
    let edit = UserAction::all().filter(|action| action.menu() == Some(MenuPlace::Edit));
    let system: Vec<ActionId> =
        edit.map(|action| action.id).filter(|id| SystemItem::of(*id).is_some()).collect();
    assert_eq!(system, [ActionId::Cut, ActionId::Copy, ActionId::Paste, ActionId::Delete]);
    for (name, mut window) in every_window() {
        assert!(window.description().system_items_taken.is_empty(), "{name}");
    }
}
