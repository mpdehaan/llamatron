// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The lists' edits, walked over every sidebar mode on a set built by code: each edit by its key, its result read from
//! the set through the session, then undone and redone as one step of the history.

use std::path::Path;

use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::listing::ListActionKind;
use llamatron_core::editing::refused::Refused;
use llamatron_document::testing::fixtures;
use llamatron_document::Document;
use llamatron_model::addresses::listed_item::{ListedItem, DELETE};
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::file::constants::file_format::SetSectionWords;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::GENERATOR_REGISTRY;
use llamatron_model::objects::groove::factory::is_factory_groove;
use llamatron_model::objects::naming::{name_order, MAX_NAME_LENGTH};
use llamatron_model::objects::pattern::GROUP;
use llamatron_model::objects::setlist::uses::uses_of;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::lists::{ListGroupKind, ListRowId};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::text::errors::ERR_CANT_DELETE_TITLE;
use llamatron_strings::text::labels::{
    PageName, MSG_GROOVE_LABEL, MSG_NAME_LABEL, MSG_NO_GROOVE_LABEL,
};

use crate::description::list::UiListRow;
use crate::looks::lists::shown_mode;
use crate::testing::constants::{
    ADDED_GENERATOR, ADD_KEY, COPY_ITEM_KEY, COPY_KEY, TEST_SCENE, TEST_SET, TEST_TRACK,
    WIZARD_SEED,
};
use crate::testing::live_pages::with_every_generator;
use crate::testing::{
    box_input, click_button, click_sidebar_row, item_names, key_stroke, press_keys,
    UiDescriptionReader,
};
use crate::window::tests::{choose, page_buttons, ARRANGE_KEY};
use crate::window::*;

/// The keys this file presses, each by what it does here.
const ADD_GROUP_KEY: Key = Key::Control('j');
const MOVE_KEY: Key = Key::Character('m');
const RENAME_KEY: Key = Key::Character('n');

/// A name no fixture has, and one past the longest a name may be.
const RENAMED: &str = "renamed by the walk";
const TOO_LONG: &str = "a name longer than thirty letters";
/// The names a copy of the renamed item and a copy of that copy take.
const RENAMED_COPY: &str = "renamed by the walk-2";
const RENAMED_SECOND_COPY: &str = "renamed by the walk-3";
/// A factory groove whose name ends in its swing, and the names its copies take.
const SWING_GROOVE: &str = "8th swing 58";
const SWING_GROOVE_COPY: &str = "8th swing 58 (2)";
const SWING_GROOVE_SECOND_COPY: &str = "8th swing 58 (3)";
/// A groove's name whose first character sorts ahead of the parenthesis the straight groove's label starts with.
const NAMED_AHEAD: &str = "#1";
/// Groups' names short enough that a copy's patterns' names, made from them, are not too long.
const NEW_GROUP: &str = "group a";
const RENAMED_GROUP: &str = "group b";

/// The window on the wizard's song, written by code.
fn wizard_window() -> UiWindow {
    UiWindow::new(SetSession::new(fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED)))
}

/// Type a text into the box of the dialog open, as the page sends it.
fn type_into_box(window: &mut UiWindow, text: &str) {
    window.perform(box_input(&window.subwindow(), text).expect("a dialog with a box is open"));
}

/// The text of the box of the dialog open; none where no dialog with a box is open.
fn box_text(window: &UiWindow) -> Option<String> {
    let UiSubwindowDescription::Open { text_box: Some(text_box), .. } = &window.subwindow() else {
        return None;
    };
    Some(text_box.text.clone())
}

/// The names of the items the sidebar's list shows.
fn shown_names(window: &UiWindow) -> Vec<String> {
    item_names(&window.sidebar().list)
}

fn setlist(window: &UiWindow) -> Setlist {
    window.session.document.setlist().clone()
}

/// The set an edit changed from what it was before is taken back whole by one undo, and made again by one redo.
fn assert_one_step(window: &mut UiWindow, before: &Setlist, what: &str) {
    let after = setlist(window);
    assert_ne!(&after, before, "{what} changes the set");
    window.session.document.undo().unwrap_or_else(|| panic!("{what} is a step of the history"));
    assert_eq!(&setlist(window), before, "one undo takes {what} back whole");
    window.session.document.redo().unwrap_or_else(|| panic!("{what} is redone"));
    assert_eq!(setlist(window), after, "one redo makes {what} again");
}

/// Whether Delete refuses an item in a dialog saying why, as it refuses an item still used.
fn is_refused_in_dialog(document: &Document, item: ListedItem, is_playing: bool) -> bool {
    let request = Request::new(Target::Listed { item, is_playing });
    matches!(DELETE.dialog(document.scope(), &request), Err(Refused { title: Some(_), .. }))
}

/// The section of a row the list shows in the mode shown.
fn section_of(window: &UiWindow, name: &str) -> Option<&'static str> {
    shown_mode(window.session.navigation.sidebar())
        .list()
        .row_section(window.session.document.scope(), name)
}

/// Every sidebar mode on the wizard's song: where the set's list edits its items, Add makes one, which is renamed
/// (refused a name too long or taken), copied and deleted without a question, nothing using it, each one step of the
/// history, the list in name order all along, and an item something uses is refused deletion with its uses listed,
/// but a pattern; where it edits none, as the draws and the mixers, no key of the lists changes the set.
#[test]
fn every_modes_list_adds_renames_copies_and_deletes_each_as_one_undo_step_in_name_order() {
    let mut window = wizard_window();
    let modes: Vec<SidebarMode> = window.sidebar().modes.iter().map(|mode| mode.id).collect();
    let mut refused = Vec::new();
    for (at, mode) in modes.into_iter().enumerate() {
        window.choose_icon(at);
        if !mode.list().is_added_to {
            let before = setlist(&window);
            for key in [ADD_KEY, RENAME_KEY, COPY_ITEM_KEY, MOVE_KEY, Key::Backspace, Key::Enter] {
                press_keys(&mut window, &[key]);
                window.go_back();
            }
            assert_eq!(setlist(&window), before, "no key of the lists changes the set in {mode:?}");
            continue;
        }
        if walk_one_mode(&mut window, at, mode) {
            refused.push(mode);
        }
    }
    assert!(
        refused.contains(&SidebarMode::Scales),
        "a scale the song plays in is refused deletion"
    );
    assert!(!refused.contains(&SidebarMode::Patterns), "a pattern a clip plays is asked about");
}

/// One mode's walk, as the test above says.
fn walk_one_mode(window: &mut UiWindow, at: usize, mode: SidebarMode) -> bool {
    let shown_before = shown_names(window);
    let added = add_by_the_foots_button(window, at, mode);
    let section = section_of(window, &added).expect("the item added is the set's");
    rename(window, &added, shown_before.first().map(String::as_str), mode);
    assert!(window.session.document.setlist().item(section, RENAMED).is_some(), "{mode:?}");
    let before = setlist(window);
    press_keys(window, &[COPY_ITEM_KEY]);
    let copy = shown_names(window)
        .into_iter()
        .find(|name| name != RENAMED && !shown_before.contains(name));
    let copy = copy.unwrap_or_else(|| panic!("Ctrl+C copies in {mode:?}"));
    assert_eq!(window.sidebar().list.cursor_place(), Some(Focus::Row(ListRowId::new(&copy))));
    assert_one_step(window, &before, &format!("copying in {mode:?}"));
    assert_in_name_order(window, mode);
    for name in [copy.as_str(), RENAMED] {
        click_sidebar_row(window, name);
        let before = setlist(window);
        press_keys(window, &[Key::Backspace]);
        assert!(!window.has_subwindow(), "{name}, which nothing uses, goes unasked in {mode:?}");
        let is_gone = window.session.document.setlist().item(section, name).is_none();
        assert!(is_gone, "{name} in {mode:?}");
        assert_one_step(window, &before, &format!("deleting {name} in {mode:?}"));
    }
    refuse_deleting_a_used_item(window, mode)
}

/// The foot's Add pressed adds an item, a pattern's name asked and a generator's kind chosen, each the first offered;
/// the item's name.
fn add_by_the_foots_button(window: &mut UiWindow, at: usize, mode: SidebarMode) -> String {
    let shown_before = shown_names(window);
    let before = setlist(window);
    click_button(window, KeyRegion::List, Command::Add);
    if window.has_subwindow() {
        press_keys(window, &[Key::Enter]);
    }
    window.show_arrange();
    window.choose_icon(at);
    let added = shown_names(window).into_iter().find(|name| !shown_before.contains(name));
    let added = added.unwrap_or_else(|| panic!("the foot's Add adds to {mode:?}"));
    assert_one_step(window, &before, &format!("adding to {mode:?}"));
    added
}

/// N renames an item, refusing a name another item has where the list shows one, its box taking no more characters
/// than a name may have (2700).
fn rename(window: &mut UiWindow, name: &str, taken: Option<&str>, mode: SidebarMode) {
    click_sidebar_row(window, name);
    let before = setlist(window);
    if let Some(taken) = taken {
        press_keys(window, &[RENAME_KEY]);
        type_into_box(window, taken);
        press_keys(window, &[Key::Enter]);
        assert!(window.session.status().is_refusal, "{taken} is refused in {mode:?}");
        assert_eq!(setlist(window), before);
    }
    press_keys(window, &[RENAME_KEY]);
    type_into_box(window, TOO_LONG);
    let longest = usize::try_from(MAX_NAME_LENGTH).unwrap_or_default();
    let taken_in: String = TOO_LONG.chars().take(longest).collect();
    assert!(TOO_LONG.chars().count() > longest);
    assert_eq!(box_text(window), Some(taken_in), "the box stops at a name's longest in {mode:?}");
    type_into_box(window, RENAMED);
    press_keys(window, &[Key::Enter]);
    assert_one_step(window, &before, &format!("renaming in {mode:?}"));
}

/// The list's rows stand in the order of the names it shows, whatever their letters' case, under each group's heading
/// where it heads its groups.
fn assert_in_name_order(window: &UiWindow, mode: SidebarMode) {
    let mut groups: Vec<Vec<String>> = vec![Vec::new()];
    for row in &window.sidebar().list.rows {
        match (&row.group, groups.last_mut()) {
            (None, Some(group)) => group.push(row.name().to_string()),
            _ => groups.push(Vec::new()),
        }
    }
    for names in groups {
        let mut sorted = names.clone();
        sorted.sort_by_key(|name| (mode.list().place)(name));
        assert_eq!(names, sorted, "the list stands in its order in {mode:?}");
    }
}

/// An item something uses, where the mode lists one and its set refuses deleting it, is refused in a dialog listing
/// its uses, and the set stays as it was; whether the mode lists one.
fn refuse_deleting_a_used_item(window: &mut UiWindow, mode: SidebarMode) -> bool {
    let document = &window.session.document;
    let is_playing = window.session.playback.transport().is_playing();
    let used = shown_names(window).into_iter().find(|name| {
        let section = section_of(window, name);
        section.is_some_and(|section| {
            let item = ListedItem::Named { section, name: name.clone() };
            let offered = document.setlist().actions_on(section, name);
            !uses_of(document.setlist(), section, name).is_empty()
                && is_refused_in_dialog(document, item, is_playing)
                && offered.contains(&ListActionKind::Delete)
        })
    });
    let Some(used) = used else {
        return false;
    };
    click_sidebar_row(window, &used);
    let before = setlist(window);
    press_keys(window, &[Key::Backspace]);
    let UiSubwindowDescription::Open { title, look, .. } = &window.subwindow() else {
        panic!("deleting {used} in {mode:?} opens no refusal");
    };
    assert_eq!(title, ERR_CANT_DELETE_TITLE);
    let UiPageDescription::List(lines) = look.as_ref() else {
        panic!("the refusal lists the uses");
    };
    assert!(lines.rows.len() > 1, "the refusal of {used} lists its uses");
    press_keys(window, &[Key::Escape]);
    assert!(!window.has_subwindow());
    assert_eq!(setlist(window), before, "{used} stays in {mode:?}");
    true
}

/// The group of a pattern in the set.
fn group_of(window: &UiWindow, pattern: &str) -> Option<String> {
    window.session.document.setlist().pattern(pattern).and_then(|pattern| pattern.own(&GROUP))
}

/// In the Patterns mode, G adds an empty group by the name asked, the pattern under the cursor left in its own group,
/// the cursor then on the new group's heading, where N renames it; each one step of the history.
#[test]
fn a_group_is_added_and_renamed() {
    let mut window = wizard_window();
    let at =
        window.modes().iter().position(|mode| *mode == SidebarMode::Patterns).expect("Patterns");
    window.choose_icon(at);
    let pattern = shown_names(&window).first().cloned().expect("the wizard's song has patterns");
    click_sidebar_row(&mut window, &pattern);
    let own_group = group_of(&window, &pattern);
    let before = setlist(&window);
    press_keys(&mut window, &[ADD_GROUP_KEY]);
    type_into_box(&mut window, NEW_GROUP);
    press_keys(&mut window, &[Key::Enter]);
    let groups = window.session.document.setlist().pattern_groups();
    assert!(groups.iter().any(|group| group == NEW_GROUP), "{groups:?}");
    assert_eq!(group_of(&window, &pattern), own_group, "the pattern stays in its group");
    let heading = Focus::Group(ListGroupKind::Named(NEW_GROUP.to_string()));
    assert_eq!(window.sidebar().list.cursor_place(), Some(heading), "the cursor on its heading");
    assert_one_step(&mut window, &before, "adding a group");

    let before = setlist(&window);
    press_keys(&mut window, &[RENAME_KEY]);
    type_into_box(&mut window, RENAMED_GROUP);
    press_keys(&mut window, &[Key::Enter]);
    let groups = window.session.document.setlist().pattern_groups();
    assert!(groups.iter().any(|group| group == RENAMED_GROUP), "{groups:?}");
    assert!(!groups.iter().any(|group| group == NEW_GROUP), "{groups:?}");
    assert_one_step(&mut window, &before, "renaming a group");
}

/// The songs' dropdown opened, its cursor moved by the arrows onto a song.
fn open_songs_on(window: &mut UiWindow, name: &str) {
    window.session.ask_song();
    let songs = songs_by_name(window.session.document.setlist());
    let place = songs.iter().position(|each| each == name).expect("the song is listed");
    let step = |window: &UiWindow| match window.session.picker() {
        Some((_, cursor)) if cursor < place => Some(Key::Down),
        Some((_, cursor)) if cursor > place => Some(Key::Up),
        _ => None,
    };
    while let Some(key) = step(window) {
        press_keys(window, &[key]);
    }
}

/// The songs' dropdown: its last row asks a new song's name, OK adding it and turning to it; on a song, Ctrl+C copies it, N renames it and Backspace
/// deletes it once asked; each one step of the history.
#[test]
fn the_songs_dropdown_adds_copies_renames_and_deletes_a_song() {
    let mut window = wizard_window();
    let before = setlist(&window);
    let songs = before.song_names().len();
    window.session.ask_song();
    for _ in 0..=songs {
        press_keys(&mut window, &[Key::Down]);
    }
    press_keys(&mut window, &[Key::Enter]);
    press_keys(&mut window, &[Key::Enter]);
    assert_eq!(window.session.document.setlist().song_names().len(), songs + 1);
    let added = window.session.document.current_song_name().to_string();
    assert_one_step(&mut window, &before, "adding a song");

    let open_on = open_songs_on;
    let before = setlist(&window);
    open_on(&mut window, &added);
    press_keys(&mut window, &[COPY_ITEM_KEY]);
    assert_eq!(
        window.session.document.setlist().song_names().len(),
        before.song_names().len() + 1,
        "Ctrl+C copies the song"
    );
    assert_one_step(&mut window, &before, "copying a song");

    let before = setlist(&window);
    open_on(&mut window, &added);
    press_keys(&mut window, &[RENAME_KEY]);
    type_into_box(&mut window, RENAMED);
    press_keys(&mut window, &[Key::Enter]);
    assert!(window.session.document.setlist().song(RENAMED).is_some(), "N renames the song");
    assert_one_step(&mut window, &before, "renaming a song");

    let before = setlist(&window);
    open_on(&mut window, RENAMED);
    press_keys(&mut window, &[Key::Backspace]);
    press_keys(&mut window, &[Key::Enter]);
    assert!(
        window.session.document.setlist().song(RENAMED).is_none(),
        "Backspace deletes the song once asked"
    );
    assert_one_step(&mut window, &before, "deleting a song");
}

/// Choose a sidebar mode by its icon, the keys going to its list.
fn show_mode(window: &mut UiWindow, mode: SidebarMode) {
    let at = window.modes().iter().position(|each| *each == mode).expect("every mode has an icon");
    window.choose_icon(at);
}

/// No mode's list has a row that adds: every mode whose list `A` adds to shows Add at its foot instead, and no other
/// mode does (the user, 2026-12-18).
#[test]
fn every_mode_that_adds_shows_add_at_its_foot_and_no_list_has_a_row_that_adds() {
    let mut window = wizard_window();
    for mode in window.modes() {
        show_mode(&mut window, mode);
        let rows = window.sidebar().list.rows.clone();
        assert!(!rows.iter().any(|row| row.is_new_item), "{mode:?}: a row that adds");
        let adds = mode.list().is_added_to;
        assert_eq!(foot_has(&mut window, Command::Add), adds, "{mode:?}: Add at the foot");
    }
}

/// Copy stands at the foot right after Add in every mode whose list copies, and in no other mode; ENTER on it, the
/// keys on the foot, copies the row under the list's cursor as C does, the cursor going to the copy, one step of the
/// history (the user, 2026-12-18).
#[test]
fn the_foots_copy_stands_after_add_where_the_list_copies_and_copies_the_row_as_c_does() {
    let mut window = wizard_window();
    for mode in window.modes() {
        show_mode(&mut window, mode);
        let copies = mode.list().offers(ListActionKind::Copy);
        assert_eq!(foot_has(&mut window, Command::Copy), copies, "{mode:?}: Copy at the foot");
        let foot = window.bar_actions(KeyRegion::Foot);
        let add_then_copy = [Command::Add, Command::Copy];
        let after_add = foot.windows(add_then_copy.len()).any(|pair| pair == add_then_copy);
        assert_eq!(after_add, copies && mode.list().is_added_to, "{mode:?}: {foot:?}");
    }
    show_mode(&mut window, SidebarMode::Scales);
    let before_names = shown_names(&window);
    let copied = before_names.first().cloned().expect("the set has a scale");
    click_sidebar_row(&mut window, &copied);
    let before = setlist(&window);
    let at = window.bar_actions(KeyRegion::Foot).iter().position(|each| *each == Command::Copy);
    window.session.navigation.set_bar_cursor(KeyRegion::Foot, at.expect("Copy at the foot"));
    window.session.navigation.give_keys(KeyRegion::Foot);
    press_keys(&mut window, &[Key::Enter]);
    let copy = shown_names(&window).into_iter().find(|name| !before_names.contains(name));
    let copy = copy.expect("the foot's Copy adds a copy to the list");
    assert!(copy.starts_with(&copied), "{copy} is named from {copied}");
    let cursor = window.session.navigation.sidebar().cursor.clone();
    assert_eq!(cursor, Some(Focus::Row(ListRowId::new(&copy))), "the list's cursor on the copy");
    assert_one_step(&mut window, &before, "the foot's Copy");
}

/// The factory groove named none in the file shows as no groove in the Grooves mode's list, on its own page, and as
/// the song's Groove, whose choices name it so; its row still opens the groove none's page.
#[test]
fn the_groove_named_none_shows_as_no_groove_in_the_list_on_its_page_and_as_a_songs_groove() {
    let mut window = wizard_window();
    show_mode(&mut window, SidebarMode::Grooves);
    let rows = window.sidebar().list.rows.clone();
    let shown: Vec<&str> =
        rows.iter().filter_map(|row| Some(row.cells.first()?.as_str())).collect();
    let straight =
        rows.iter().find(|row| row.cells.first().is_some_and(|cell| cell == MSG_NO_GROOVE_LABEL));
    let name = straight.and_then(|row| row.item_name.clone()).expect("no groove names its groove");
    assert!(is_factory_groove(&name) && !shown.contains(&name.as_str()), "{shown:?}");
    click_sidebar_row(&mut window, &name);
    press_keys(&mut window, &[Key::Enter]);
    let address = PageAddress::Item { mode: SidebarMode::Grooves, name };
    assert_eq!(*window.page_address(), address, "its row opens the groove's own page");
    let shown_part = window.path().parts.pop().map(|part| part.caption.name);
    assert_eq!(shown_part.as_deref(), Some(MSG_NO_GROOVE_LABEL), "the groove's part of the path");
    window.show_arrange();
    window.open_song_settings();
    let page = window.describe_page();
    let UiPageDescription::Details(song) = &*page else { panic!("a song's page") };
    let groove = song.fields().find(|field| field.label == MSG_GROOVE_LABEL).expect("a Groove");
    assert_eq!(groove.value_text, MSG_NO_GROOVE_LABEL, "the song plays straight");
}

/// A copy of a factory groove renamed to a name whose characters sort ahead of the straight groove's label, as the
/// set's own groove; Arrange shown after.
fn own_groove_named_ahead(reader: &mut UiDescriptionReader) {
    assert!(reader.click_mode(PageName::GROOVES));
    assert!(reader.click(SWING_GROOVE, UiClickCount::Single), "the list shows {SWING_GROOVE}");
    reader.press(COPY_ITEM_KEY);
    reader.press(RENAME_KEY);
    assert!(reader.type_in_box(NAMED_AHEAD), "N asks the copy's name in a box");
    reader.press(Key::Enter);
    assert!(NAMED_AHEAD < MSG_NO_GROOVE_LABEL, "{NAMED_AHEAD} sorts ahead by its characters");
    reader.press(ARRANGE_KEY);
}

/// The labels of the grooves the sidebar's Grooves list shows, in its order.
fn listed_grooves(reader: &mut UiDescriptionReader) -> Vec<String> {
    assert!(reader.click_mode(PageName::GROOVES));
    let rows = reader.sidebar().map(|sidebar| sidebar.list.rows.clone()).unwrap_or_default();
    let items = rows.into_iter().filter(UiListRow::is_item);
    items.filter_map(|row| row.cells.first().cloned()).collect()
}

/// The grooves the picker of a page's Groove offers, by their labels, in its order: the page opened by a double click
/// on a place of Arrange, the picker by a click on its Groove; the picker and the page closed after.
fn offered_grooves(
    reader: &mut UiDescriptionReader,
    place: &Focus,
    grooves: &[String],
) -> Vec<String> {
    assert!(reader.click_place(place, UiClickCount::Double), "{place:?} opens its page");
    assert!(
        reader.click(MSG_GROOVE_LABEL, UiClickCount::Single),
        "the page of {place:?} shows a Groove"
    );
    let offered = reader.subwindow_rows().into_iter().filter(|row| grooves.contains(row)).collect();
    reader.press(Key::Escape);
    reader.press(Key::Escape);
    offered
}

/// The groove that plays straight stands first in the sidebar's Grooves list, as "(no groove)", ahead of the factory
/// grooves and of the set's own, even one whose name's characters sort ahead of it; the rest in name order.
#[test]
fn the_straight_groove_stands_first_in_the_grooves_list() {
    let mut reader = UiDescriptionReader::new();
    own_groove_named_ahead(&mut reader);
    let listed = listed_grooves(&mut reader);
    assert_eq!(listed.first().map(String::as_str), Some(MSG_NO_GROOVE_LABEL), "{listed:?}");
    let mut rest = listed[1..].to_vec();
    rest.sort_by_key(|name| name_order(name));
    assert_eq!(listed[1..], rest, "the rest in name order");
    assert_eq!(listed.get(1).map(String::as_str), Some(NAMED_AHEAD), "{listed:?}");
}

/// The pickers of the song's, a scene's and a track's Groove offer the grooves in the Grooves list's order, the groove
/// that plays straight first, after the choices that stand for no groove of their own.
#[test]
fn the_straight_groove_stands_first_in_every_groove_picker() {
    let mut reader = UiDescriptionReader::new();
    own_groove_named_ahead(&mut reader);
    let listed = listed_grooves(&mut reader);
    assert_eq!(listed.first().map(String::as_str), Some(MSG_NO_GROOVE_LABEL), "{listed:?}");
    let scene = reader.scene_header(TEST_SCENE).expect("Arrange shows the scene");
    let track = reader.track_header(TEST_TRACK).expect("Arrange shows the track");
    for place in [Focus::Corner, scene, track] {
        assert_eq!(
            offered_grooves(&mut reader, &place, &listed),
            listed,
            "the picker of {place:?}"
        );
    }
}

/// Whether the sidebar's foot's Delete button stands, where the list's row can be deleted.
fn foot_deletes(window: &mut UiWindow) -> bool {
    foot_has(window, Command::Delete)
}

/// Whether the sidebar's foot, as the page is sent it, shows the command's button.
fn foot_has(window: &mut UiWindow, command: Command) -> bool {
    window.described.sidebar = None;
    let sidebar = window.description().sidebar.expect("a sidebar forgotten is described again");
    sidebar.buttons.iter().any(|button| button.action == command)
}

/// One Copy and one Delete: in the sidebar, Ctrl+C and Backspace are the Edit menu's Copy and Delete, acting on the row's
/// item; on a scale's page the keys go to the page, and the page's own Delete deletes the scale the page stands for,
/// nothing using it, without a question, and closes its page, one step of the history; a scale something uses is
/// refused with its uses listed, from the button as from the key.
#[test]
fn copy_and_delete_act_on_the_rows_item_in_the_sidebar_and_delete_on_the_pages_item_on_the_glass() {
    let mut window = wizard_window();
    show_mode(&mut window, SidebarMode::Scales);
    let shown_before = shown_names(&window);
    press_keys(&mut window, &[ADD_KEY]);
    window.show_arrange();
    let scale = shown_names(&window).into_iter().find(|name| !shown_before.contains(name));
    let scale = scale.expect("Ctrl+N adds a scale nothing uses");
    click_sidebar_row(&mut window, &scale);
    let keyed = |window: &UiWindow, key: Key| window.dispatcher().command_for(key);
    assert_eq!(keyed(&window, COPY_ITEM_KEY), Some(Command::Copy));
    assert_eq!(keyed(&window, Key::Backspace), Some(Command::Delete));
    assert!(foot_deletes(&mut window), "the row's scale can be deleted");
    press_keys(&mut window, &[Key::Enter]);
    let page = PageAddress::Item { mode: SidebarMode::Scales, name: scale.clone() };
    assert_eq!(*window.page_address(), page, "ENTER opens the scale's page");
    assert_ne!(keyed(&window, Key::Backspace), Some(Command::Delete), "Backspace is the page's");
    let page_deletes = page_buttons(&mut window).contains(&Command::Delete);
    assert!(page_deletes, "the page's scale can be deleted by the page's own Delete");
    let before = setlist(&window);
    click_button(&mut window, KeyRegion::Page, Command::Delete);
    assert!(!window.has_answer(), "a scale nothing uses goes unasked");
    assert!(window.session.document.setlist().named_scale(&scale).is_none(), "Delete deletes it");
    assert_eq!(*window.page_address(), PageAddress::Arrange, "its page closes");
    assert_one_step(&mut window, &before, "deleting the page's scale");

    show_mode(&mut window, SidebarMode::Scales);
    let used = shown_names(&window).into_iter().find(|name| {
        let document = &window.session.document;
        let item = ListedItem::Named { section: SetSectionWords::SCALES, name: name.clone() };
        let is_playing = window.session.playback.transport().is_playing();
        is_refused_in_dialog(document, item, is_playing)
    });
    let used = used.expect("the song plays in a scale");
    click_sidebar_row(&mut window, &used);
    press_keys(&mut window, &[Key::Enter]);
    click_button(&mut window, KeyRegion::Page, Command::Delete);
    let UiSubwindowDescription::Open { title, .. } = &window.subwindow() else {
        panic!("deleting {used} from its page opens no refusal");
    };
    assert_eq!(title, ERR_CANT_DELETE_TITLE);
}

/// Each region acts on itself (3439): with a scale's page shown and the sidebar's cursor on another scale, the page's
/// own Delete deletes the page's scale and the foot's Delete the row's, each unasked, nothing using them, wherever the
/// keys were.
#[test]
fn the_pages_delete_deletes_the_pages_item_and_the_foots_the_lists_row() {
    let mut window = wizard_window();
    show_mode(&mut window, SidebarMode::Scales);
    let shown_before = shown_names(&window);
    let scales_added = 2;
    for _ in 0..scales_added {
        show_mode(&mut window, SidebarMode::Scales);
        press_keys(&mut window, &[ADD_KEY]);
        window.show_arrange();
    }
    let added: Vec<String> =
        shown_names(&window).into_iter().filter(|name| !shown_before.contains(name)).collect();
    let [page_scale, row_scale] = added.as_slice() else {
        panic!("Ctrl+N adds two scales: {added:?}")
    };
    let page = PageAddress::Item { mode: SidebarMode::Scales, name: page_scale.clone() };
    click_sidebar_row(&mut window, row_scale);
    assert!(window.open(page.clone()), "the scale's page opens");
    assert_eq!(window.sidebar().list.cursor_place(), Some(Focus::Row(ListRowId::new(row_scale))));
    click_button(&mut window, KeyRegion::List, Command::Delete);
    let scales =
        |window: &UiWindow| window.session.document.setlist().names_of(SetSectionWords::SCALES);
    assert!(!scales(&window).contains(row_scale), "the foot's Delete deletes the row's scale");
    assert!(scales(&window).contains(page_scale), "and leaves the page's");
    assert!(window.open(page), "the scale's page opens again");
    let other = shown_names(&window).into_iter().find(|name| name != page_scale);
    let other = other.expect("the set has another scale");
    window.session.navigation.sidebar_mut().cursor = Some(Focus::Row(ListRowId::new(&other)));
    click_button(&mut window, KeyRegion::Page, Command::Delete);
    assert!(!scales(&window).contains(page_scale), "the page's Delete deletes the page's scale");
    assert!(scales(&window).contains(&other), "and leaves the row's");
}

/// The song's page has its own Delete, which deletes the song it shows, asking first, one step of the history, the
/// sidebar's row left as it is; the foot's Delete stays the row's.
#[test]
fn the_songs_page_deletes_its_song_by_its_own_delete() {
    let mut window = wizard_window();
    let songs = window.session.document.setlist().song_names().len();
    window.add_song();
    press_keys(&mut window, &[Key::Enter]);
    let added = window.session.document.current_song_name().to_string();
    assert_eq!(window.session.document.setlist().song_names().len(), songs + 1);
    show_mode(&mut window, SidebarMode::Patterns);
    let pattern = shown_names(&window).first().cloned().expect("the set has patterns");
    click_sidebar_row(&mut window, &pattern);
    window.perform(choose(Command::SongSettings));
    assert!(page_buttons(&mut window).contains(&Command::Delete), "the song's page has Delete");
    let before = setlist(&window);
    click_button(&mut window, KeyRegion::Page, Command::Delete);
    assert!(window.has_answer(), "Delete asks first");
    press_keys(&mut window, &[Key::Enter]);
    assert!(window.session.document.setlist().song(&added).is_none(), "YES deletes the song");
    assert!(
        window.session.document.setlist().pattern(&pattern).is_some(),
        "the row's pattern stays"
    );
    assert_one_step(&mut window, &before, "deleting the song from its page");
}

/// A generator's page renames the generator by its Name field, as a scale's page does: ENTER opens the box holding its
/// name, and the name typed there renames it.
#[test]
fn a_generators_name_field_renames_it() {
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let mut window = UiWindow::new(SetSession::new(with_every_generator(document)));
    let name = format!("{} {ADDED_GENERATOR}", generators::ARP);
    let section = GENERATOR_REGISTRY.iter().find(|entry| entry.name == generators::ARP);
    let section = section.expect("the Arp is registered").section;
    assert!(window.open(PageAddress::Item { mode: SidebarMode::Generators, name }));
    let mut reader = UiDescriptionReader::of(window);
    reader.read();
    assert!(reader.move_to(MSG_NAME_LABEL), "the cursor reaches Name");
    reader.press(Key::Enter);
    assert!(reader.type_in_box(RENAMED), "ENTER opens the name's box");
    reader.press(Key::Enter);
    let names = reader.window().session.document.setlist().names_of(section);
    assert!(names.iter().any(|each| each == RENAMED), "the generator is renamed: {names:?}");
}

/// Every page opened from a sidebar mode, one of each kind of item, stands a Copy button under it exactly where the
/// list copies its item, a mixer's never; the button and C on the page each copy the item as the list's Copy does,
/// one undo step, the page staying and the sidebar's cursor going to the copy (3254, 3259).
#[test]
fn a_page_whose_list_copies_its_item_has_a_copy_button_copying_it_as_the_list_does() {
    let document = fixtures::wizard_song(fixtures::arena_rock(), WIZARD_SEED);
    let mut window = UiWindow::new(SetSession::new(with_every_generator(document)));
    let (mut copied, mut walked) = (Vec::new(), Vec::new());
    for mode in window.modes() {
        show_mode(&mut window, mode);
        let mut kinds = Vec::new();
        for name in shown_names(&window) {
            let section = section_of(&window, &name);
            if kinds.contains(&section) {
                continue;
            }
            kinds.push(section);
            click_sidebar_row(&mut window, &name);
            press_keys(&mut window, &[Key::Enter]);
            let address = window.page_address().clone();
            assert_ne!(address, PageAddress::Arrange, "ENTER on {name} opens its page");
            walked.push(mode);
            let has_button = page_buttons(&mut window).contains(&Command::Copy);
            let scope = window.session.document.scope();
            let copies = section.is_some_and(|section| {
                let item = ListedItem::Named { section, name: name.clone() };
                item.actions(scope).contains(&ListActionKind::Copy)
            });
            assert_eq!(has_button, copies, "{address:?}");
            if copies {
                copy_from_the_page(&mut window, &address);
                copied.push(mode);
            }
            window.show_arrange();
            show_mode(&mut window, mode);
        }
    }
    let is_mixer_walked = walked.contains(&SidebarMode::Mixers);
    assert!(is_mixer_walked, "the walk opens a mixer's page");
    assert!(!copied.contains(&SidebarMode::Mixers), "a mixer's page has no Copy button");
    let copying =
        [SidebarMode::Patterns, SidebarMode::Scales, SidebarMode::Generators, SidebarMode::Grooves];
    for mode in copying {
        assert!(copied.contains(&mode), "{mode:?}'s pages copy");
    }
}

/// Copy made on a page by its button and by Ctrl+C: each time the copy in the list, the sidebar's cursor on it, the page
/// still shown, one undo step, then undone.
fn copy_from_the_page(window: &mut UiWindow, address: &PageAddress) {
    for input in [choose(Command::Copy), UiUserInput::Key(key_stroke(COPY_ITEM_KEY))] {
        copy_once_from_the_page(window, address, input);
    }
}

/// A plain C, which writes a note's letter on a drum's notes and copies on Arrange alone, copies nothing from a row
/// of the sidebar's list nor from its page.
#[test]
fn a_plain_c_copies_nothing_in_the_sidebar_or_on_a_page() {
    let mut reader = UiDescriptionReader::new();
    for mode in [PageName::SCALES, PageName::PATTERNS] {
        assert!(reader.click_mode(mode));
        let before = setlist(reader.window());
        let name = item_names(&reader.sidebar().expect("the sidebar").list).remove(0);
        for clicks in [UiClickCount::Single, UiClickCount::Double] {
            assert!(reader.click(&name, clicks), "{name} is listed");
            reader.press(COPY_KEY);
            assert_eq!(setlist(reader.window()), before, "C copies nothing in {mode}");
        }
        reader.press(ARRANGE_KEY);
    }
}

/// One Copy made on a page by a button or a key, as the test above says.
fn copy_once_from_the_page(window: &mut UiWindow, address: &PageAddress, input: UiUserInput) {
    let (before, shown_before) = (setlist(window), shown_names(window));
    window.perform(input);
    let copy = shown_names(window).into_iter().find(|name| !shown_before.contains(name));
    let copy = copy.unwrap_or_else(|| panic!("Copy on {address:?} copies"));
    assert_eq!(
        window.sidebar().list.cursor_place(),
        Some(Focus::Row(ListRowId::new(&copy))),
        "{address:?}"
    );
    assert_eq!(window.page_address(), address, "the page stays");
    assert_one_step(window, &before, &format!("copying {address:?}"));
    window.session.document.undo();
}

/// Ctrl+C on a row of the sidebar's list, the row of each name in turn: the names the copies take, the cursor on each, which
/// the list shows straight after the row of the name before.
fn copy_each(window: &mut UiWindow, names: &[&str]) {
    for (name, copy) in names.iter().zip(names.iter().skip(1)) {
        click_sidebar_row(window, name);
        press_keys(window, &[COPY_ITEM_KEY]);
        assert_eq!(window.sidebar().list.cursor_place(), Some(Focus::Row(ListRowId::new(copy))));
        let shown = shown_names(window);
        let place = |name: &str| shown.iter().position(|each| each == name);
        let before = place(name).expect("the row copied stays");
        assert_eq!(place(copy), Some(before + 1), "{copy} stands after {name}");
    }
}

/// Ctrl+C on a groove names its copy with its number in parentheses, 8th swing 58 (2) then 8th swing 58 (3), keeping
/// the swing its name ends in; Ctrl+C on a pattern names its copy with a hyphen and 2, then counts up the number it ends in.
#[test]
fn ctrl_c_names_a_grooves_copy_in_parentheses_and_a_patterns_with_a_hyphen() {
    let mut window = wizard_window();
    show_mode(&mut window, SidebarMode::Grooves);
    copy_each(&mut window, &[SWING_GROOVE, SWING_GROOVE_COPY, SWING_GROOVE_SECOND_COPY]);
    show_mode(&mut window, SidebarMode::Patterns);
    let pattern = shown_names(&window).first().cloned().expect("the wizard's song has patterns");
    click_sidebar_row(&mut window, &pattern);
    press_keys(&mut window, &[RENAME_KEY]);
    type_into_box(&mut window, RENAMED);
    press_keys(&mut window, &[Key::Enter]);
    copy_each(&mut window, &[RENAMED, RENAMED_COPY, RENAMED_SECOND_COPY]);
}
