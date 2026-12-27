// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The four effect slots of an instrument, each on a tile of its own, and of a mixer's tab, as a person uses them: FX 1
//! to FX 4 in one row; a slot dragged onto another takes its place, the two swapping, as one undo step.

use llamatron_model::addresses::effect_moves::EFFECT_BLOCKS;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::page_tab::TabTile;
use llamatron_session::dragging::LandingKind;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::{FieldId, Focus};
use llamatron_strings::synths::{MSG_BYPASS_LABEL, MSG_FX_TAB};
use llamatron_synthesis::constants::spec;

use crate::description::details::{
    UiColumnDescription, UiColumnGroupDescription, UiFieldControl, UiFieldDescription,
};
use crate::testing::constants::TEST_TRACK;
use crate::testing::live_pages::on_first_mixer;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::choose;

/// The effects the tests put in slots, as their pickers show them, and what an empty slot shows.
const CHORUS: &str = "Chorus";
const ECHOES: &str = "MultiTap";
const EMPTY: &str = "(empty)";
const DRIVE: &str = "Drive";
const REVERB: &str = "Reverb 1";
/// The slots the tests use, by their numbers from 1.
const FIRST_SLOT: usize = 1;
const SECOND_SLOT: usize = 2;
const THIRD_SLOT: usize = 3;

/// The place of a slot's Type, by its number from 1, its slot's owner and the field's description.
fn head_of(field: &UiFieldDescription) -> Option<(usize, SoundOwner, Focus)> {
    let place = Focus::Field(field.id()?.clone());
    let (owner, number) = place.effect_block_head_of()?;
    Some((number, owner.clone(), place.clone()))
}

/// The tiles of an instrument's slots, FX 1 first, each with its place; none on a mixer's tab.
fn slot_tiles(reader: &UiDescriptionReader) -> Vec<(Focus, TabTile)> {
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

/// FX 1's Chorus dragged onto FX 3 shows the Chorus on the pointer, FX 1 as where it came from and FX 3 outlined; let
/// go, FX 1 is empty and FX 3 has the Chorus, the cursor on FX 3, whose settings an instrument's page then shows; one
/// undo step puts it back.
fn assert_slot_moves(reader: &mut UiDescriptionReader) {
    choose_effect(reader, FIRST_SLOT, CHORUS);
    let before = every_effect(reader);
    let (from, onto) = (FIRST_SLOT, THIRD_SLOT);
    let (from_place, onto_place) = (slot(reader, from), slot(reader, onto));
    let letting_go = reader.carry_place(&from_place, &onto_place).expect("both slots are shown");
    assert_eq!(reader.dragged().map(|drag| drag.name.clone()), Some(CHORUS.to_string()));
    assert_eq!(reader.drag_from(), Some(from_place.clone()));
    assert_eq!(reader.landing(), Some((onto_place.clone(), LandingKind::Onto)));
    reader.send(letting_go);
    let moved = (effect_of(reader, from), effect_of(reader, onto));
    assert_eq!(moved, (EMPTY.to_string(), CHORUS.to_string()));
    assert_eq!(reader.cursor(), Some(onto_place), "the cursor on the slot it landed on");
    let shown = heads(reader).iter().filter_map(head_of).any(|(number, ..)| number == onto);
    assert!(shown, "its settings are shown");
    reader.send(choose(Command::Undo));
    assert_eq!(every_effect(reader), before, "one undo step");
}

#[test]
fn an_instruments_slot_dragged_onto_an_empty_one_moves_there_as_one_undo_step() {
    assert_slot_moves(&mut on_instrument());
}

#[test]
fn a_mixers_slot_dragged_onto_an_empty_one_moves_there_as_one_undo_step() {
    assert_slot_moves(&mut on_first_mixer());
}

/// FX 1's Chorus, bypassed, dropped on FX 2's MultiTap swaps places with it: FX 1 has the MultiTap and FX 2 the Chorus,
/// still bypassed; one undo step puts both back.
#[test]
fn a_slot_dropped_on_one_with_an_effect_swaps_places_with_it() {
    let mut reader = on_instrument();
    choose_effect(&mut reader, FIRST_SLOT, CHORUS);
    assert!(reader.click(MSG_BYPASS_LABEL, UiClickCount::Single), "FX 1's Bypass is shown");
    reader.press(Key::Space);
    choose_effect(&mut reader, SECOND_SLOT, ECHOES);
    let before = every_effect(&reader);
    let (from, onto) = (FIRST_SLOT, SECOND_SLOT);
    drag_slot(&mut reader, from, onto);
    assert_eq!(
        (effect_of(&reader, from), effect_of(&reader, onto)),
        (ECHOES.to_string(), CHORUS.to_string())
    );
    assert!(is_bypassed(&reader), "the Chorus, shown now, is still bypassed");
    let first = slot(&reader, from);
    assert!(reader.click_place(&first, UiClickCount::Single));
    assert!(!is_bypassed(&reader), "the MultiTap is not");
    reader.send(choose(Command::Undo));
    assert_eq!(every_effect(&reader), before, "one undo step");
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

/// Whether the Bypass of the slot whose tile is chosen is on.
fn is_bypassed(reader: &UiDescriptionReader) -> bool {
    let control = reader.field(MSG_BYPASS_LABEL).map(|field| field.control.clone());
    control == Some(UiFieldControl::Toggle { is_on: true })
}

/// The place of the first Bypass the page shows, FX 1's where it holds an effect.
fn first_bypass(reader: &UiDescriptionReader) -> Focus {
    let fields = reader.details().map(|page| page.fields().cloned().collect::<Vec<_>>());
    let bypass =
        fields.unwrap_or_default().into_iter().find(|field| field.label == MSG_BYPASS_LABEL);
    Focus::Field(bypass.and_then(|field| field.id().cloned()).expect("a Bypass is shown"))
}

/// A slot dragged over its own block shows nothing where it would land and let go there changes nothing; ESC puts a
/// drag back; an empty slot is not dragged.
#[test]
fn a_slot_let_go_on_itself_or_put_back_changes_nothing_and_an_empty_slot_is_not_dragged() {
    let mut reader = on_instrument();
    choose_effect(&mut reader, FIRST_SLOT, CHORUS);
    let before = every_effect(&reader);
    let (first, third) = (slot(&reader, FIRST_SLOT), slot(&reader, THIRD_SLOT));
    let letting_go = reader.carry_place(&first, &first_bypass(&reader)).expect("the slot is shown");
    assert!(reader.dragged().is_some_and(|drag| drag.landing.is_none()), "nothing outlined");
    reader.send(letting_go);
    assert_eq!(every_effect(&reader), before, "let go on its own block");
    let letting_go = reader.carry_place(&first, &third).expect("both slots are shown");
    reader.press(Key::Escape);
    assert!(reader.dragged().is_none(), "ESC puts the drag back");
    reader.send(letting_go);
    assert_eq!(every_effect(&reader), before, "letting go after ESC moves nothing");
    let empty = slot(&reader, SECOND_SLOT);
    reader.carry_place(&empty, &third).expect("both slots are shown");
    assert!(reader.dragged().is_none(), "an empty slot is not dragged");
}
