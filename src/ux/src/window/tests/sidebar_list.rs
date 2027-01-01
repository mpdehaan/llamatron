// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The sidebar's list shows what the set contains after every change of the set and of the sidebar.

use llamatron_session::input::key::Key;
use llamatron_strings::labels::PageName;

use crate::looks::lists::describe_sidebar;
use crate::testing::constants::{ADD_KEY, COPY_KEY, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The list's key that renames the row under its cursor.
const RENAME_KEY: Key = Key::Character('n');
const RENAMED: &str = "renamed scale";

/// The sidebar the page shows is the set's as it stands, as if it were described anew.
fn assert_sidebar_is_current(reader: &UiDescriptionReader, after: &str) {
    let window = reader.window();
    let state = window.session.navigation.sidebar();
    let anew = describe_sidebar(&window.session.document, state);
    let shown = reader.sidebar().expect("the sidebar");
    assert_eq!(shown.list.rows, anew.list.rows, "{after}: the rows");
    assert_eq!(shown.title, anew.title, "{after}: the title");
}

/// The sidebar's list is described again only where the set or the sidebar changed, and is never out of date: after an
/// item is added, renamed and copied, each change is undone, a search is typed and cleared, and another mode is chosen
/// and left, it shows what the set contains.
#[test]
fn the_sidebars_list_is_current_after_every_change_of_the_set_or_the_sidebar() {
    let mut reader = UiDescriptionReader::new();
    reader.click_mode(PageName::SCALES);
    let rows = reader.sidebar_rows();
    for (key, count) in [(ADD_KEY, rows.len() + 1), (UNDO_KEY, rows.len())] {
        reader.press(key);
        assert_eq!(reader.sidebar_rows().len(), count, "{key:?}");
        assert_sidebar_is_current(&reader, "a scale added or taken back");
    }
    reader.click(&rows[0], UiClickCount::Single);
    reader.press(RENAME_KEY);
    reader.type_in_box(RENAMED);
    reader.press(Key::Enter);
    assert_eq!(reader.sidebar_rows(), [RENAMED], "the new name shows");
    assert_sidebar_is_current(&reader, "the scale renamed");
    reader.press(COPY_KEY);
    assert_eq!(reader.sidebar_rows().len(), rows.len() + 1, "the copy shows");
    assert_sidebar_is_current(&reader, "the scale copied");
    for text in [RENAMED, ""] {
        reader.type_in_filter(text);
        assert_sidebar_is_current(&reader, "a search");
    }
    for mode in [PageName::GROOVES, PageName::SCALES] {
        reader.click_mode(mode);
        assert_sidebar_is_current(&reader, mode);
    }
}
