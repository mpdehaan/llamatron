// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The four effect slots of an instrument and of a mixer, each on a tile of its own, as a person uses them: FX 1 to FX 4
//! in one row, each effect with a Mix of its own; and what the page shows as one is dragged onto another slot.

use llamatron_model::addresses::effect_moves::EFFECT_BLOCKS;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::pages::page_tab::TabTile;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::synths::MSG_FX_TAB;
use llamatron_synthesis::constants::spec;

use crate::description::details::UiFieldDescription;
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

/// The tiles of the slots, FX 1 first, each with its place.
pub(super) fn slot_tiles(reader: &UiDescriptionReader) -> Vec<(Focus, TabTile)> {
    let labels = reader.details().map(|page| page.tabs.labels.clone()).unwrap_or_default();
    let slots = labels.into_iter().filter(|label| label.title.starts_with(MSG_FX_TAB));
    slots.filter_map(|label| Some((Focus::Tab(label.name?), label.tile?))).collect()
}

/// The Type of the slot whose tile is chosen: the slot's number from 1, its owner and the Type's place; none where
/// another tile is.
fn shown_head(reader: &UiDescriptionReader) -> Option<(usize, SoundOwner, Focus)> {
    reader.details()?.fields().find_map(head_of)
}

/// The effect a slot shows, by its number from 1.
fn effect_of(reader: &UiDescriptionReader, number: usize) -> String {
    every_effect(reader).get(number - 1).cloned().unwrap_or_default()
}

/// The effect every slot shows on its tile, FX 1 first.
pub(super) fn every_effect(reader: &UiDescriptionReader) -> Vec<String> {
    slot_tiles(reader).into_iter().map(|(_, tile)| tile.detail).collect()
}

/// The place a slot is dragged from and onto, its tile, by its number from 1.
pub(super) fn slot(reader: &UiDescriptionReader, number: usize) -> Focus {
    let tile = slot_tiles(reader).into_iter().nth(number - 1).map(|(place, _)| place);
    tile.expect("the slot is shown")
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
    let (shown, _, head) = shown_head(reader).expect("the tile's Type is under it");
    assert_eq!(shown, number, "the slot clicked is the one shown");
    assert!(reader.click_place(&head, UiClickCount::Single));
    assert!(reader.click_subwindow_row(effect), "the picker offers {effect}");
}

/// The tests' track's Instrument page.
fn on_instrument() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    reader
}

/// The page of an instrument and that of a mixer show their four slots on tiles in one row, those never chosen empty.
#[test]
fn four_effect_slots_are_tiles_in_one_row_on_an_instruments_page_and_a_mixers() {
    for reader in [on_instrument(), on_first_mixer()] {
        let rows: Vec<usize> = slot_tiles(&reader).iter().map(|(_, tile)| tile.place.row).collect();
        assert_eq!(rows, vec![rows[0]; EFFECT_BLOCKS]);
        assert_eq!(effect_of(&reader, EFFECT_BLOCKS), EMPTY, "the last slot starts empty");
    }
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
        assert_eq!(shown_head(&reader).map(|(number, ..)| number), Some(THIRD_SLOT));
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
