// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The voices of a kit's grid that do not all fit the glass: scrolled by the wheel and the bar beside them, and by PgUp
//! and PgDn.

use llamatron_drawing::drawn::{Role, DOTS_DOWN};
use llamatron_model::objects::pattern::kit_lanes::LANES;
use llamatron_model::pages::pattern_cursor::KitCursorRow;
use llamatron_session::input::key::Key;

use crate::testing::roll::UiRollShown;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiGlassRoom, UiGridCell, UiRowsScroll, UiUserInput};
use crate::window::kit_keys_tests::on_kit;

/// A glass with room for every voice of a kit of the tests.
const TALL_GLASS: UiGlassRoom = UiGlassRoom { lines: 60, columns: 97 };

/// Which of the kit's voices are on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
struct UiVoicesShown {
    first: u32,
    shown: u32,
    count: u32,
    top: u32,
}

fn voices(reader: &UiDescriptionReader) -> UiVoicesShown {
    let map = reader.drawing().and_then(|drawing| drawing.rows_map.as_ref());
    let map = map.expect("the Kit has a map beside its voices");
    UiVoicesShown { first: map.first, shown: map.shown, count: map.count, top: map.top }
}

/// The row of the kit's grid the cursor is on.
fn cursor(reader: &UiDescriptionReader) -> KitCursorRow {
    reader.window().session.navigation.trail().top().pattern.kit()
}

/// Whether the cursor's frame is on screen.
fn is_cursor_shown(reader: &UiDescriptionReader) -> bool {
    !reader.drawn_shapes(Role::Cursor).is_empty()
}

fn scroll_to(reader: &mut UiDescriptionReader, first: u32) {
    reader.send(UiUserInput::Rows(UiRowsScroll { first }));
}

/// The first step's cell of the highest voice on screen.
fn highest_cell(reader: &UiDescriptionReader) -> UiGridCell {
    let steps = reader.drawing().and_then(UiRollShown::new);
    let (_, column) = steps.expect("the steps' numbers").steps()[0];
    UiGridCell::new(voices(reader).top / DOTS_DOWN, column as u32)
}

/// The wheel and the bar scroll the voices to either end and no further, the cursor staying on its voice, off screen
/// where that is, until a key moves it; and nothing of the set changes.
#[test]
fn a_kits_voices_scroll_with_the_cursor_staying_until_a_key_moves_it() {
    let mut reader = UiDescriptionReader::of(on_kit());
    let is_unsaved = reader.window().session.document.is_dirty();
    let (opened, bottom_voice) = (voices(&reader), cursor(&reader));
    assert!(opened.shown < opened.count, "the voices do not all fit: {opened:?}");
    assert_eq!(opened.first + opened.shown, opened.count, "it opens on its bottom voice");

    scroll_to(&mut reader, 0);
    assert_eq!(voices(&reader), UiVoicesShown { first: 0, ..opened }, "the highest voices");
    assert!(!is_cursor_shown(&reader), "the cursor's voice is off screen");
    assert_eq!(cursor(&reader), bottom_voice, "the cursor stays on its voice");
    scroll_to(&mut reader, u32::MAX);
    assert_eq!(voices(&reader), opened, "no further than the bottom voice");

    scroll_to(&mut reader, 0);
    reader.press(Key::Right);
    assert_eq!(voices(&reader), opened, "the next key that moves the cursor shows its voice");
    assert!(is_cursor_shown(&reader));
    assert_eq!(cursor(&reader), bottom_voice);
    assert_eq!(reader.window().session.document.is_dirty(), is_unsaved, "the set is as it was");
}

/// A click on a voice scrolled to puts a hit on that voice, and the voices on screen stay where they are.
#[test]
fn a_click_on_a_voice_scrolled_to_puts_a_hit_there() {
    let mut reader = UiDescriptionReader::of(on_kit());
    scroll_to(&mut reader, 0);
    let scrolled = voices(&reader);
    let hits = reader.drawn_shapes(Role::Note).len();
    let cell = highest_cell(&reader);
    reader.drag_in_drawing(cell, &[]);
    let highest = scrolled.count as usize - 1;
    assert_eq!(cursor(&reader), KitCursorRow::Voice(highest), "the cursor is on the voice clicked");
    assert_eq!(voices(&reader), scrolled, "the voices do not move under the pointer");
    assert_eq!(reader.drawn_shapes(Role::Note).len(), hits + 1, "the hit's bar");
}

/// PgDn goes from the voices to the first lane and then to the last, and PgUp back to the first lane and then to the
/// highest voice, each on screen.
#[test]
fn pgdn_goes_to_a_kits_lanes_and_pgup_to_its_highest_voice() {
    let mut reader = UiDescriptionReader::of(on_kit());
    let lane = |reader: &UiDescriptionReader| cursor(reader).lane();
    let [first, .., last] = LANES;
    for (key, expected) in
        [(Key::PageDown, Some(first)), (Key::PageDown, Some(last)), (Key::PageUp, Some(first))]
    {
        reader.press(key);
        assert_eq!(lane(&reader), expected, "{key:?}");
        assert!(is_cursor_shown(&reader), "{key:?}");
    }
    reader.press(Key::PageUp);
    let shown = voices(&reader);
    assert_eq!(cursor(&reader), KitCursorRow::Voice(shown.count as usize - 1), "the highest voice");
    assert_eq!(shown.first, 0, "which is on screen");
    assert!(is_cursor_shown(&reader));
}

/// The bar is there too where every voice fits, as long as all of them.
#[test]
fn a_kits_bar_shows_where_every_voice_fits() {
    let mut reader = UiDescriptionReader::of(on_kit());
    reader.send(UiUserInput::Room(TALL_GLASS));
    let shown = voices(&reader);
    assert_eq!((shown.first, shown.shown), (0, shown.count), "all of them: {shown:?}");
    scroll_to(&mut reader, u32::MAX);
    assert_eq!(voices(&reader), shown, "nothing to scroll to");
}
