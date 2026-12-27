// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Walks of the table of actions, its bars and its menu tree, over the window on every page of the tests' set.

use std::collections::HashSet;

use llamatron_exporters::constants::export_kinds::ExportKind;
use llamatron_model::commands::availability::{Availability, CommandScope};
use llamatron_model::commands::bars::{
    Bar, APPLY_BUTTONS, CONFIRM_BUTTONS, DIALOG_BUTTONS, EDIT_BUTTONS, ITEM_BUTTONS,
    LATENCY_BUTTONS, LISTEN_BUTTONS, MIDI_DEVICE_BUTTONS, NOTICE_BUTTONS, PLUGIN_BUTTONS,
    PROGRESS_BUTTONS, SET_PAGE_BUTTONS, SIDEBAR_FOOT, TOP_BAR_ORDER, TOP_BAR_WIZARD,
};
use llamatron_model::commands::command::Command;
use llamatron_model::commands::menus::{Menu, MenuEntry, SystemMenuItem, MENU_BAR};
use llamatron_model::objects::global::midi_marks::PATTERN_MARKS;
use llamatron_session::commands::dispatcher::KeyScope;
use llamatron_session::commands::keys::command_keys;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::named;
use llamatron_strings::text::about::MSG_ABOUT_TITLE;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{
    PageName, MSG_EXISTING_PATTERN_CHOICE, MSG_GROOVE_LABEL, MSG_NEW_SET_BUTTON,
};
use llamatron_strings::text::legends::{KeyName, LegendWord};
use llamatron_strings::text::messages::{MSG_NEW_GROUP_PROMPT, MSG_NEW_PATTERN_PROMPT};
use llamatron_strings::text::window::{
    ActionTitle, MSG_PROGRAM_NAME, MSG_WINDOW_ACTION_HINT, MSG_WINDOW_GRID_TAB,
    MSG_WINDOW_KEYS_EDIT, MSG_WINDOW_KEYS_JOINED, MSG_WINDOW_KEYS_OPEN, MSG_WINDOW_KIT_TAB,
    MSG_WINDOW_MENU_EDIT, MSG_WINDOW_MENU_FILE, MSG_WINDOW_MENU_HELP, MSG_WINDOW_MENU_WINDOW,
    MSG_WINDOW_NOT_BUILT, MSG_WINDOW_ROLL_TAB,
};

use crate::actions::{hint, is_built, perform, shown_keys, title};
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::subwindows::keys_list::{keys_list, CELLS_A_KEY, COLUMNS_A_HEADING, KEY_COLUMNS};
use crate::testing::constants::{
    ADD_KEY, COPY_ITEM_KEY, COPY_KEY, GROOVES_MODE_KEY, JUMP_KEY, KIT_TRACK, MATRIX_TRACK,
    MOVE_KEY, TEST_SCENE, TEST_TRACK,
};
use crate::testing::live_pages::every_page_window;
use crate::testing::{test_window, UiDescriptionReader};
use crate::window::arrange_clipboard::UiEdit;
use crate::window::glass::UiGlassColor;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use crate::window::UiWindow;

/// The keys that rename what a page shows and that open the set's page.
const RENAME_KEY: Key = Key::Character('n');
const SETTINGS_KEY: Key = Key::Control('f');

/// The window on every page of the tests' set, then again with something playing and with the keys list open over it.
fn every_window() -> impl Iterator<Item = (String, UiWindow)> {
    let pages = every_page_window().into_iter().zip(every_page_window()).zip(every_page_window());
    pages.flat_map(|(((name, window), (_, mut playing)), (_, mut listing))| {
        perform(&mut playing, Command::Play, None);
        if let Some(keys_list) = listing.dispatcher().command_for(Key::F1) {
            perform(&mut listing, keys_list, None);
        }
        [
            (format!("{name}, playing"), playing),
            (format!("{name}, keys list open"), listing),
            (name, window),
        ]
    })
}

/// Every bar of buttons.
fn all_bars() -> impl Iterator<Item = Bar> {
    let others = [
        SIDEBAR_FOOT,
        DIALOG_BUTTONS,
        SET_PAGE_BUTTONS,
        CONFIRM_BUTTONS,
        LISTEN_BUTTONS,
        PLUGIN_BUTTONS,
        NOTICE_BUTTONS,
        PROGRESS_BUTTONS,
        ITEM_BUTTONS,
        APPLY_BUTTONS,
        EDIT_BUTTONS,
        MIDI_DEVICE_BUTTONS,
        LATENCY_BUTTONS,
    ];
    TOP_BAR_ORDER.into_iter().chain(others)
}

/// Every action a bar, the menu tree, the Export dialog or the pattern editor's marks list, as many times as it lists
/// it.
fn listed() -> Vec<Command> {
    let menus = MENU_BAR.iter().flat_map(Menu::commands);
    let exports = ExportKind::ALL.map(ExportKind::command);
    let marks = PATTERN_MARKS.iter().map(|mark| mark.command);
    all_bars().flat_map(Bar::commands).chain(menus).chain(exports).chain(marks).collect()
}

/// Every action a bar or a menu lists is in the table, and listed once among the bars and once among the menus (the
/// keys list is both the top bar's Keys button and the Help menu's item, the user, 1269); the Preview pattern, Listen
/// and Stop under a page repeat the top bar's on purpose, so that a person finds them (the user, 2026-12-13), as the Save under the set's
/// page's Set tab does (the user, 2026-12-14), and the Copy and Delete under an item's page the sidebar's foot's,
/// each acting on its own region's item (the user, 2026-12-18; 3439); Cancel is under an export's progress as in a
/// dialog that asks; and a dialog that can delete what it edits has the answers of every other dialog beside its Delete.
#[test]
fn every_action_a_bar_or_menu_lists_is_listed_once_and_every_other_has_a_key() {
    let listed = listed();
    let repeats = [LISTEN_BUTTONS, SET_PAGE_BUTTONS, ITEM_BUTTONS, PROGRESS_BUTTONS, EDIT_BUTTONS];
    let bars: Vec<Command> =
        all_bars().filter(|bar| !repeats.contains(bar)).flat_map(Bar::commands).collect();
    let menus: Vec<Command> = MENU_BAR.iter().flat_map(Menu::commands).collect();
    for id in &listed {
        for kind in [&bars, &menus] {
            let count = kind.iter().filter(|other| *other == id).count();
            assert!(count <= 1, "{id:?} is listed twice");
        }
    }
    for command in Command::in_key_order() {
        let is_listed = listed.contains(&command);
        let has_keys = !command_keys(command).keys.is_empty();
        assert!(is_listed || has_keys, "{command:?} cannot be reached");
    }
}

#[test]
fn no_two_actions_share_a_name_and_every_one_has_a_title() {
    let mut names = Vec::new();
    for command in Command::in_key_order() {
        assert!(!names.contains(&command), "{command:?} is in the table twice");
        names.push(command);
        assert!(!title(command).is_empty(), "{command:?} has no title");
    }
}

#[test]
fn no_two_actions_that_a_key_reaches_at_once_share_the_key() {
    for (name, window) in every_window() {
        let mut taken = HashSet::new();
        let dispatcher = window.dispatcher();
        let taking = dispatcher.taking_keys();
        for key in taking.into_iter().flat_map(|command| dispatcher.keys(command)) {
            assert!(taken.insert(*key), "{name}: two actions take {key:?}");
        }
    }
}

#[test]
fn a_bar_never_shows_the_actions_of_two_pages() {
    for bar in all_bars() {
        let mut scopes: Vec<CommandScope> = bar.commands().filter_map(Command::scope).collect();
        let is_page = |scope: &CommandScope| {
            !matches!(
                scope,
                CommandScope::Everywhere
                    | CommandScope::SidebarList
                    | CommandScope::SidebarModes
                    | CommandScope::Lists
                    | CommandScope::Items
            )
        };
        scopes.retain(is_page);
        assert!(scopes.iter().all(|scope| Some(scope) == scopes.first()), "{scopes:?}");
    }
}

/// F1's keys list lists every key that acts where the person is, each once and in its column, on every page, with
/// something playing and with the keys list itself open: the window's own under GLOBAL, the page's under THIS SCREEN
/// with ESC, Space and ENTER for what they do there, GLOBAL's keys and THIS SCREEN's each split evenly between two
/// columns (3105).
#[test]
fn the_keys_list_lists_every_key_once_in_its_column() {
    let mut is_esc_listed = false;
    for (name, window) in every_window() {
        let list = keys_list(&window);
        let enter = Key::Enter.shown().unwrap_or_default();
        let enters =
            list.rows.iter().flat_map(|row| &row.cells).filter(|cell| **cell == enter).count();
        assert!(enters <= 1, "{name}: ENTER is listed {enters} times");
        let [global_first, global_second, first, second] = listed_titles(&list);
        let global = [global_first, global_second].concat();
        let screen: Vec<&String> = first.iter().chain(&second).collect();
        let dispatcher = window.dispatcher();
        let screens = dispatcher.screens_keys(is_built);
        let taking = dispatcher.taking_keys();
        let is_shown = |command: &Command| shown_keys(dispatcher.keys(*command)).is_some();
        for command in screens.iter().copied().filter(is_shown) {
            let keys = dispatcher.keys(command);
            if keys.contains(&Key::Enter) && !taking.contains(&command) {
                // ENTER is listed once, as what it does where the cursor is (1508 A).
                continue;
            }
            let title = title(command).to_string();
            let is_windows = command.scope() == Some(CommandScope::Everywhere);
            let is_screens_key =
                keys.iter().any(|key| [Key::Escape, Key::Space, Key::Enter].contains(key));
            let column = if is_windows && !is_screens_key { &global } else { &first };
            let is_listed =
                column.contains(&title) || (column == &first && second.contains(&title));
            assert!(is_listed, "{name}: {title} is not in its column of the keys list");
            is_esc_listed |= keys.contains(&Key::Escape) && screen.contains(&&title);
        }
        let mut titles: Vec<&String> = global.iter().chain(screen.iter().copied()).collect();
        let count = titles.len();
        titles.sort();
        titles.dedup();
        assert_eq!(titles.len(), count, "{name}: a key is in the keys list twice");
        let is_enter_listed = screen.iter().any(|title| {
            [MSG_WINDOW_KEYS_OPEN, MSG_WINDOW_KEYS_EDIT].contains(&title.as_str())
                || screens.iter().any(|command| {
                    command_keys(*command).keys.contains(&Key::Enter)
                        && self::title(*command) == title.as_str()
                })
        });
        if window.key_scope() == KeyScope::Page {
            assert!(is_enter_listed, "{name}: ENTER is not listed");
        }
    }
    assert!(is_esc_listed, "ESC is listed for what it does on a screen");
}

/// F1's keys list on every page lists GLOBAL's keys and THIS SCREEN's each in the order of their titles, ignoring case,
/// down its first column and on down its second (3099).
#[test]
fn the_keys_list_sorts_each_headings_keys_by_title_ignoring_case() {
    for (name, window) in every_window() {
        let columns = listed_titles(&keys_list(&window));
        for heading in columns.chunks(COLUMNS_A_HEADING) {
            let titles = heading.concat();
            let mut sorted = titles.clone();
            sorted.sort_by_key(|title| title.to_lowercase());
            assert_eq!(titles, sorted, "{name}: a heading's keys are out of order");
        }
    }
}

/// F1's keys list on every page splits GLOBAL's keys and THIS SCREEN's each evenly between two columns, the first
/// holding the one more where they are odd (3105).
#[test]
fn the_keys_list_splits_each_headings_keys_evenly_between_two_columns() {
    for (name, window) in every_window() {
        let columns = listed_titles(&keys_list(&window));
        for heading in columns.chunks(COLUMNS_A_HEADING) {
            let [first, second] = heading else { panic!("{name}: a heading has two columns") };
            let difference = first.len().checked_sub(second.len());
            assert!(matches!(difference, Some(0 | 1)), "{name}: a heading's columns are uneven");
        }
    }
}

/// F1's keys list draws a line at the left of each of its four columns of keys, on each key's keys, and none between a
/// key's keys and its title (3105).
#[test]
fn the_keys_list_draws_a_line_at_the_left_of_each_column() {
    let (_, window) = every_window().next().expect("a window to open the keys list over");
    let list = keys_list(&window);
    let ruled: Vec<bool> = list.headings.iter().map(|heading| heading.is_ruled).collect();
    let expected: Vec<bool> =
        (0..KEY_COLUMNS * CELLS_A_KEY).map(|cell| cell % CELLS_A_KEY == 0).collect();
    assert_eq!(ruled, expected);
}

/// The top bar's paint roller lights every glass in the next color: green, electric blue, then green.
#[test]
fn the_paint_roller_steps_the_glass_between_green_and_blue() {
    let mut window = test_window();
    let color = |window: &mut UiWindow| window.description().top_bar.map(|bar| bar.glass_color);
    assert_eq!(color(&mut window), Some(UiGlassColor::Green));
    for expected in [UiGlassColor::Blue, UiGlassColor::Green] {
        window.perform(UiUserInput::Action(UiChosenAction { action: Command::GlassColor }));
        assert_eq!(color(&mut window), Some(expected));
    }
}

/// The top bar's buttons' Control keys: the glass color, the song wizard, the set's file settings and Export.
const GLASS_COLOR_KEY: Key = Key::Control('k');
const SONG_WIZARD_KEY: Key = Key::Control('w');
const FILE_SETTINGS_KEY: Key = Key::Control('f');
const EXPORT_KEY: Key = Key::Control('x');

/// Whether the page shown is the song wizard's.
fn is_song_wizard(reader: &UiDescriptionReader) -> bool {
    reader.window().page_address().pending().is_some()
}

/// The top bar's buttons' Control keys do what the buttons do (3096, 3104 A): Ctrl+K lights the glass in the next color,
/// Ctrl+F opens the set's file settings, Ctrl+X opens Export's dialog, and Ctrl+W opens the song wizard; each button's hint names its key, as every mode's icon's does: "Patterns (Ctrl+P)".
#[test]
fn the_top_bars_control_keys_do_what_its_buttons_do_and_their_hints_name_them() {
    let mut reader = UiDescriptionReader::new();
    let color = |reader: &UiDescriptionReader| reader.top_bar().map(|bar| bar.glass_color);
    reader.press(GLASS_COLOR_KEY);
    assert_eq!(color(&reader), Some(UiGlassColor::Blue), "Ctrl+K");
    reader.press(SONG_WIZARD_KEY);
    assert!(is_song_wizard(&reader), "Ctrl+W");
    reader.press(FILE_SETTINGS_KEY);
    assert_eq!(*reader.window().page_address(), PageAddress::SetFile, "Ctrl+F");
    reader.press(EXPORT_KEY);
    assert!(reader.window().has_subwindow(), "Ctrl+X opens Export's dialog");
    let hints = [
        (Command::GlassColor, "Ctrl+K"),
        (Command::SetSettings, "Ctrl+F"),
        (Command::Export, "Ctrl+X"),
        (Command::SongWizard, "Ctrl+W"),
        (Command::PatternsMode, "Ctrl+P"),
        (Command::BackToArrange, "Ctrl+A"),
    ];
    for (command, shown) in hints {
        let expected = named(
            MSG_WINDOW_ACTION_HINT,
            &[(fill::ACTION, title(command).into()), (fill::KEY, shown.into())],
        );
        assert!(hint(command).contains(&expected), "{command:?}: {}", hint(command));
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

/// F1's keys list lists Next tab with its keys Tab/Shift+Tab on a page with other tabs, a scene's (3581 A, 3678), and
/// not on Arrange, which has no tabs.
#[test]
fn the_keys_list_lists_next_tab_with_tab_and_shift_tab_on_a_page_with_other_tabs() {
    let keys = shown_keys(command_keys(Command::SwitchTab).keys).expect("Next tab's keys show");
    let tab_keys = [KeyName::TAB, KeyName::SHIFT_TAB].join(MSG_WINDOW_KEYS_JOINED);
    assert_eq!(keys, tab_keys);
    let mut reader = on_arranges(TEST_SCENE);
    let listed = keys_listed(&mut reader);
    assert!(!listed.iter().any(|title| title == ActionTitle::NEXT_TAB), "Arrange: {listed:?}");
    reader.press(Key::F1);
    assert!(reader.click(TEST_SCENE, UiClickCount::Double), "the scene's page opens");
    let list = opened_keys_list(&mut reader);
    let is_listed = is_key_listed(&list, &keys, ActionTitle::NEXT_TAB);
    assert!(is_listed, "the scene's page lists Next tab with Tab/Shift+Tab");
}

/// In the sidebar's Patterns list, Ctrl+N adds as the foot's Add does and Ctrl+J adds a group as its Add Group does,
/// each asking the new name; the keys list names both keys beside their titles (3404).
#[test]
fn ctrl_n_adds_and_ctrl_j_adds_a_group_in_the_sidebar_and_the_keys_list_names_them() {
    let pattern_row = "pushes";
    let add_letter = 'n';
    let add_group_letter = 'j';
    let asked = [
        (Key::Control(add_letter), Command::Add, MSG_NEW_PATTERN_PROMPT),
        (Key::Control(add_group_letter), Command::AddGroup, MSG_NEW_GROUP_PROMPT),
    ];
    for (key, command, prompt) in asked {
        let mut reader = UiDescriptionReader::new();
        assert!(reader.click_mode("Patterns"));
        assert!(reader.click(pattern_row, UiClickCount::Single));
        let list = opened_keys_list(&mut reader);
        let keys = shown_keys(command_keys(command).keys).expect("its keys show");
        assert!(keys.contains(&key.shown().unwrap_or_default()), "{keys}");
        let is_listed = is_key_listed(&list, &keys, title(command));
        assert!(is_listed, "the keys list names {keys} for {}", title(command));
        reader.press(Key::Escape);
        reader.press(key);
        assert_eq!(reader.subwindow_title(), Some(prompt), "{keys} asks the new name");
    }
}

/// The titles of the keys list's columns, GLOBAL's two and THIS SCREEN's two, each a key's title its last cell.
fn listed_titles(list: &UiListDescription) -> [Vec<String>; KEY_COLUMNS] {
    std::array::from_fn(|column| {
        let last = (column + 1) * CELLS_A_KEY - 1;
        let cells = list.rows.iter().filter_map(|row| row.cells.get(last));
        cells.filter(|text| !text.is_empty()).cloned().collect()
    })
}

/// The keys list, opened with `F1` over what the reader shows.
fn opened_keys_list(reader: &mut UiDescriptionReader) -> UiListDescription {
    reader.press(Key::F1);
    let Some(UiSubwindowDescription::Open { look, .. }) = reader.subwindow() else {
        panic!("the keys list opens");
    };
    let UiPageDescription::List(list) = look.as_ref() else { panic!("the keys list is a list") };
    list.clone()
}

/// Whether the keys list names a command's title beside keys as they are shown.
fn is_key_listed(list: &UiListDescription, keys: &str, title: &str) -> bool {
    let is_it = |cells: &[String]| cells[0] == keys && cells[1] == title;
    list.rows.iter().any(|row| row.cells.windows(CELLS_A_KEY).any(is_it))
}

/// The titles of the keys list's rows, opened with `F1` over what the reader shows.
fn keys_listed(reader: &mut UiDescriptionReader) -> Vec<String> {
    listed_titles(&opened_keys_list(reader)).concat()
}

/// Each page of values with its cursor on a value, by name, and whether it is a drawing, into which Space and ENTER put
/// a note, a hit or a value: a scene's Groove, a pattern's Roll and Grid, a kit's Grid
/// and a groove's cells.
fn pages_of_values() -> Vec<(&'static str, UiDescriptionReader, bool)> {
    let opened = |track: &str| {
        let mut reader = UiDescriptionReader::new();
        assert!(reader.click_cell(track, TEST_SCENE, UiClickCount::Single));
        reader.press(JUMP_KEY);
        reader
    };
    let mut field = on_arranges(TEST_SCENE);
    field.press(Key::Enter);
    assert!(field.move_to(MSG_GROOVE_LABEL));
    let mut grid = opened(TEST_TRACK);
    assert!(grid.click(MSG_WINDOW_GRID_TAB, UiClickCount::Single));
    let mut groove = UiDescriptionReader::new();
    groove.press(GROOVES_MODE_KEY);
    groove.press(ADD_KEY);
    vec![
        ("a scene's Groove", field, false),
        ("a pattern's Roll", opened(TEST_TRACK), true),
        ("a pattern's Grid", grid, true),
        ("a kit's Grid", opened(KIT_TRACK), true),
        ("a groove's cells", groove, false),
    ]
}

/// What PgUp and PgDn do in each drawing of a pattern, by its tab, and the titles F1's keys list has for them.
const PAGING_KEYS: &str = "PgUp/PgDn";
const PAGED_DRAWINGS: [(&str, &str); 3] = [
    (MSG_WINDOW_ROLL_TAB, ActionTitle::OCTAVE),
    (MSG_WINDOW_GRID_TAB, ActionTitle::SECTION),
    (MSG_WINDOW_KIT_TAB, ActionTitle::SECTION),
];

/// F1's keys list says what PgUp and PgDn do where the cursor is: Octave on a pattern's Roll, Section on its Grid and on
/// a kit's, and Scroll on a page they scroll.
#[test]
fn the_keys_list_says_what_pgup_and_pgdn_do_in_each_drawing() {
    for (page, mut reader, _) in pages_of_values() {
        let tab = reader.chosen_tab().map(str::to_string);
        let drawing = PAGED_DRAWINGS.iter().find(|(name, _)| tab.as_deref() == Some(name));
        let expected = drawing.map_or(ActionTitle::SCROLL, |(_, title)| title);
        let list = opened_keys_list(&mut reader);
        for title in [ActionTitle::SCROLL, ActionTitle::OCTAVE, ActionTitle::SECTION] {
            let is_listed = is_key_listed(&list, PAGING_KEYS, title);
            assert_eq!(is_listed, title == expected, "{title} on {page}");
        }
    }
}

/// F1's keys list and the legend name the common editing keys of a page of values: `[` and `]`, `Bksp`, and on a
/// drawing or a row of steps Space and ENTER; Arrange lists none of them (4008).
#[test]
fn the_keys_list_and_the_legend_name_the_editing_keys_of_a_page_of_values() {
    let adjust = [Key::Character('['), Key::Character(']')];
    let entered = [Key::Space, Key::Enter];
    for (name, mut reader, is_drawn) in pages_of_values() {
        let mut expected = vec![
            (shown_keys(&adjust), ActionTitle::ADJUST),
            (shown_keys(&[Key::Backspace]), ActionTitle::CLEAR),
        ];
        if is_drawn {
            expected.push((shown_keys(&entered), MSG_WINDOW_KEYS_EDIT));
        }
        let entries = reader.legend_entries();
        let legend: Vec<String> = entries.iter().map(|(_, title)| title.to_string()).collect();
        let list = opened_keys_list(&mut reader);
        for (keys, title) in expected {
            let keys = keys.expect("the keys show");
            assert!(is_key_listed(&list, &keys, title), "{name}: F1 lists {keys} {title}");
            assert!(legend.iter().any(|each| *each == title), "{name}: the legend names {title}");
        }
    }
    let on_arrange = keys_listed(&mut on_arranges(TEST_TRACK));
    assert!(!on_arrange.iter().any(|title| title == ActionTitle::ADJUST));
}

/// F1's keys list names `N` Rename on a page that names what it shows, a track's, and Ctrl+N Add on a page's list, a
/// clip's patterns; the set's own page, which names nothing, lists no Rename (4008).
#[test]
fn the_keys_list_names_rename_on_a_page_with_a_name_and_add_on_a_pages_list() {
    let rename = RENAME_KEY.shown().expect("the key shows");
    let add = ADD_KEY.shown().expect("the key shows");
    let mut track = on_arranges(TEST_TRACK);
    track.press(Key::Enter);
    let list = opened_keys_list(&mut track);
    assert!(is_key_listed(&list, &rename, ActionTitle::RENAME), "a track's page lists Rename");
    let mut clip = UiDescriptionReader::new();
    assert!(clip.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
    let list = opened_keys_list(&mut clip);
    assert!(is_key_listed(&list, &add, ActionTitle::ADD), "a clip's patterns list Add");
    let mut set = UiDescriptionReader::new();
    set.press(SETTINGS_KEY);
    let list = opened_keys_list(&mut set);
    assert!(!is_key_listed(&list, &rename, ActionTitle::RENAME), "the set's page names nothing");
}

/// F1's keys list names `M` on a row of a clip's patterns, and once the row is picked up the arrows that carry it and
/// ENTER that drops it, in place of `M`; the row is still picked up when the list closes (4012).
#[test]
fn the_keys_list_names_the_keys_that_move_a_clips_pattern() {
    let mut clip = UiDescriptionReader::new();
    assert!(clip.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
    clip.press(ADD_KEY);
    assert!(clip.click_subwindow_row(MSG_EXISTING_PATTERN_CHOICE));
    let offered = clip.subwindow_rows();
    assert!(clip.click_subwindow_row(offered.first().expect("the set has another pattern")));
    let is_listed = |reader: &mut UiDescriptionReader, title: &str| {
        let listed = keys_listed(reader);
        reader.press(Key::Escape);
        listed.iter().any(|each| each == title)
    };
    assert!(is_listed(&mut clip, ActionTitle::MOVE_ROW));
    assert!(!is_listed(&mut clip, LegendWord::CARRY));
    clip.press(MOVE_KEY);
    assert!(!is_listed(&mut clip, ActionTitle::MOVE_ROW));
    assert!(is_listed(&mut clip, LegendWord::CARRY) && is_listed(&mut clip, LegendWord::DROP));
}

/// A click on Adjust in the legend steps the value under the cursor on, as `]` does.
#[test]
fn a_click_on_adjust_in_the_legend_steps_the_value_on_as_its_second_key_does() {
    let stepped = |step: fn(&mut UiDescriptionReader)| {
        let mut reader = on_arranges(TEST_SCENE);
        reader.press(Key::Enter);
        assert!(reader.move_to(MSG_GROOVE_LABEL));
        let before = reader.value(MSG_GROOVE_LABEL).map(str::to_string);
        step(&mut reader);
        let after = reader.value(MSG_GROOVE_LABEL).map(str::to_string);
        assert_ne!(after, before, "the groove steps");
        after
    };
    let pressed = stepped(|reader| {
        reader.press(Key::Character(']'));
    });
    let clicked = stepped(|reader| assert!(reader.click_legend(ActionTitle::ADJUST)));
    assert_eq!(clicked, pressed);
}

/// F1's keys list names Copy by the key that copies where the cursor is: Ctrl+C in the sidebar's list, C on Arrange.
#[test]
fn the_keys_list_names_copy_by_the_key_that_copies_where_the_cursor_is() {
    let mut in_list = UiDescriptionReader::new();
    assert!(in_list.click_mode(PageName::SCALES));
    let scale = in_list.sidebar_rows().first().cloned().expect("the set has a scale");
    assert!(in_list.click(&scale, UiClickCount::Single));
    let on_scene = on_arranges(TEST_SCENE);
    for (mut reader, key) in [(in_list, COPY_ITEM_KEY), (on_scene, COPY_KEY)] {
        let list = opened_keys_list(&mut reader);
        let shown = key.shown().expect("the key shows");
        assert!(is_key_listed(&list, &shown, ActionTitle::COPY), "{shown}");
    }
}

/// Arrange, the cursor put on a named header by a click.
fn on_arranges(header: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(header, UiClickCount::Single), "{header} is on Arrange");
    reader
}

/// On a track's header the keys list names exactly the keys of Arrange and the window: those that act there, and those
/// that act elsewhere on Arrange, such as Paste, greyed there, and Back, greyed on Arrange as its top
/// bar's button is; ENTER once, as Open.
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
        ActionTitle::IMPORT_MIDI,
        PageName::SAVE,
        ActionTitle::HELP,
        ActionTitle::HOME,
        ActionTitle::SCROLL,
        ActionTitle::UNDO,
        ActionTitle::REDO,
        ActionTitle::CUT,
        ActionTitle::COPY,
        ActionTitle::PASTE,
        ActionTitle::DELETE,
        ActionTitle::ADD,
        MSG_WINDOW_KEYS_OPEN,
        ActionTitle::PLAY,
        ActionTitle::LOOP,
        ActionTitle::SILENCE,
        PageName::PATTERNS,
        PageName::SCALES,
        PageName::MIXERS,
        PageName::DRAWS,
        PageName::GENERATORS,
        PageName::GROOVES,
        ActionTitle::BACK_TO_ARRANGE,
        ActionTitle::BACK,
        ActionTitle::FILE_SETTINGS,
        PageName::EXPORT,
        ActionTitle::GLASS_COLOR,
        ActionTitle::SONG_WIZARD,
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

/// Each mode's foot shows its own buttons, Add first in each mode whose list adds, then Copy in each mode whose list
/// copies.
#[test]
fn each_sidebar_mode_shows_its_own_buttons_at_its_foot_add_first() {
    let expected = [
        ("Scales", vec![Command::Add, Command::Copy]),
        ("Patterns", vec![Command::Add, Command::Copy, Command::AddGroup]),
        ("Grooves", vec![Command::Add, Command::Copy]),
        ("Mixers", vec![]),
        ("Generators", vec![Command::Add, Command::Copy]),
        ("Draws", vec![]),
    ];
    let mut reader = UiDescriptionReader::new();
    for (mode, buttons) in expected {
        assert!(reader.click_mode(mode));
        let foot = reader.sidebar().map(|sidebar| sidebar.buttons.clone()).unwrap_or_default();
        let actions: Vec<Command> = foot.iter().map(|button| button.action).collect();
        assert_eq!(actions, buttons, "{mode}");
    }
}

#[test]
fn the_song_wizard_is_a_top_bar_button_in_every_mode_and_choosing_it_leaves_the_list_as_it_is() {
    let mut reader = UiDescriptionReader::new();
    let titles: Vec<String> = reader
        .sidebar()
        .map(|sidebar| sidebar.modes.iter().map(|mode| mode.title.clone()).collect())
        .unwrap_or_default();
    assert!(TOP_BAR_WIZARD.commands().any(|command| command == Command::SongWizard));
    for title in titles {
        assert!(reader.click_mode(&title));
        let sidebar = reader.sidebar().cloned().expect("the sidebar shows");
        reader.send(UiUserInput::Action(UiChosenAction { action: Command::SongWizard }));
        assert!(is_song_wizard(&reader), "{title}");
        assert_eq!(reader.sidebar().map(|shown| &shown.list), Some(&sidebar.list), "{title}");
    }
}

#[test]
fn a_song_chosen_from_the_top_bars_songs_shows_arrange_on_it_closing_every_page_over_arrange() {
    let song = "duck_blur";
    let mut reader = UiDescriptionReader::new();
    let is_on_arrange =
        |reader: &UiDescriptionReader| matches!(reader.page(), Some(UiPageDescription::Arrange(_)));
    let songs = UiUserInput::Action(UiChosenAction { action: Command::Songs });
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
    let not_built = |command: Command| {
        hint(command).ends_with(&named(MSG_WINDOW_NOT_BUILT, &[(fill::ACTION, "".into())]))
    };
    for command in Command::in_key_order() {
        assert_eq!(not_built(command), !is_built(command), "{command:?}");
    }
    assert!(not_built(Command::SceneView));
}

#[test]
fn a_click_on_a_sidebar_mode_shows_its_heading_and_its_own_list() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode("Grooves"));
    let sidebar = reader.sidebar().expect("the sidebar is described");
    assert!(sidebar.modes.iter().any(|mode| mode.is_chosen && mode.title == "Grooves"));
    assert!(sidebar.list.rows.iter().any(|row| row.name() == "swing 54"));
}

/// The titles of a menu's entries, in order: an item's its action's, a system item's its action's.
fn titles(menu: &Menu) -> Vec<&'static str> {
    let entries = menu.entries.iter().map(|entry| match entry {
        MenuEntry::Item(id) => title(*id),
        MenuEntry::System(item) => title(item.command()),
    });
    entries.collect()
}

#[test]
fn the_menu_bar_holds_only_what_the_user_chose_in_the_programs_words() {
    let on_bar: Vec<&str> = MENU_BAR.iter().map(|menu| menu.title).collect();
    let expected = [
        MSG_PROGRAM_NAME,
        MSG_WINDOW_MENU_FILE,
        MSG_WINDOW_MENU_EDIT,
        MSG_WINDOW_MENU_WINDOW,
        MSG_WINDOW_MENU_HELP,
    ];
    assert_eq!(on_bar, expected);
    let [app, file, edit, window, help] = &MENU_BAR;
    assert_eq!(titles(app), [PageName::QUIT], "About is Help's tab");
    let file_items =
        [MSG_NEW_SET_BUTTON, ActionTitle::OPEN, ActionTitle::IMPORT_MIDI, PageName::SAVE];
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
}

#[test]
fn save_undo_and_redo_apply_and_the_edits_act_on_what_arranges_cursor_is_on() {
    let window = test_window();
    assert!(window.can_act(Command::Save), "Save acts with nothing unsaved");
    assert_eq!(window.availability(Command::Open), Availability::Enabled);
    let on_scene = [Command::Undo, Command::Redo, Command::Cut, Command::Copy, Command::Delete];
    for id in on_scene {
        assert_eq!(window.availability(id), Availability::Enabled, "{id:?} on a scene");
    }
    assert_ne!(window.availability(Command::Paste), Availability::Enabled, "nothing to paste");
}

/// The system's Edit items are taken only where their actions act: Copy and Delete on a list's item where the keys are
/// on one, and all four on what Arrange's cursor is on.
#[test]
fn cut_copy_paste_and_delete_are_the_systems_taken_only_where_they_act_on_an_item() {
    let [_, _, edit, _, _] = &MENU_BAR;
    let system =
        [SystemMenuItem::Cut, SystemMenuItem::Copy, SystemMenuItem::Paste, SystemMenuItem::Delete];
    assert_eq!(edit.system_items(), system);
    for (name, mut window) in every_window() {
        let taken = window.description().system_items_taken;
        let is_listed = |id: &Command| match id {
            Command::Copy => window.can_copy() || window.can_edit_on_page(UiEdit::Copy),
            Command::Delete => window.can_delete() || window.can_edit_on_page(UiEdit::Delete),
            Command::Cut => window.can_edit_on_page(UiEdit::Cut),
            Command::Paste => window.can_edit_on_page(UiEdit::Paste),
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
    let is_clicked = reader.click_cell(MATRIX_TRACK, TEST_SCENE, UiClickCount::Single);
    assert!(is_clicked, "the tests' set has an empty cell");
    assert_eq!(enter_title(&mut reader), [ActionTitle::ADD_CLIP]);
}
