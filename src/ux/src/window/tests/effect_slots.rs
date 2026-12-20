// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The four effect slots of an instrument's FX tab and of a mixer's tab, as a person uses them: FX 1 and FX 2 above,
//! FX 3 and FX 4 below; a slot dragged onto another takes its place, the two swapping, as one undo step.

use llamatron_model::addresses::effect_moves::EFFECT_BLOCKS;
use llamatron_model::addresses::sound_addresses::SoundOwner;
use llamatron_model::commands::command::Command;
use llamatron_session::dragging::LandingKind;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::labels::{PageName, MSG_INSTRUMENT_SIDE};
use llamatron_strings::synths::{MSG_BYPASS_LABEL, MSG_FX_TAB};

use crate::description::details::{UiColumnGroupDescription, UiFieldControl, UiFieldDescription};
use crate::testing::constants::TEST_TRACK;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::choose;

/// The effects the tests put in slots, as their pickers show them, and what an empty slot shows.
const CHORUS: &str = "Chorus";
const ECHOES: &str = "MultiTap";
const SHELF_EQ: &str = "Shelf EQ";
/// The Shelf EQ's second column and its last field.
const HIGH_SHELF: &str = "HIGH SHELF";
const SLOPE: &str = "Slope";
const EMPTY: &str = "(empty)";
/// How many slots stand side by side in a row.
const SLOTS_A_ROW: usize = 2;
/// The slots the tests use, by their numbers from 1.
const FIRST_SLOT: usize = 1;
const SECOND_SLOT: usize = 2;
const THIRD_SLOT: usize = 3;

/// The place of a slot's FX field, by its number from 1, its slot's owner and the field's description.
fn head_of(field: &UiFieldDescription) -> Option<(usize, SoundOwner, Focus)> {
    let place = Focus::Field(field.id()?.clone());
    let (owner, number) = place.effect_block_head_of()?;
    Some((number, owner.clone(), place.clone()))
}

/// The FX fields the page shows, FX 1 first.
fn heads(reader: &UiDescriptionReader) -> Vec<UiFieldDescription> {
    let fields = reader.details().map(|page| page.fields().cloned().collect::<Vec<_>>());
    let mut heads: Vec<UiFieldDescription> =
        fields.unwrap_or_default().into_iter().filter(|field| head_of(field).is_some()).collect();
    heads.sort_by_key(|field| head_of(field).map(|(number, ..)| number));
    heads
}

/// The FX label of a slot, by its number from 1.
fn slot_label(reader: &UiDescriptionReader, number: usize) -> String {
    heads(reader).get(number - 1).map(|field| field.label.clone()).unwrap_or_default()
}

/// What a slot shows it holds, by its number from 1.
fn held(reader: &UiDescriptionReader, number: usize) -> String {
    heads(reader).get(number - 1).map(|field| field.value_text.clone()).unwrap_or_default()
}

/// What every slot shows it holds, FX 1 first.
fn every_held(reader: &UiDescriptionReader) -> Vec<String> {
    heads(reader).into_iter().map(|field| field.value_text).collect()
}

/// The place of a slot's FX field, by its number from 1.
fn slot(reader: &UiDescriptionReader, number: usize) -> Focus {
    let place = heads(reader).get(number - 1).and_then(head_of).map(|(_, _, place)| place);
    place.expect("the slot is shown")
}

/// A slot's effect chosen in its picker, by its name as the picker shows it.
fn choose_effect(reader: &mut UiDescriptionReader, number: usize, effect: &str) {
    let label = slot_label(reader, number);
    assert!(reader.click(&label, UiClickCount::Single), "{label} is shown");
    assert!(reader.click_subwindow_row(effect), "the picker offers {effect}");
}

/// The tests' track's Instrument side on its FX tab.
fn on_instruments_fx_tab() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_TRACK, UiClickCount::Double), "the track opens");
    assert!(reader.click(MSG_INSTRUMENT_SIDE, UiClickCount::Single));
    assert!(reader.click(MSG_FX_TAB, UiClickCount::Single));
    reader
}

/// The mixers' page on the first submixer's tab.
fn on_first_mixer() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click_mode(PageName::MIXERS), "the Mixers mode is shown");
    let first = reader.sidebar_rows().first().cloned().expect("the sidebar lists the mixers");
    assert!(reader.click(&first, UiClickCount::Single), "the first mixer's page opens");
    reader
}

/// The FX labels each row of the page's groups shows, row by row.
fn slot_rows(reader: &UiDescriptionReader) -> Vec<Vec<String>> {
    let groups = reader.details().map(|page| page.groups.clone()).unwrap_or_default();
    let row = |group: &UiColumnGroupDescription| {
        let fields = group.columns.iter().flat_map(|column| &column.fields);
        fields.filter(|field| head_of(field).is_some()).map(|field| field.label.clone()).collect()
    };
    groups.iter().map(row).filter(|row: &Vec<String>| !row.is_empty()).collect()
}

/// Four slots stand two by two, FX 1 and FX 2 above FX 3 and FX 4.
fn assert_two_by_two(reader: &UiDescriptionReader) {
    let labels: Vec<String> = heads(reader).into_iter().map(|field| field.label).collect();
    assert_eq!(labels.len(), EFFECT_BLOCKS, "{labels:?}");
    let rows: Vec<Vec<String>> = labels.chunks(SLOTS_A_ROW).map(<[String]>::to_vec).collect();
    assert_eq!(slot_rows(reader), rows);
}

/// An instrument's FX tab shows its four slots two by two, those it never chose empty; and so does a mixer's tab.
#[test]
fn four_effect_slots_stand_two_by_two_on_an_instruments_fx_tab_and_a_mixers() {
    let reader = on_instruments_fx_tab();
    assert_two_by_two(&reader);
    assert_eq!(held(&reader, EFFECT_BLOCKS), EMPTY, "the last slot starts empty");
    let reader = on_first_mixer();
    assert_two_by_two(&reader);
}

/// FX 1's Chorus dragged onto FX 3 shows the Chorus on the pointer, FX 1 as where it came from and FX 3 outlined; let
/// go, FX 1 is empty and FX 3 holds the Chorus, the cursor on FX 3; one undo step puts it back.
fn assert_slot_moves(reader: &mut UiDescriptionReader) {
    choose_effect(reader, FIRST_SLOT, CHORUS);
    let before = every_held(reader);
    let (from, onto) = (FIRST_SLOT, THIRD_SLOT);
    let (from_place, onto_place) = (slot(reader, from), slot(reader, onto));
    let letting_go = reader.carry_place(&from_place, &onto_place).expect("both slots are shown");
    assert_eq!(reader.dragged().map(|drag| drag.name.clone()), Some(CHORUS.to_string()));
    assert_eq!(reader.drag_from(), Some(from_place.clone()));
    assert_eq!(reader.landing(), Some((onto_place.clone(), LandingKind::Onto)));
    reader.send(letting_go);
    assert_eq!((held(reader, from), held(reader, onto)), (EMPTY.to_string(), CHORUS.to_string()));
    assert_eq!(reader.cursor(), Some(onto_place), "the cursor on the slot it landed on");
    reader.send(choose(Command::Undo));
    assert_eq!(every_held(reader), before, "one undo step");
}

#[test]
fn an_instruments_slot_dragged_onto_an_empty_one_moves_there_as_one_undo_step() {
    assert_slot_moves(&mut on_instruments_fx_tab());
}

#[test]
fn a_mixers_slot_dragged_onto_an_empty_one_moves_there_as_one_undo_step() {
    assert_slot_moves(&mut on_first_mixer());
}

/// FX 1's Chorus, bypassed, dropped on FX 2's MultiTap swaps places with it: FX 1 holds the MultiTap and FX 2 the
/// Chorus, still bypassed.
#[test]
fn a_slot_dropped_on_one_holding_an_effect_swaps_places_with_it() {
    let mut reader = on_instruments_fx_tab();
    choose_effect(&mut reader, FIRST_SLOT, CHORUS);
    assert!(reader.click(MSG_BYPASS_LABEL, UiClickCount::Single), "FX 1's Bypass is shown");
    reader.press(Key::Space);
    choose_effect(&mut reader, SECOND_SLOT, ECHOES);
    let (from, onto) = (FIRST_SLOT, SECOND_SLOT);
    let letting_go = reader.carry_place(&slot(&reader, from), &slot(&reader, onto));
    reader.send(letting_go.expect("both slots are shown"));
    assert_eq!(
        (held(&reader, from), held(&reader, onto)),
        (ECHOES.to_string(), CHORUS.to_string())
    );
    assert_eq!(
        bypasses(&reader),
        [false, true],
        "the Chorus keeps its Bypass, the MultiTap its own"
    );
}

/// Whether each slot's Bypass that shows is on, FX 1 first.
fn bypasses(reader: &UiDescriptionReader) -> Vec<bool> {
    let fields: Vec<UiFieldDescription> =
        reader.details().map(|page| page.fields().cloned().collect()).unwrap_or_default();
    let bypass = |field: UiFieldDescription| match field.control {
        UiFieldControl::Toggle { is_on } if field.label == MSG_BYPASS_LABEL => Some(is_on),
        _ => None,
    };
    fields.into_iter().filter_map(bypass).collect()
}

/// The place of the first Bypass the page shows, FX 1's where it holds an effect.
fn first_bypass(reader: &UiDescriptionReader) -> Focus {
    let fields = reader.details().map(|page| page.fields().cloned().collect::<Vec<_>>());
    let bypass =
        fields.unwrap_or_default().into_iter().find(|field| field.label == MSG_BYPASS_LABEL);
    Focus::Field(bypass.and_then(|field| field.id().cloned()).expect("a Bypass is shown"))
}

/// A slot carried over its own block shows nothing where it would land and let go there changes nothing; ESC puts a
/// drag back; an empty slot carries nothing.
#[test]
fn a_slot_let_go_on_itself_or_put_back_changes_nothing_and_an_empty_slot_carries_nothing() {
    let mut reader = on_instruments_fx_tab();
    choose_effect(&mut reader, FIRST_SLOT, CHORUS);
    let before = every_held(&reader);
    let (first, third) = (slot(&reader, FIRST_SLOT), slot(&reader, THIRD_SLOT));
    let letting_go = reader.carry_place(&first, &first_bypass(&reader)).expect("the slot is shown");
    assert!(reader.dragged().is_some_and(|drag| drag.landing.is_none()), "nothing outlined");
    reader.send(letting_go);
    assert_eq!(every_held(&reader), before, "let go on its own block");
    let letting_go = reader.carry_place(&first, &third).expect("both slots are shown");
    reader.press(Key::Escape);
    assert!(reader.dragged().is_none(), "ESC puts the drag back");
    reader.send(letting_go);
    assert_eq!(every_held(&reader), before, "letting go after ESC moves nothing");
    let empty = slot(&reader, SECOND_SLOT);
    reader.carry_place(&empty, &third).expect("both slots are shown");
    assert!(reader.dragged().is_none(), "an empty slot carries nothing");
}

/// The slot whose block the cursor stands in, by its number from 1; none off every slot.
fn cursor_slot(reader: &UiDescriptionReader) -> Option<usize> {
    reader.cursor()?.effect_block().map(|(_, number)| number)
}

/// With a wide Shelf EQ in FX 1, so that FX 4 stands under it, Up from FX 4 goes to FX 2, the slot above it in the
/// grid, and Down from there comes back to FX 4; Down from the Shelf EQ's HIGH SHELF column does not cross to FX 3.
#[test]
fn up_and_down_cross_between_the_slots_above_and_below_each_other() {
    let mut reader = on_instruments_fx_tab();
    choose_effect(&mut reader, FIRST_SLOT, SHELF_EQ);
    choose_effect(&mut reader, SECOND_SLOT, CHORUS);
    let fourth = slot(&reader, EFFECT_BLOCKS);
    assert!(reader.click_place(&fourth, UiClickCount::Single), "FX 4 is shown");
    reader.press(Key::Escape);
    reader.press(Key::Up);
    assert_eq!(cursor_slot(&reader), Some(SECOND_SLOT), "Up from FX 4 reaches FX 2");
    reader.press(Key::Down);
    assert_eq!(reader.cursor(), Some(fourth), "Down comes back to FX 4");
    let high_slope = reader.field_place(Some(HIGH_SHELF), SLOPE);
    assert!(reader.click_place(&high_slope, UiClickCount::Single), "the high shelf is shown");
    if reader.subwindow().is_some() {
        reader.press(Key::Escape);
    }
    reader.press(Key::Down);
    assert_ne!(
        cursor_slot(&reader),
        Some(THIRD_SLOT),
        "a slot's further column does not cross down"
    );
}
