// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The four effect slots of an instrument, each on a tile of its own, and of a mixer's tab, as a person uses them: FX 1
//! to FX 4 in one row, each effect with a Mix of its own; and what the page shows as one is dragged onto another slot.

use llamatron_model::addresses::effect_moves::EFFECT_BLOCKS;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::pages::page_tab::TabTile;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::synths::MSG_FX_TAB;
use llamatron_synthesis::constants::spec;

use crate::description::details::{
    UiColumnDescription, UiColumnGroupDescription, UiFieldDescription,
};
use crate::testing::constants::TEST_TRACK;
use crate::testing::live_pages::on_first_mixer;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;

/// The effects the tests put in slots, as their pickers show them, and what an empty slot shows.
const CHORUS: &str = "Chorus";
const EMPTY: &str = "(empty)";
const DRIVE: &str = "Drive";
const REVERB: &str = "Reverb 1";
/// The slots the tests use, by their numbers from 1.
const FIRST_SLOT: usize = 1;
const THIRD_SLOT: usize = 3;

/// The place of a slot's Type, by its number from 1, its slot's owner and the field's description.
fn head_of(field: &UiFieldDescription) -> Option<(usize, SoundOwner, Focus)> {
    let place = Focus::Field(field.id()?.clone());
    let (owner, number) = place.effect_block_head_of()?;
    Some((number, owner.clone(), place.clone()))
}

/// The tiles of an instrument's slots, FX 1 first, each with its place; none on a mixer's tab.
pub(super) fn slot_tiles(reader: &UiDescriptionReader) -> Vec<(Focus, TabTile)> {
    let labels = reader.details().map(|page| page.tabs.labels.clone()).unwrap_or_default();
    let slots = labels.into_iter().filter(|label| label.title.starts_with(MSG_FX_TAB));
    slots.filter_map(|label| Some((Focus::Tab(label.name?), label.tile?))).collect()
}

/// The slots' Types the page shows, FX 1's first; an instrument's page shows the one of the tile chosen.
fn heads(reader: &UiDescriptionReader) -> Vec<UiFieldDescription> {
    let fields = reader.details().map(|page| page.fields().cloned().collect::<Vec<_>>());
    let mut heads: Vec<UiFieldDescription> =
        fields.unwrap_or_default().into_iter().filter(|field| head_of(field).is_some()).collect();
    heads.sort_by_key(|field| head_of(field).map(|(number, ..)| number));
    heads
}

/// The effect a slot shows, by its number from 1.
fn effect_of(reader: &UiDescriptionReader, number: usize) -> String {
    every_effect(reader).get(number - 1).cloned().unwrap_or_default()
}

/// The effect every slot shows, on its tile or in its Type, FX 1 first.
pub(super) fn every_effect(reader: &UiDescriptionReader) -> Vec<String> {
    let on_tiles: Vec<String> =
        slot_tiles(reader).into_iter().map(|(_, tile)| tile.detail).collect();
    match on_tiles.is_empty() {
        true => heads(reader).into_iter().map(|field| field.value_text).collect(),
        false => on_tiles,
    }
}

/// The place a slot is dragged from and onto, its tile or its Type, by its number from 1.
pub(super) fn slot(reader: &UiDescriptionReader, number: usize) -> Focus {
    let tile = slot_tiles(reader).into_iter().nth(number - 1).map(|(place, _)| place);
    let head = || heads(reader).get(number - 1).and_then(head_of).map(|(_, _, place)| place);
    tile.or_else(head).expect("the slot is shown")
}

/// A slot dragged onto another and let go there, each by its number from 1.
pub(super) fn drag_slot(reader: &mut UiDescriptionReader, from: usize, onto: usize) {
    let letting_go = reader.carry_place(&slot(reader, from), &slot(reader, onto));
    reader.send(letting_go.expect("both slots are shown"));
}

/// A slot's effect chosen in its picker, by its name as the picker shows it.
pub(super) fn choose_effect(reader: &mut UiDescriptionReader, number: usize, effect: &str) {
    let slot = slot(reader, number);
    assert!(reader.click_place(&slot, UiClickCount::Single), "the slot is shown");
    if !reader.is_subwindow_open() {
        let heads = heads(reader).into_iter().filter_map(|field| head_of(&field));
        let head = heads.into_iter().find(|(of_slot, ..)| *of_slot == number);
        let (.., head) = head.expect("the tile's Type is under it");
        assert!(reader.click_place(&head, UiClickCount::Single));
    }
    assert!(reader.click_subwindow_row(effect), "the picker offers {effect}");
}

/// The tests' track's Instrument page.
fn on_instrument() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    reader
}

/// The headings of the slots' boxes each row of the page's groups shows, row by row.
fn slot_rows(reader: &UiDescriptionReader) -> Vec<Vec<String>> {
    let groups = reader.details().map(|page| page.groups.clone()).unwrap_or_default();
    let is_slot =
        |column: &&UiColumnDescription| column.fields.iter().any(|field| head_of(field).is_some());
    let row = |group: &UiColumnGroupDescription| {
        group.columns.iter().filter(is_slot).filter_map(|column| column.heading.clone()).collect()
    };
    groups.iter().map(row).filter(|row: &Vec<String>| !row.is_empty()).collect()
}

/// A press on the heading of a slot's box takes the slot's Type, which a drag moves the slot by; no other box's heading
/// takes a press.
#[test]
fn a_press_on_the_heading_of_a_slots_box_is_one_on_its_type() {
    let groups = on_first_mixer().details().map(|page| page.groups.clone()).unwrap_or_default();
    for column in groups.iter().flat_map(|group| &group.columns) {
        let head = column.fields.iter().find(|field| head_of(field).is_some());
        assert_eq!(column.heading_target, head.map(|field| field.target), "{:?}", column.heading);
    }
}

/// An instrument's page shows its four slots on tiles in one row, those it never chose empty; and a mixer's tab shows
/// its own in one row, under their headings, FX 1 to FX 4.
#[test]
fn four_effect_slots_are_in_one_row_on_an_instruments_tiles_and_a_mixers_tab() {
    let reader = on_instrument();
    let rows: Vec<usize> = slot_tiles(&reader).iter().map(|(_, tile)| tile.place.row).collect();
    assert_eq!(rows, vec![rows[0]; EFFECT_BLOCKS]);
    assert_eq!(effect_of(&reader, EFFECT_BLOCKS), EMPTY, "the last slot starts empty");
    let reader = on_first_mixer();
    let headings: Vec<String> =
        (FIRST_SLOT..=EFFECT_BLOCKS).map(|number| format!("FX {number}")).collect();
    assert_eq!(slot_rows(&reader), vec![headings]);
}

/// An effect dragged onto another slot shows its name on the pointer, and let go there the cursor is on that slot, whose
/// settings the page shows.
#[test]
fn an_effect_dragged_shows_its_name_and_let_go_its_settings_in_its_new_slot() {
    for mut reader in [on_instrument(), on_first_mixer()] {
        choose_effect(&mut reader, FIRST_SLOT, CHORUS);
        let onto = slot(&reader, THIRD_SLOT);
        let letting_go = reader.carry_place(&slot(&reader, FIRST_SLOT), &onto);
        assert_eq!(reader.dragged().map(|drag| drag.name.as_str()), Some(CHORUS));
        reader.send(letting_go.expect("both slots are shown"));
        assert_eq!(effect_of(&reader, THIRD_SLOT), CHORUS);
        assert_eq!(reader.cursor(), Some(onto));
        let shown: Vec<_> = heads(&reader).iter().filter_map(head_of).collect();
        assert!(shown.iter().any(|(number, ..)| *number == THIRD_SLOT), "{shown:?}");
    }
}

/// The Mix the page shows for the slot whose tile is chosen.
fn shown_mix(reader: &UiDescriptionReader) -> Option<String> {
    let fields = reader.details().map(|page| page.fields().cloned().collect::<Vec<_>>());
    fields.unwrap_or_default().into_iter().find(is_mix).map(|field| field.value_text)
}

/// Whether a field is an effect's Mix.
pub(super) fn is_mix(field: &UiFieldDescription) -> bool {
    matches!(field.id(), Some(FieldId::Setting { setting, .. }) if setting.name() == spec::MIX)
}

/// Reverb 1 chosen in FX 1, where the tests' track has an effect at another Mix, then Drive, each shows the Mix it
/// starts at in an empty slot (4342 A).
#[test]
fn an_effect_chosen_after_another_shows_its_own_mix() {
    let mut reader = on_instrument();
    choose_effect(&mut reader, THIRD_SLOT, REVERB);
    let reverb_mix = shown_mix(&reader).expect("Reverb 1 shows its Mix");
    choose_effect(&mut reader, EFFECT_BLOCKS, DRIVE);
    let drive_mix = shown_mix(&reader).expect("Drive shows its Mix");
    assert_ne!(reverb_mix, drive_mix, "the two effects start at different Mixes");
    choose_effect(&mut reader, FIRST_SLOT, REVERB);
    assert_eq!(shown_mix(&reader), Some(reverb_mix));
    choose_effect(&mut reader, FIRST_SLOT, DRIVE);
    assert_eq!(effect_of(&reader, FIRST_SLOT), DRIVE);
    assert_eq!(shown_mix(&reader), Some(drive_mix));
}
