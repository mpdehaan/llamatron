// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Walks of the table of actions, its bars and its menu tree, over the window on every page of the tests' set.

use std::collections::HashSet;

use llamatron_strings::named;
use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{
    PageName, MSG_EXPORT_CATEGORIES, MSG_MIDI_EXPORT_CHOICES, MSG_NEW_SET_BUTTON,
};
use llamatron_strings::text::window::{
    ActionTitle, MSG_WINDOW_MENU_APP, MSG_WINDOW_MENU_EDIT, MSG_WINDOW_MENU_FILE,
    MSG_WINDOW_MENU_HELP, MSG_WINDOW_MENU_WINDOW, MSG_WINDOW_NOT_BUILT, MSG_WINDOW_PIANO_ROLL,
    MSG_WINDOW_STEPS,
};

use crate::actions::bars::{
    bar_actions, ALL_BARS, LISTEN_BUTTONS, SET_PAGE_BUTTONS, TOP_BAR_WIZARD,
};
use crate::actions::menus::{exports, UiMenu, UiMenuEntry, UiSystemItem, MENU_BAR};
use crate::actions::{
    action_for, find, standing, taking_keys, UiActionId, UiActionOwner, UiActionStanding,
    UiUserAction,
};
use crate::description::legend::UiKeyLegend;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::keys::constants::{C, DOWN, ENTER, F1};
use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::live_pages::every_page_window;
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::arrange_clipboard::UiEdit;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::{UiChosenAction, UiClickCount, UiKeyRegion, UiRegionClick, UiUserInput};
use crate::window::UiWindow;

/// The tracker's export categories the File menu's Export lists by their own words, by their place in its list.
const LIVE_SET_CATEGORY: usize = 0;
const WAV_CATEGORY: usize = 2;

/// The window on every page of the tests' set, then again with something playing and with the keys list open over it.
fn every_window() -> impl Iterator<Item = (String, UiWindow)> {
    let pages = every_page_window().into_iter().zip(every_page_window()).zip(every_page_window());
    pages.flat_map(|(((name, window), (_, mut playing)), (_, mut listing))| {
        playing.play();
        if let Some(keys_list) = action_for(&listing, F1) {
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
        for chord in taking_keys(&window).flat_map(|action| action.keys) {
            assert!(taken.insert(chord.name), "{name}: two actions take {}", chord.name);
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
        owners.retain(|owner| owner.is_page());
        assert!(owners.len() <= 1, "{owners:?}");
    }
}

/// The legend shows the page's own keys wherever the keys are: in the sidebar's list it is the page's as on the page.
#[test]
fn the_legend_shows_the_pages_keys_while_the_keys_are_in_the_sidebar() {
    let mut window = test_window();
    let on_page = UiKeyLegend::of(&window).keys;
    assert!(!on_page.is_empty(), "Arrange has keys of its own");
    window.perform(UiUserInput::Region(UiRegionClick { region: UiKeyRegion::List }));
    assert_eq!(
        UiKeyLegend::of(&window).keys,
        on_page,
        "the sidebar's keys leave the page's legend as it is"
    );
}

#[test]
fn the_legend_shows_the_pages_own_keys_and_the_edits_that_act_on_it_never_another_of_the_windows_own_nor_a_listed_one(
) {
    let edits: Vec<&str> =
        UiEdit::ALL.iter().filter_map(|edit| Some(find(edit.action())?.1.title)).collect();
    let windows_own: Vec<&str> =
        UiActionOwner::Window.actions().iter().map(|action| action.title).collect();
    let listed: Vec<&str> =
        listed().into_iter().filter_map(find).map(|(_, action)| action.title).collect();
    let mut is_any_shown = false;
    for (name, window) in every_window() {
        for key in UiKeyLegend::of(&window).keys {
            is_any_shown = true;
            let title = key.title.as_str();
            let is_edit = UiEdit::ALL.iter().any(|edit| {
                window.edit_acts_on_page(*edit)
                    && find(edit.action()).is_some_and(|(_, action)| action.title == title)
            });
            if is_edit {
                continue;
            }
            assert!(!edits.contains(&title), "{name}: {title} where it acts on nothing");
            assert!(
                !windows_own.contains(&title),
                "{name}: the window's own {title} in the legend"
            );
            assert!(!listed.contains(&title), "{name}: {title} has a button or menu item");
        }
    }
    assert!(is_any_shown, "some page has keys of its own");
}

/// On Arrange the legend shows Cut, Copy and Delete on a scene's header, and Paste too once something is copied, the
/// Edit menu's own titles; on its corner, none of them.
#[test]
fn arranges_legend_shows_the_edit_menus_cut_copy_paste_and_delete_where_they_act() {
    let edit_titles = |reader: &UiDescriptionReader| -> Vec<String> {
        let window_legend = reader.legend().map(|legend| legend.keys.clone()).unwrap_or_default();
        let titles = [ActionTitle::CUT, ActionTitle::COPY, ActionTitle::PASTE, ActionTitle::DELETE];
        let shown = window_legend.into_iter().map(|key| key.title);
        shown.filter(|title| titles.contains(&title.as_str())).collect()
    };
    let mut reader = on_arranges(TEST_SCENE);
    assert_eq!(edit_titles(&reader), [ActionTitle::CUT, ActionTitle::COPY, ActionTitle::DELETE]);
    reader.press(C);
    assert_eq!(
        edit_titles(&reader),
        [ActionTitle::CUT, ActionTitle::COPY, ActionTitle::PASTE, ActionTitle::DELETE]
    );
    assert!(reader.click_place(&UiCursorPlace::Corner, UiClickCount::Single));
    assert!(edit_titles(&reader).is_empty(), "nothing on the corner to edit");
}

/// The titles of the keys list's rows, opened with `F1` over what the reader shows; none where it does not open.
fn keys_listed(reader: &mut UiDescriptionReader) -> Vec<String> {
    reader.press(F1);
    let Some(UiSubwindowDescription::Open { look, .. }) = reader.subwindow() else {
        return Vec::new();
    };
    let UiPageDescription::List(list) = look.as_ref() else {
        return Vec::new();
    };
    list.rows.iter().filter_map(|row| row.cells.last()).map(|cell| cell.text.clone()).collect()
}

/// Arrange, the cursor put on a named header by a click.
fn on_arranges(header: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(header, UiClickCount::Single), "{header} is on Arrange");
    reader
}

#[test]
fn the_keys_list_names_exactly_the_actions_with_keys_that_apply_where_the_cursor_is() {
    let on_track = keys_listed(&mut on_arranges(TEST_TRACK));
    // The page's own keys first, then those that act everywhere.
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
        ActionTitle::DELETE,
        ActionTitle::PLAY,
        ActionTitle::SILENCE,
        ActionTitle::MODE,
    ];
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
        ("Scales", vec![UiActionId::Add, UiActionId::Sort]),
        ("Patterns", vec![UiActionId::Add, UiActionId::Group, UiActionId::Sort]),
        ("Grooves", vec![UiActionId::Add, UiActionId::Sort]),
        ("Mixers", vec![]),
        ("Generators", vec![UiActionId::Add, UiActionId::Sort]),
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

/// The Patterns mode's foot holds one button for Group and Ungroup: Group on the list of every pattern, Ungroup where
/// the list shows one group, so that the keys, Help and the button agree.
#[test]
fn the_foots_group_button_is_ungroup_where_a_group_is_shown_and_group_elsewhere() {
    let mut reader = UiDescriptionReader::new();
    let foot = |reader: &UiDescriptionReader| -> Vec<UiActionId> {
        let buttons = reader.sidebar().map(|sidebar| sidebar.buttons.clone()).unwrap_or_default();
        buttons.iter().map(|button| button.action).collect()
    };
    let group = "chords";
    assert!(reader.click_mode("Patterns"));
    assert_eq!(foot(&reader), [UiActionId::Add, UiActionId::Group, UiActionId::Sort]);
    assert!(reader.click_group());
    assert!(reader.click_subwindow_row(group));
    assert_eq!(foot(&reader), [UiActionId::Add, UiActionId::Ungroup, UiActionId::Sort]);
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
    reader.press(ENTER);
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
fn a_patterns_page_shows_the_switch_between_its_two_views_and_no_other_page_does() {
    let mut reader = UiDescriptionReader::new();
    let switch =
        |reader: &UiDescriptionReader| reader.details().and_then(|page| page.view_switch.clone());
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
    assert!(switch(&reader).is_none());
    reader.press(DOWN);
    reader.press(ENTER);
    let view = |reader: &UiDescriptionReader| switch(reader).map(|switch| switch.view);
    assert_eq!(view(&reader).as_deref(), Some(MSG_WINDOW_PIANO_ROLL));
    let button = switch(&reader).map(|switch| (switch.button.action, switch.button.standing));
    assert_eq!(button, Some((UiActionId::StepsOrPianoRoll, UiActionStanding::Applies)));
    let roll = reader.details_text();
    reader.send(UiUserInput::Action(UiChosenAction { action: UiActionId::StepsOrPianoRoll }));
    assert_eq!(view(&reader).as_deref(), Some(MSG_WINDOW_STEPS));
    assert_ne!(reader.details_text(), roll);
}

/// A pattern's steps open with the sections the text UI opens at the start; ENTER on a closed one's heading opens it and
/// again closes it, the page keeping what is open while it stays open.
#[test]
fn enter_on_a_section_of_a_patterns_steps_opens_and_closes_it() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
    reader.press(DOWN);
    reader.press(ENTER);
    reader.send(UiUserInput::Action(UiChosenAction { action: UiActionId::StepsOrPianoRoll }));
    let is_open = |reader: &UiDescriptionReader, title: &str| {
        let sections = reader.details().map(|page| page.sections.clone()).unwrap_or_default();
        sections.iter().find(|section| section.title == title).map(|section| section.is_open)
    };
    let (opened, closed) = ("Basics", "Chord");
    assert_eq!(is_open(&reader, opened), Some(true));
    assert_eq!(is_open(&reader, closed), Some(false));
    assert!(reader.click(closed, UiClickCount::Single));
    reader.press(ENTER);
    assert_eq!(is_open(&reader, closed), Some(true));
    reader.press(ENTER);
    assert_eq!(is_open(&reader, closed), Some(false));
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
        UiMenuEntry::Item(id, _) => title(*id),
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
