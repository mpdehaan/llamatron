// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The drums of a kit's grid that do not all fit the glass: scrolled by the wheel and the map beside them, and by PgUp
//! and PgDn.

use llamatron_drawing::drawn::Role;
use llamatron_model::objects::pattern::kit_lanes::LANES;
use llamatron_session::input::key::Key;

use crate::testing::roll::glass_of;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiClickCount, UiGlassRoom};
use crate::window::kit_keys_tests::kit;
use crate::window::roll_keys_tests::cursor_cell;

/// A glass with room for every drum of a kit of the tests.
const TALL_ROOM: UiGlassRoom = glass_of(40, 97);
/// A glass with room for some of them.
const LOW_ROOM: UiGlassRoom = glass_of(12, 97);

fn kit_on_low_glass() -> UiDescriptionReader {
    let mut reader = kit();
    reader.resize_glass(LOW_ROOM);
    reader
}

/// Which of the kit's drums are on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
struct UiDrumsShown {
    first: u32,
    shown: u32,
    count: u32,
}

fn drums(reader: &UiDescriptionReader) -> UiDrumsShown {
    let map = reader.drawing().and_then(|drawing| drawing.rows_map.as_ref());
    let map = map.expect("the Kit has a map beside its drums");
    UiDrumsShown { first: map.first, shown: map.shown, count: map.count }
}

/// The names of the drums on screen, from the highest.
fn names(reader: &UiDescriptionReader) -> Vec<String> {
    reader.pattern_grid().rows().into_iter().map(|(drum, _)| drum).collect()
}

/// The wheel and the map scroll the drums to either end and no further, the cursor staying on its drum, off screen
/// where that is, until a key moves it; and nothing of the set changes.
#[test]
fn a_kits_drums_scroll_with_the_cursor_staying_until_a_key_moves_it() {
    let mut reader = kit_on_low_glass();
    let set = (reader.has_unsaved_changes(), reader.saved_set());
    let (opened, (lowest, step)) = (drums(&reader), cursor_cell(&reader));
    assert!(opened.shown < opened.count, "the drums do not all fit: {opened:?}");
    assert_eq!(opened.first + opened.shown, opened.count, "it opens on its lowest drum");

    reader.scroll_rows(0);
    assert_eq!(drums(&reader), UiDrumsShown { first: 0, ..opened }, "the highest drums");
    assert_eq!(reader.pattern_grid().cursor(), None, "the cursor's drum is off screen");
    reader.scroll_rows(u32::MAX);
    assert_eq!(drums(&reader), opened, "no further than the lowest drum");
    assert_eq!(cursor_cell(&reader), (lowest.clone(), step), "the cursor stays on its drum");

    reader.scroll_rows(0);
    reader.arrow_to(Key::Right, (lowest.as_str(), step + 1));
    assert_eq!(drums(&reader), opened, "the next key that moves the cursor shows its drum");
    assert_eq!((reader.has_unsaved_changes(), reader.saved_set()), set, "the set is as it was");
}

/// A click on a drum scrolled to puts a hit on that drum, and the drums on screen stay where they are.
#[test]
fn a_click_on_a_drum_scrolled_to_puts_a_hit_there() {
    let mut reader = kit_on_low_glass();
    reader.scroll_rows(0);
    let (scrolled, highest) = (drums(&reader), names(&reader)[0].clone());
    reader.click_step(&highest, 1, UiClickCount::Single);
    assert_eq!(cursor_cell(&reader), (highest.clone(), 1), "the cursor is on the drum clicked");
    assert_eq!(drums(&reader), scrolled, "the drums do not move under the pointer");
    let hits = reader.pattern_grid().notes(Role::Note);
    assert_eq!(hits, [(highest, 1, 1)].into(), "the hit's bar");
}

/// PgDn goes from the drums to the first lane and then to the last, and PgUp back to the first lane and then to the
/// highest drum, each on screen.
#[test]
fn pgdn_goes_to_a_kits_lanes_and_pgup_to_its_highest_drum() {
    let mut reader = kit_on_low_glass();
    let step = cursor_cell(&reader).1;
    let [first, .., last] = LANES.map(|lane| lane.label());
    for (key, lane) in [(Key::PageDown, first), (Key::PageDown, last), (Key::PageUp, first)] {
        reader.arrow_to(key, (lane, step));
    }
    reader.press(Key::PageUp);
    assert_eq!(drums(&reader).first, 0, "the highest drum is on screen");
    assert_eq!(cursor_cell(&reader), (names(&reader)[0].clone(), step), "the highest drum");
}

/// The map is there too where every drum fits, around all of them.
#[test]
fn a_kits_map_shows_where_every_drum_fits() {
    let mut reader = kit();
    reader.resize_glass(TALL_ROOM);
    let shown = drums(&reader);
    assert_eq!((shown.first, shown.shown), (0, shown.count), "all of them: {shown:?}");
    reader.scroll_rows(u32::MAX);
    assert_eq!(drums(&reader), shown, "nothing to scroll to");
}
