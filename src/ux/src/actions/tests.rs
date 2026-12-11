// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Walks of the table of actions, its bars and its menu tree, over every sample the window opens on.

use std::collections::HashSet;

use llamatron_strings::named;
use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{
    PageName, MSG_EXPORT_CATEGORIES, MSG_MIDI_EXPORT_CHOICES, MSG_MIDI_EXPORT_HEADING,
};
use llamatron_strings::text::window::{
    ActionTitle, MSG_WINDOW_MENU_APP, MSG_WINDOW_MENU_EDIT, MSG_WINDOW_MENU_FILE,
    MSG_WINDOW_MENU_HELP, MSG_WINDOW_MENU_WINDOW, MSG_WINDOW_NOT_BUILT,
};

use crate::actions::bars::{PAGE_BARS, SIDEBAR_FOOT, TOP_BAR};
use crate::actions::menus::{Menu, MenuEntry, SystemItem, MENU_BAR};
use crate::actions::{
    action_for, find, standing, taking_keys, ActionId, ActionOwner, ActionStanding, UserAction,
};
use crate::description::page::PageDescription;
use crate::description::subwindow::SubwindowDescription;
use crate::keys::constants::{ENTER, F1};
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

/// Every action a bar or the menu tree lists, as many times as it lists it.
fn listed() -> Vec<ActionId> {
    let bars = [TOP_BAR, SIDEBAR_FOOT].into_iter().chain(PAGE_BARS);
    let mut listed: Vec<ActionId> =
        bars.flat_map(|bar| bar.iter().copied().flatten().copied()).collect();
    listed.extend(MENU_BAR.iter().flat_map(menu_actions));
    listed
}

/// The actions a menu and the menus under it list, the system's items by their actions.
fn menu_actions(menu: &Menu) -> Vec<ActionId> {
    let entries = menu.entries.iter().flat_map(|entry| match entry {
        MenuEntry::Item(action, _) => vec![*action],
        MenuEntry::Under(under) => menu_actions(under),
        MenuEntry::System(item) => vec![item.action()],
    });
    entries.collect()
}

#[test]
fn every_action_a_bar_or_menu_lists_is_in_the_table_once_and_every_other_has_a_key() {
    let listed = listed();
    for id in &listed {
        assert!(find(*id).is_some(), "{id:?} is listed but in no owner's table");
        assert_eq!(listed.iter().filter(|other| *other == id).count(), 1, "{id:?} is listed twice");
    }
    for action in UserAction::all() {
        let is_listed = listed.contains(&action.id);
        assert!(is_listed || !action.keys.is_empty(), "{:?} cannot be reached", action.id);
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
        for chord in taking_keys(&window).flat_map(|action| action.keys) {
            assert!(taken.insert(chord.name), "{name}: two actions take {}", chord.name);
        }
    }
}

#[test]
fn a_bar_never_shows_the_actions_of_two_pages() {
    let bars = [TOP_BAR, SIDEBAR_FOOT].into_iter().chain(PAGE_BARS);
    for bar in bars {
        let mut owners: Vec<ActionOwner> = bar
            .iter()
            .copied()
            .flatten()
            .filter_map(|id| find(*id))
            .map(|(owner, _)| owner)
            .collect();
        owners.dedup();
        owners.retain(|owner| *owner != ActionOwner::Window);
        assert!(owners.len() <= 1, "{owners:?}");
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
        ActionTitle::OPEN,
        ActionTitle::KEYS_LIST,
        ActionTitle::PLAY,
        ActionTitle::SILENCE,
        ActionTitle::INSERT_TRACK,
        ActionTitle::FRACTURE,
    ];
    assert_eq!(on_track, expected);
    let on_scene = keys_listed(&mut on_arranges(SAMPLE_SCENE));
    assert!(on_scene.contains(&ActionTitle::INSERT_SCENE.to_string()));
    assert!(!on_scene.contains(&ActionTitle::INSERT_TRACK.to_string()));
}

#[test]
fn i_on_a_tracks_heading_and_b_on_an_empty_cell_are_keys_with_no_button() {
    let empty_cell = "lead";
    let mut on_empty = DescriptionReader::new();
    assert!(on_empty.click_cell(empty_cell, SAMPLE_SCENE, ClickCount::Single));
    assert_eq!(page_button(&on_empty, ActionId::BlankPattern), None);
    let titles = keys_listed(&mut on_empty);
    assert!(titles.contains(&ActionTitle::BLANK_PATTERN.to_string()), "{titles:?}");
    assert_eq!(page_button(&on_arranges(SAMPLE_TRACK), ActionId::InsertTrack), None);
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
fn each_sidebar_mode_shows_its_own_buttons_at_its_foot_new_first() {
    let expected = [
        ("Set", vec![ActionId::NewSet, ActionId::SaveAs, ActionId::LoadMidi, ActionId::SongWizard]),
        ("Song", vec![ActionId::New, ActionId::Load, ActionId::Sort]),
        ("Scales", vec![ActionId::New, ActionId::Sort]),
        ("Patterns", vec![ActionId::New, ActionId::Group, ActionId::Ungroup, ActionId::Sort]),
        ("Grooves", vec![ActionId::New]),
        ("Mixers", vec![]),
        ("Generators", vec![ActionId::New, ActionId::Sort]),
        ("Draws", vec![]),
    ];
    let mut reader = DescriptionReader::new();
    for (mode, buttons) in expected {
        assert!(reader.click_mode(mode));
        let foot = reader.sidebar().map(|sidebar| sidebar.buttons.clone()).unwrap_or_default();
        let actions: Vec<ActionId> = foot.iter().map(|button| button.action).collect();
        assert_eq!(actions, buttons, "{mode}");
    }
}

#[test]
fn an_action_not_built_says_so_in_the_info_bar_when_done_and_a_songs_double_click_loads_it() {
    let (songs, song) = ("Song", "duck_blur");
    let mut reader = DescriptionReader::new();
    assert!(reader.click_mode(songs));
    assert!(reader.click(song, ClickCount::Double));
    let told = reader.info_bar().map(|bar| bar.text.clone()).unwrap_or_default();
    assert_eq!(told, named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, ActionTitle::LOAD.into())]));
    assert!(
        matches!(reader.page(), Some(PageDescription::Arrange(_))),
        "a double-click loads, never opens"
    );
    reader.press(ENTER);
    assert!(reader.details().is_some_and(|details| details.stripe.caption.contains(song)));
}

#[test]
fn a_button_whose_action_is_not_built_says_so_under_the_pointer_and_every_other_does_something() {
    let not_built = |action: &UserAction| {
        action.hint().ends_with(&named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, "".into())]))
    };
    for action in UserAction::all() {
        assert_eq!(not_built(action), action.does.is_none(), "{:?}", action.id);
    }
    let fracture = find(ActionId::Fracture).expect("Fracture is in the table").1;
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
}

/// The titles of a menu's entries, in order: an item's its action's, a system item's its action's.
fn titles(menu: &Menu) -> Vec<&'static str> {
    let title = |id: ActionId| find(id).map_or("", |(_, action)| action.title);
    let entries = menu.entries.iter().map(|entry| match entry {
        MenuEntry::Item(id, _) => title(*id),
        MenuEntry::Under(under) => under.title,
        MenuEntry::System(item) => title(item.action()),
    });
    entries.collect()
}

/// A menu under another, by its title.
fn under(menu: &Menu, title: &str) -> &'static Menu {
    let found = menu.entries.iter().find_map(|entry| match entry {
        MenuEntry::Under(under) if under.title == title => Some(*under),
        _ => None,
    });
    found.expect("the menu opens one of that title")
}

#[test]
fn the_menu_bar_holds_only_what_the_user_chose_in_the_trackers_words() {
    let on_bar: Vec<&str> = MENU_BAR.iter().map(|menu| menu.title).collect();
    let expected = [
        MSG_WINDOW_MENU_APP,
        MSG_WINDOW_MENU_FILE,
        MSG_WINDOW_MENU_EDIT,
        MSG_WINDOW_MENU_WINDOW,
        MSG_WINDOW_MENU_HELP,
    ];
    assert_eq!(on_bar, expected);
    let [app, file, edit, window, help] = &MENU_BAR;
    assert_eq!(titles(app), [MSG_ABOUT_TITLE, PageName::QUIT]);
    assert_eq!(titles(file), [ActionTitle::OPEN, PageName::SAVE, PageName::EXPORT]);
    let edits = [
        ActionTitle::UNDO,
        ActionTitle::REDO,
        ActionTitle::CUT,
        ActionTitle::COPY,
        ActionTitle::PASTE,
        ActionTitle::DELETE,
    ];
    assert_eq!(titles(edit), edits);
    assert!(window.entries.is_empty(), "the system's own");
    assert_eq!(titles(help), [ActionTitle::KEYS_LIST]);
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
    let window = UxWindow::default();
    assert_eq!(standing(&window, ActionId::Save), ActionStanding::Greyed);
    assert_eq!(standing(&window, ActionId::Open), ActionStanding::Applies);
    let [_, _, edit, _, _] = &MENU_BAR;
    assert!(menu_actions(edit).iter().all(|id| standing(&window, *id) == ActionStanding::Greyed));
}

#[test]
fn cut_copy_paste_and_delete_are_the_systems_and_none_is_taken_while_no_set_is_held() {
    let [_, _, edit, _, _] = &MENU_BAR;
    let system = [SystemItem::Cut, SystemItem::Copy, SystemItem::Paste, SystemItem::Delete];
    assert_eq!(edit.system_items(), system);
    for (name, mut window) in every_window() {
        assert!(window.description().system_items_taken.is_empty(), "{name}");
    }
}
