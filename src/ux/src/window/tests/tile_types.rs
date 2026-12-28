// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The type of a part on its tile, on an instrument's page and a mixer's: a click on it chooses the part and opens the
//! list of its types under it, on the one it has; a type chosen there shows at once, and Undo gives the earlier one back
//! with its settings; ESC leaves it; a click anywhere else on the tile opens no list; the keys on the tile change it; the
//! panel under the tiles has no row for it; and an effect is dragged by it as by the rest of its tile.

use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;

use crate::description::details::{UiFieldControl, UiFieldDescription};
use crate::description::subwindow::{UiDropdownAnchor, UiSubwindowDescription};
use crate::testing::constants::{KIT_TRACK, TEST_TRACK, UNDO_KEY};
use crate::testing::live_pages::on_first_mixer;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::effect_slots::{choose_effect, slot};
use crate::window::tests::instrument_page::open_instrument_tab;
use crate::window::tests::part_types::on_a_tuned_oh3;

const OSCILLATORS: &str = "Oscillators";
const FILTER: &str = "Filter";
const ENV_3: &str = "Env 3";
/// The tabs of an instrument's parts that have a type, and the two that have none.
const TYPED_PARTS: [&str; 14] = [
    OSCILLATORS,
    FILTER,
    "Amp",
    "Env 1 (amp)",
    "Env 2 (filter)",
    ENV_3,
    "Mod 1",
    "Mod 2",
    "Mod 3",
    "Mod 4",
    "FX 1",
    "FX 2",
    "FX 3",
    "FX 4",
];
const UNTYPED_PARTS: [&str; 2] = ["Mod Matrix", "Output"];
/// The tabs of a mixer, each of which has a type, the Output's its Character.
const MIXER_PARTS: [&str; 5] = ["FX 1", "FX 2", "FX 3", "FX 4", "Output"];
/// The parts of a kit that have a type: all of an instrument's but its oscillators and its envelopes.
const TYPED_PARTS_OF_A_KIT: [&str; 10] =
    [FILTER, "Amp", "Mod 1", "Mod 2", "Mod 3", "Mod 4", "FX 1", "FX 2", "FX 3", "FX 4"];
const CUTOFF: &str = "Cutoff";
const MULTIMODE: &str = "Multimode";
const NOTHING: &str = "(none)";
const DRIVE: &str = "Drive";
const EMPTY: &str = "(empty)";
/// The slot of an effect that is dragged and the empty slot that it is dragged onto, each by its number from 1 and the
/// title of its tab.
const DRAGGED_SLOT: (usize, &str) = (1, "FX 1");
const EMPTY_SLOT: (usize, &str) = (3, "FX 3");

/// The type a tile shows, by the title of its tab.
fn type_on(reader: &UiDescriptionReader, tab: &str) -> String {
    let shown = reader.type_on_tile(tab).map(|field| field.value_text.clone());
    shown.unwrap_or_else(|| panic!("{tab} shows its type"))
}

/// The titles of the tabs whose tiles show a type with a list, tile by tile.
fn typed_parts(reader: &UiDescriptionReader) -> Vec<String> {
    let has_list = |field: &UiFieldDescription| {
        matches!(field.control, UiFieldControl::Choice { choices: Some(_) })
    };
    let labels = reader.details().into_iter().flat_map(|page| &page.tabs.labels);
    let typed = labels.filter(|label| label.type_field.as_ref().is_some_and(has_list));
    typed.map(|label| label.title.clone()).collect()
}

/// Whether the list open is under the type of a tile.
fn is_list_under_type(reader: &UiDescriptionReader, tab: &str) -> bool {
    let target = reader.type_on_tile(tab).map(|field| field.target);
    match reader.subwindow() {
        Some(UiSubwindowDescription::Dropdown {
            anchor: UiDropdownAnchor::Target { target: under },
            ..
        }) => Some(*under) == target,
        _ => false,
    }
}

/// Whether the panel has a row for the type of a part.
fn has_type_row(reader: &UiDescriptionReader, tab: &str) -> bool {
    let id = reader.type_on_tile(tab).and_then(UiFieldDescription::id);
    let mut rows = reader.details().into_iter().flat_map(|page| page.tab_fields());
    rows.any(|field| field.id() == id)
}

#[test]
fn every_part_with_a_type_shows_it_with_a_list_and_no_other_part_does() {
    let instrument = open_instrument_tab(TEST_TRACK, OSCILLATORS);
    assert_eq!(typed_parts(&instrument), TYPED_PARTS);
    let shown = instrument.tab_titles();
    assert!(UNTYPED_PARTS.iter().all(|part| shown.contains(&(*part).to_string())), "{shown:?}");
    let kit = open_instrument_tab(KIT_TRACK, FILTER);
    assert_eq!(typed_parts(&kit), TYPED_PARTS_OF_A_KIT, "a kit's drums have none");
    assert_eq!(typed_parts(&on_first_mixer()), MIXER_PARTS);
}

/// A click on the type of each part while another part is chosen: the part is chosen, its settings are in the panel with
/// no row for its type, and the list of its types is open under the type, the cursor on the one it has. ESC closes the
/// list and leaves the type and the part chosen.
#[test]
fn a_click_on_a_parts_type_chooses_the_part_and_opens_its_list() {
    let instrument = open_instrument_tab(TEST_TRACK, OSCILLATORS);
    for (mut reader, parts) in
        [(instrument, TYPED_PARTS.as_slice()), (on_first_mixer(), &MIXER_PARTS)]
    {
        for (at, part) in parts.iter().enumerate() {
            let another = parts[(at + 1) % parts.len()];
            assert!(reader.click(another, UiClickCount::Single));
            let before = type_on(&reader, part);
            assert!(reader.click_type_on_tile(part));
            assert_eq!(reader.chosen_tab(), Some(*part));
            assert!(!has_type_row(&reader, part), "{part}: no row for its type in the panel");
            assert!(is_list_under_type(&reader, part), "{part}: its list is under its type");
            assert_eq!(reader.list_cursor(), Some(before.clone()), "{part}");
            reader.press(Key::Escape);
            assert!(!reader.is_subwindow_open(), "{part}: ESC closes the list");
            assert_eq!(type_on(&reader, part), before);
            assert_eq!(reader.cursor(), Some(reader.tab_place(part)), "{part} stays chosen");
        }
    }
}

#[test]
fn a_type_chosen_shows_at_once_and_undo_gives_the_earlier_one_back_with_its_settings() {
    let mut reader = on_a_tuned_oh3();
    let before = type_on(&reader, FILTER);
    assert!(reader.click(FILTER, UiClickCount::Single));
    let cutoff = reader.value(CUTOFF).map(str::to_string);
    assert!(cutoff.is_some());
    let shown = |reader: &UiDescriptionReader| {
        let panel = reader.details().and_then(|page| page.panel.as_ref());
        (type_on(reader, FILTER), panel.map(|panel| panel.detail.clone()).unwrap_or_default())
    };
    for kind in [NOTHING, MULTIMODE] {
        assert!(reader.click_type_on_tile(FILTER));
        assert!(reader.click_subwindow_row(kind));
        assert_eq!(shown(&reader), (kind.to_string(), kind.to_string()), "the tile and the panel");
    }
    reader.press(UNDO_KEY);
    reader.press(UNDO_KEY);
    assert_eq!(shown(&reader), (before.clone(), before));
    assert_eq!(reader.value(CUTOFF).map(str::to_string), cutoff);
}

#[test]
fn a_click_anywhere_else_on_a_tile_chooses_its_part_and_opens_no_list() {
    let mut reader = open_instrument_tab(TEST_TRACK, OSCILLATORS);
    for part in TYPED_PARTS {
        assert!(reader.click(part, UiClickCount::Single));
        assert_eq!(reader.chosen_tab(), Some(part));
        assert!(!reader.is_subwindow_open(), "{part}");
    }
}

/// With the cursor on a tile ENTER opens the list of the part's types, `[` and `]` step it and Bksp gives back the one
/// it starts with, as on any other field with a list; Down goes on to the settings.
#[test]
fn the_keys_on_a_tile_change_the_type_of_its_part() {
    let mut reader = open_instrument_tab(TEST_TRACK, OSCILLATORS);
    choose_effect(&mut reader, 1, DRIVE);
    assert_eq!(reader.cursor(), Some(slot(&reader, 1)), "the cursor is on the tile");
    reader.press(Key::Enter);
    assert!(is_list_under_type(&reader, "FX 1"));
    assert_eq!(reader.list_cursor().as_deref(), Some(DRIVE));
    reader.press(Key::Escape);
    reader.press(Key::Character(']'));
    assert_ne!(type_on(&reader, "FX 1"), DRIVE);
    reader.press(Key::Character('['));
    assert_eq!(type_on(&reader, "FX 1"), DRIVE);
    reader.press(Key::Down);
    assert!(matches!(reader.cursor(), Some(Focus::Field(_))), "Down goes to the settings");
    reader.press(Key::Up);
    reader.press(Key::Backspace);
    assert_eq!(type_on(&reader, "FX 1"), EMPTY);
}

#[test]
fn an_effect_dragged_by_its_type_onto_the_type_of_another_slot_takes_its_place() {
    for mut reader in [open_instrument_tab(TEST_TRACK, OSCILLATORS), on_first_mixer()] {
        let ((dragged, dragged_tab), (empty, empty_tab)) = (DRAGGED_SLOT, EMPTY_SLOT);
        choose_effect(&mut reader, dragged, DRIVE);
        choose_effect(&mut reader, empty, EMPTY);
        let place = |reader: &UiDescriptionReader, tab| {
            let id = reader.type_on_tile(tab).and_then(UiFieldDescription::id);
            Focus::Field(id.expect("the slot shows its type").clone())
        };
        let (from, onto) = (place(&reader, dragged_tab), place(&reader, empty_tab));
        let letting_go = reader.carry_place(&from, &onto).expect("both slots are shown");
        let landing = reader.landing().map(|(place, _)| place);
        assert_eq!(landing, Some(slot(&reader, empty)), "the tile");
        assert_eq!(reader.drag_from(), Some(slot(&reader, dragged)), "the tile");
        reader.send(letting_go);
        assert_eq!(type_on(&reader, dragged_tab), EMPTY);
        assert_eq!(type_on(&reader, empty_tab), DRIVE);
    }
}
