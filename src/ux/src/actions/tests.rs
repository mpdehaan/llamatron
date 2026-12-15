// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Walks of the table of actions, its bars and its menu tree, over the window on every page of the tests' set.

use std::collections::HashSet;

use llamatron_session::input::key::Key;
use llamatron_strings::named;
use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{
    PageName, MSG_EXPORT_CATEGORIES, MSG_MIDI_EXPORT_CHOICES, MSG_NEW_SET_BUTTON,
};
use llamatron_strings::text::window::{
    ActionTitle, MSG_WINDOW_KEYS_EDIT, MSG_WINDOW_KEYS_OPEN, MSG_WINDOW_MENU_APP,
    MSG_WINDOW_MENU_EDIT, MSG_WINDOW_MENU_FILE, MSG_WINDOW_MENU_HELP, MSG_WINDOW_MENU_WINDOW,
    MSG_WINDOW_NOT_BUILT,
};

use crate::actions::bars::{
    bar_actions, ALL_BARS, LISTEN_BUTTONS, SET_PAGE_BUTTONS, TOP_BAR_WIZARD,
};
use crate::actions::menus::{exports, UiMenu, UiMenuEntry, UiSystemItem, MENU_BAR};
use crate::actions::{
    action_for, find, screens_keys, standing, taking_keys, UiActionId, UiActionOwner,
    UiActionScope, UiActionStanding, UiUserAction,
};
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::subwindows::keys_list::{keys_list, CELLS_A_KEY, KEY_COLUMNS};
use crate::testing::constants::{MATRIX_TRACK, TEST_SCENE, TEST_TRACK};
use crate::testing::live_pages::every_page_window;
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::arrange_clipboard::UiEdit;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::glass::UiGlassColor;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use crate::window::UiWindow;

/// The tracker's export categories the File menu's Export lists by their own words, by their place in its list.
const LIVE_SET_CATEGORY: usize = 0;
const WAV_CATEGORY: usize = 2;

/// The window on every page of the tests' set, then again with something playing and with the keys list open over it.
fn every_window() -> impl Iterator<Item = (String, UiWindow)> {
    let pages = every_page_window().into_iter().zip(every_page_window()).zip(every_page_window());
    pages.flat_map(|(((name, window), (_, mut playing)), (_, mut listing))| {
        playing.play();
        if let Some(keys_list) = action_for(&listing, Key::F1) {
            keys_list.perform(&mut listing, None);
        }
        [
            (format!("{name}, playing"), playing),
            (format!("{name}, keys list open"), listing),
            (name, window),
        ]
    })
}

/// Every action a bar, the menu tree or the Export dialog lists, as many times as it lists it.
fn listed() -> Vec<UiActionId> {
    let menus = MENU_BAR.iter().flat_map(UiMenu::actions);
    bar_actions().chain(menus).chain(exports()).collect()
}

/// Every action a bar or a menu lists is in the table, and listed once among the bars and once among the menus (the
/// keys list is both the top bar's Keys button and the Help menu's item, the user, 1269); the Listen and Stop under a
/// page repeat the top bar's on purpose, so that a person finds them (the user, 2026-12-13), as the Save under the set's
/// page's Set tab does (the user, 2026-12-14).
#[test]
fn every_action_a_bar_or_menu_lists_is_in_the_table_once_and_every_other_has_a_key() {
    let listed = listed();
    let bars: Vec<UiActionId> = ALL_BARS
        .into_iter()
        .filter(|bar| *bar != LISTEN_BUTTONS && *bar != SET_PAGE_BUTTONS)
        .flat_map(|bar| bar.iter().copied().flatten().copied())
        .collect();
    let menus: Vec<UiActionId> = MENU_BAR.iter().flat_map(UiMenu::actions).collect();
    for id in &listed {
        assert!(find(*id).is_some(), "{id:?} is listed but in no owner's table");
        for kind in [&bars, &menus] {
            let count = kind.iter().filter(|other| *other == id).count();
            assert!(count <= 1, "{id:?} is listed twice");
        }
    }
    for action in UiUserAction::all() {
        let is_listed = listed.contains(&action.id);
        assert!(is_listed || !action.keys.is_empty(), "{:?} cannot be reached", action.id);
    }
}

#[test]
fn no_two_actions_share_a_name_and_every_one_has_a_title() {
    let mut names = Vec::new();
    for action in UiUserAction::all() {
        assert!(!names.contains(&action.id), "{:?} is in the table twice", action.id);
        names.push(action.id);
        assert!(!action.title.is_empty(), "{:?} has no title", action.id);
    }
}

#[test]
fn no_two_actions_that_a_key_reaches_at_once_share_the_key() {
    for (name, window) in every_window() {
        let mut taken = HashSet::new();
        for key in taking_keys(&window).flat_map(|action| action.keys) {
            assert!(taken.insert(*key), "{name}: two actions take {key:?}");
        }
    }
}

#[test]
fn a_bar_never_shows_the_actions_of_two_pages() {
    for bar in ALL_BARS {
        let mut owners: Vec<UiActionOwner> = bar
            .iter()
            .copied()
            .flatten()
            .filter_map(|id| find(*id))
            .map(|(owner, _)| owner)
            .collect();
        owners.dedup();
        let is_page = |owner: &UiActionOwner| {
            !matches!(
                owner,
                UiActionOwner::Window
                    | UiActionOwner::Sidebar
                    | UiActionOwner::Modes
                    | UiActionOwner::Lists
            )
        };
        owners.retain(is_page);
        assert!(owners.len() <= 1, "{owners:?}");
    }
}

/// F1's keys list lists every key that acts where the person is, each once and in its column, on every page, with
/// something playing and with the keys list itself open: the window's own under GLOBAL, the page's under THIS SCREEN
/// with ESC, Space and ENTER for what they do there, THIS SCREEN's keys split evenly between its two columns.
#[test]
fn the_keys_list_lists_every_key_once_in_its_column() {
    let mut is_esc_listed = false;
    for (name, window) in every_window() {
        let list = keys_list(&window);
        let enter = Key::Enter.shown().unwrap_or_default();
        let enters =
            list.rows.iter().flat_map(|row| &row.cells).filter(|cell| cell.text == enter).count();
        assert!(enters <= 1, "{name}: ENTER is listed {enters} times");
        let [global, first, second] = listed_titles(&list);
        let screen: Vec<&String> = first.iter().chain(&second).collect();
        for action in
            screens_keys(&window).into_iter().filter(|action| action.shown_keys().is_some())
        {
            let is_acting = taking_keys(&window).any(|acting| acting.id == action.id);
            if action.keys.contains(&Key::Enter) && !is_acting {
                // ENTER is listed once, as what it does where the cursor is (1508 A).
                continue;
            }
            let title = action.title.to_string();
            let is_windows = UiActionOwner::Window.actions().iter().any(|own| own.id == action.id);
            let is_screens_key =
                action.keys.iter().any(|key| [Key::Escape, Key::Space, Key::Enter].contains(key));
            let column = if is_windows && !is_screens_key { &global } else { &first };
            let is_listed =
                column.contains(&title) || (column == &first && second.contains(&title));
            assert!(is_listed, "{name}: {title} is not in its column of the keys list");
            is_esc_listed |= action.keys.contains(&Key::Escape) && screen.contains(&&title);
        }
        let mut titles: Vec<&String> = global.iter().chain(screen.iter().copied()).collect();
        let count = titles.len();
        titles.sort();
        titles.dedup();
        assert_eq!(titles.len(), count, "{name}: a key is in the keys list twice");
        assert!(first.len() - second.len() <= 1, "{name}: THIS SCREEN's columns are uneven");
        let is_enter_listed = screen.iter().any(|title| {
            [MSG_WINDOW_KEYS_OPEN, MSG_WINDOW_KEYS_EDIT].contains(&title.as_str())
                || screens_keys(&window).iter().any(|action| {
                    action.keys.contains(&Key::Enter) && action.title == title.as_str()
                })
        });
        if window.key_scope() == UiActionScope::Page {
            assert!(is_enter_listed, "{name}: ENTER is not listed");
        }
    }
    assert!(is_esc_listed, "ESC is listed for what it does on a screen");
}

/// The top bar's paint roller lights every glass in the next color: green, electric blue, red, white, then green.
#[test]
fn the_paint_roller_steps_the_glass_through_green_blue_red_and_white() {
    let mut window = test_window();
    let color = |window: &mut UiWindow| window.description().top_bar.map(|bar| bar.glass_color);
    assert_eq!(color(&mut window), Some(UiGlassColor::Green));
    for expected in
        [UiGlassColor::Blue, UiGlassColor::Red, UiGlassColor::White, UiGlassColor::Green]
    {
        window.perform(UiUserInput::Action(UiChosenAction { action: UiActionId::GlassColor }));
        assert_eq!(color(&mut window), Some(expected));
    }
}

/// Control or Command with + makes the glass's type a size larger and with - a size smaller, as the top bar describes
/// it, stopping at the largest and the smallest; the keys list lists both.
#[test]
fn larger_type_and_smaller_type_step_the_glass_type_size_and_stop_at_its_ends() {
    let mut reader = UiDescriptionReader::new();
    let size = |reader: &UiDescriptionReader| {
        reader.top_bar().map(|bar| bar.type_size_percent).unwrap_or_default()
    };
    let first = size(&reader);
    let steps_past_an_end = 20;
    let larger = [Key::Control('+'), Key::Command('+')];
    let smaller = [Key::Control('-'), Key::Command('-')];
    for (key, other) in larger.into_iter().zip(smaller) {
        reader.press(key);
        assert!(size(&reader) > first, "{key:?} makes the type larger than {first}");
        reader.press(other);
        assert_eq!(size(&reader), first, "{other:?} makes it a size smaller again");
    }
    let mut ends = Vec::new();
    for key in [Key::Control('+'), Key::Control('-')] {
        for _ in 0..steps_past_an_end {
            reader.press(key);
        }
        let end = size(&reader);
        reader.press(key);
        assert_eq!(size(&reader), end, "{key:?} stops at the end");
        ends.push(end);
    }
    assert!(ends[0] > first && ends[1] < first, "the ends lie either side of {first}: {ends:?}");
    let listed = keys_listed(&mut reader);
    for title in [ActionTitle::LARGER_TYPE, ActionTitle::SMALLER_TYPE] {
        assert!(listed.contains(&title.to_string()), "the keys list lists {title}");
    }
}

/// On a scene's header F1's keys list lists the Edit menu's Cut, Copy, Paste and Delete, Arrange's own keys though they
/// act only on a track, such as Mute and Solo, and ENTER, which opens what the cursor is on: every key of the screen
/// (the user, 2026-12-14).
#[test]
fn arranges_keys_list_lists_every_key_of_arrange_on_a_scene() {
    let edit_titles = |reader: &mut UiDescriptionReader| -> Vec<String> {
        let titles = [ActionTitle::CUT, ActionTitle::COPY, ActionTitle::PASTE, ActionTitle::DELETE];
        let listed = keys_listed(reader);
        reader.press(Key::F1);
        listed.into_iter().filter(|title| titles.contains(&title.as_str())).collect()
    };
    let mut edit = [ActionTitle::CUT, ActionTitle::COPY, ActionTitle::PASTE, ActionTitle::DELETE];
    edit.sort_unstable();
    let mut reader = on_arranges(TEST_SCENE);
    let mut on_scene = edit_titles(&mut reader);
    on_scene.sort();
    assert_eq!(on_scene, edit);
    let listed = keys_listed(&mut reader);
    for title in [ActionTitle::MUTE, ActionTitle::SOLO, MSG_WINDOW_KEYS_OPEN] {
        assert!(
            listed.iter().any(|each| each == title),
            "Arrange's scene header lists {title}: {listed:?}"
        );
    }
}

/// The titles of the keys list's columns, GLOBAL's and THIS SCREEN's two, each a key's title its last cell.
fn listed_titles(list: &UiListDescription) -> [Vec<String>; KEY_COLUMNS] {
    std::array::from_fn(|column| {
        let last = (column + 1) * CELLS_A_KEY - 1;
        let cells = list.rows.iter().filter_map(|row| row.cells.get(last));
        cells.map(|cell| cell.text.clone()).filter(|text| !text.is_empty()).collect()
    })
}

/// The titles of the keys list's rows, opened with `F1` over what the reader shows; none where it does not open.
fn keys_listed(reader: &mut UiDescriptionReader) -> Vec<String> {
    reader.press(Key::F1);
    let Some(UiSubwindowDescription::Open { look, .. }) = reader.subwindow() else {
        return Vec::new();
    };
    let UiPageDescription::List(list) = look.as_ref() else {
        return Vec::new();
    };
    listed_titles(list).concat()
}

/// Arrange, the cursor put on a named header by a click.
fn on_arranges(header: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(header, UiClickCount::Single), "{header} is on Arrange");
    reader
}

/// On a track's header the keys list names exactly the keys of Arrange and the window: those that act there, and those
/// that act elsewhere on Arrange, such as Add pattern and Paste, greyed there; ENTER once, as Open.
#[test]
fn the_keys_list_names_exactly_the_keys_of_the_screen() {
    let on_track = keys_listed(&mut on_arranges(TEST_TRACK));
    let expected = [
        ActionTitle::INSERT_TRACK,
        ActionTitle::FRACTURE,
        ActionTitle::MUTE,
        ActionTitle::SOLO,
        ActionTitle::RENAME_TRACK,
        MSG_ABOUT_TITLE,
        ActionTitle::OPEN,
        PageName::SAVE,
        ActionTitle::HELP,
        ActionTitle::UNDO,
        ActionTitle::REDO,
        ActionTitle::CUT,
        ActionTitle::COPY,
        ActionTitle::PASTE,
        ActionTitle::DELETE,
        ActionTitle::ADD_PATTERN,
        ActionTitle::BLANK_PATTERN,
        MSG_WINDOW_KEYS_OPEN,
        ActionTitle::PLAY,
        ActionTitle::SILENCE,
        ActionTitle::MODE,
        ActionTitle::LARGER_TYPE,
        ActionTitle::SMALLER_TYPE,
    ];
    let (mut on_track, mut expected) = (on_track, expected.map(str::to_string).to_vec());
    on_track.sort();
    expected.sort();
    assert_eq!(on_track, expected);
    let on_scene = keys_listed(&mut on_arranges(TEST_SCENE));
    assert!(on_scene.contains(&ActionTitle::INSERT_SCENE.to_string()));
    assert!(!on_scene.contains(&ActionTitle::INSERT_TRACK.to_string()));
}

#[test]
fn b_on_an_empty_cell_is_a_key_the_keys_list_names() {
    let empty_cell = "lead";
    let mut on_empty = UiDescriptionReader::new();
    assert!(on_empty.click_cell(empty_cell, TEST_SCENE, UiClickCount::Single));
    let titles = keys_listed(&mut on_empty);
    assert!(titles.contains(&ActionTitle::BLANK_PATTERN.to_string()), "{titles:?}");
}

#[test]
fn each_sidebar_mode_shows_its_own_buttons_at_its_foot_add_first() {
    let expected = [
        ("Scales", vec![UiActionId::Add]),
        ("Patterns", vec![UiActionId::Add, UiActionId::Group]),
        ("Grooves", vec![UiActionId::Add]),
        ("Mixers", vec![]),
        ("Generators", vec![UiActionId::Add]),
        ("Draws", vec![]),
    ];
    let mut reader = UiDescriptionReader::new();
    for (mode, buttons) in expected {
        assert!(reader.click_mode(mode));
        let foot = reader.sidebar().map(|sidebar| sidebar.buttons.clone()).unwrap_or_default();
        let actions: Vec<UiActionId> = foot.iter().map(|button| button.action).collect();
        assert_eq!(actions, buttons, "{mode}");
    }
}

/// The Patterns mode's foot's button reads Group wherever the list shows patterns, a group of them or every one.
#[test]
fn the_foots_group_button_is_group_on_every_list_of_patterns() {
    let mut reader = UiDescriptionReader::new();
    let foot = |reader: &UiDescriptionReader| -> Vec<UiActionId> {
        let buttons = reader.sidebar().map(|sidebar| sidebar.buttons.clone()).unwrap_or_default();
        buttons.iter().map(|button| button.action).collect()
    };
    let group = "chords";
    assert!(reader.click_mode("Patterns"));
    assert_eq!(foot(&reader), [UiActionId::Add, UiActionId::Group]);
    assert!(reader.click_group());
    assert!(reader.click_subwindow_row(group));
    assert_eq!(foot(&reader), [UiActionId::Add, UiActionId::Group]);
}

#[test]
fn the_song_wizard_is_a_top_bar_button_in_every_mode_and_choosing_it_leaves_the_list_as_it_is() {
    let mut reader = UiDescriptionReader::new();
    let titles: Vec<String> = reader
        .sidebar()
        .map(|sidebar| sidebar.modes.iter().map(|mode| mode.title.clone()).collect())
        .unwrap_or_default();
    assert!(TOP_BAR_WIZARD.iter().any(|group| group.contains(&UiActionId::SongWizard)));
    for title in titles {
        assert!(reader.click_mode(&title));
        let sidebar = reader.sidebar().cloned().expect("the sidebar shows");
        reader.send(UiUserInput::Action(UiChosenAction { action: UiActionId::SongWizard }));
        let told = reader.status().map(|bar| bar.text.clone()).unwrap_or_default();
        let not_built =
            named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, ActionTitle::SONG_WIZARD.into())]);
        assert_eq!(told, not_built, "{title}");
        assert_eq!(reader.sidebar().map(|shown| &shown.list), Some(&sidebar.list), "{title}");
    }
}

#[test]
fn a_song_chosen_from_the_top_bars_songs_shows_arrange_on_it_closing_every_page_over_arrange() {
    let song = "duck_blur";
    let mut reader = UiDescriptionReader::new();
    let is_on_arrange =
        |reader: &UiDescriptionReader| matches!(reader.page(), Some(UiPageDescription::Arrange(_)));
    let songs = UiUserInput::Action(UiChosenAction { action: UiActionId::Songs });
    assert!(reader.click(TEST_TRACK, UiClickCount::Double));
    reader.send(songs.clone());
    assert!(reader.click_subwindow_row(song));
    assert!(is_on_arrange(&reader), "a click loads, never opens");
    assert!(reader.click(TEST_TRACK, UiClickCount::Double));
    reader.send(songs);
    reader.press(Key::Enter);
    assert!(is_on_arrange(&reader), "ENTER loads too");
    assert!(reader.status().is_none_or(|bar| !bar.is_refusal));
}

#[test]
fn a_button_whose_action_is_not_built_says_so_under_the_pointer_and_every_other_does_something() {
    let not_built = |action: &UiUserAction| {
        action.hint().ends_with(&named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, "".into())]))
    };
    for action in UiUserAction::all() {
        assert_eq!(not_built(action), action.does.is_none(), "{:?}", action.id);
    }
    let scene_view = find(UiActionId::SceneView).expect("Scene view is in the table").1;
    assert!(not_built(scene_view));
}

#[test]
fn a_click_on_a_sidebar_mode_shows_its_heading_and_its_own_list() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Grooves"));
    let sidebar = reader.sidebar().expect("the sidebar is described");
    assert!(sidebar.modes.iter().any(|mode| mode.is_chosen && mode.title == "Grooves"));
    assert!(sidebar.list.rows.iter().any(|row| row.name() == "swing 54"));
    assert!(sidebar.group.is_none());
}

/// The titles of a menu's entries, in order: an item's its action's, a system item's its action's.
fn titles(menu: &UiMenu) -> Vec<&'static str> {
    let title = |id: UiActionId| find(id).map_or("", |(_, action)| action.title);
    let entries = menu.entries.iter().map(|entry| match entry {
        UiMenuEntry::Item(id) => title(*id),
        UiMenuEntry::Under(under) => under.title,
        UiMenuEntry::System(item) => title(item.action()),
    });
    entries.collect()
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
    assert_eq!(titles(app), [PageName::QUIT], "About is Help's tab");
    let file_items = [MSG_NEW_SET_BUTTON, ActionTitle::OPEN, PageName::SAVE];
    assert_eq!(titles(file), file_items, "Export is the top bar's dialog");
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
    assert_eq!(titles(help), [ActionTitle::HELP]);
    let exported: Vec<&str> =
        exports().into_iter().filter_map(|id| Some(find(id)?.1.title)).collect();
    let live_set = MSG_EXPORT_CATEGORIES[LIVE_SET_CATEGORY];
    let wav = MSG_EXPORT_CATEGORIES[WAV_CATEGORY];
    let categories = [&[live_set], MSG_MIDI_EXPORT_CHOICES, &[wav]].concat();
    assert_eq!(exported, categories, "the tracker's categories but PDF, in its order, MIDI's four");
}

#[test]
fn save_undo_and_redo_apply_and_the_edits_act_on_what_arranges_cursor_is_on() {
    let window = test_window();
    assert_eq!(standing(&window, UiActionId::Save), UiActionStanding::Applies);
    assert_eq!(standing(&window, UiActionId::Open), UiActionStanding::Applies);
    let on_scene =
        [UiActionId::Undo, UiActionId::Redo, UiActionId::Cut, UiActionId::Copy, UiActionId::Delete];
    for id in on_scene {
        assert_eq!(standing(&window, id), UiActionStanding::Applies, "{id:?} on a scene");
    }
    assert_ne!(standing(&window, UiActionId::Paste), UiActionStanding::Applies, "nothing to paste");
}

/// The system's Edit items are taken only where their actions act: Copy and Delete on a list's item where the keys are
/// on one, and all four on what Arrange's cursor is on.
#[test]
fn cut_copy_paste_and_delete_are_the_systems_taken_only_where_they_act_on_an_item() {
    let [_, _, edit, _, _] = &MENU_BAR;
    let system = [UiSystemItem::Cut, UiSystemItem::Copy, UiSystemItem::Paste, UiSystemItem::Delete];
    assert_eq!(edit.system_items(), system);
    for (name, mut window) in every_window() {
        let taken = window.description().system_items_taken;
        let is_listed = |id: &UiActionId| match id {
            UiActionId::Copy => window.can_copy() || window.can_edit_on_page(UiEdit::Copy),
            UiActionId::Delete => window.can_delete() || window.can_edit_on_page(UiEdit::Delete),
            UiActionId::Cut => window.can_edit_on_page(UiEdit::Cut),
            UiActionId::Paste => window.can_edit_on_page(UiEdit::Paste),
            _ => false,
        };
        assert!(taken.iter().all(is_listed), "{name}: {taken:?}");
    }
}

/// ENTER is listed once, titled by what it does where the cursor is (1508 A): Open on a track's header, Add clip on an
/// empty cell, the lead track's in the first scene.
#[test]
fn enter_is_listed_once_as_what_it_does_where_the_cursor_is() {
    let enter_title = |reader: &mut UiDescriptionReader| {
        let listed = keys_listed(reader);
        reader.press(Key::F1);
        let opens = [MSG_WINDOW_KEYS_OPEN, ActionTitle::ADD_CLIP];
        listed.into_iter().filter(|title| opens.contains(&title.as_str())).collect::<Vec<String>>()
    };
    let mut reader = on_arranges(TEST_TRACK);
    assert_eq!(enter_title(&mut reader), [MSG_WINDOW_KEYS_OPEN]);
    let empty =
        UiCursorPlace::Clip { track: MATRIX_TRACK.to_string(), scene: TEST_SCENE.to_string() };
    assert!(reader.click_place(&empty, UiClickCount::Single), "the tests' set has an empty cell");
    assert_eq!(enter_title(&mut reader), [ActionTitle::ADD_CLIP]);
}
