// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A track's Instrument side: a kit's voices' names on its Oscillators tab, the voice the cursor goes to chosen with its
//! settings beside, ENTER renaming it and `Bksp` giving back its slot's name; and Reset part putting back the part under
//! the cursor after asking.

use llamatron_session::drawing::PICKED_MARK;
use llamatron_strings::labels::MSG_INSTRUMENT_SIDE;
use llamatron_strings::messages::MSG_RESET_QUESTION;
use llamatron_strings::synths::{MSG_FILTER_TAB, MSG_INSTRUMENT_SETTINGS_TAB, MSG_OSCILLATORS_TAB};
use llamatron_strings::{fill, named};

use crate::description::details::{UiFieldControl, UiFieldDescription, UiFieldEdit};
use crate::description::subwindow::UiSubwindowDescription;
use crate::keys::constants::{BACKSPACE, CTRL_Z, ENTER, R, RIGHT_BRACKET};
use crate::testing::constants::{CHOSEN_VOICE, KIT_TRACK, RENAMED_VOICE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::cursor_place::UiCursorPlace;
use crate::window::input::UiClickCount;

/// A voice's name as the page shows it, and its mark.
struct UiShownVoice {
    name: String,
    mark: String,
}

/// The kit's voices' names as the page shows them, in the kit's order.
fn voices(reader: &UiDescriptionReader) -> Vec<UiShownVoice> {
    let is_voice =
        |field: &&UiFieldDescription| matches!(field.edit, Some(UiFieldEdit::KitVoice { .. }));
    let shown = |field: &UiFieldDescription| UiShownVoice {
        name: field.label.clone(),
        mark: field.value_text.clone(),
    };
    let page = reader.details();
    page.map(|page| page.fields().filter(is_voice).map(shown).collect()).unwrap_or_default()
}

/// The chosen voice's name as the page shows it.
fn chosen_name(reader: &UiDescriptionReader) -> String {
    voices(reader).swap_remove(CHOSEN_VOICE - 1).name
}

/// The headings of the page's columns.
fn headings(reader: &UiDescriptionReader) -> Vec<String> {
    let groups = reader.details().map(|page| page.groups.clone()).unwrap_or_default();
    let columns = groups.into_iter().flat_map(|group| group.columns);
    columns.filter_map(|column| column.heading).collect()
}

/// The title of the dialog open.
fn dialog_title(reader: &UiDescriptionReader) -> Option<String> {
    match reader.subwindow()? {
        UiSubwindowDescription::Open { title, .. } => Some(title.clone()),
        _ => None,
    }
}

/// A track's Instrument side opened on a tab, by clicks.
fn open_instrument_tab(track: &str, tab: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(track, UiClickCount::Double), "the track opens");
    assert!(reader.click(MSG_INSTRUMENT_SIDE, UiClickCount::Single));
    assert!(reader.click(tab, UiClickCount::Single));
    reader
}

/// The text in the box the open dialog types in.
fn box_text(reader: &UiDescriptionReader) -> Option<String> {
    match reader.subwindow()? {
        UiSubwindowDescription::Open { text_box: Some(text_box), .. } => {
            Some(text_box.text.clone())
        }
        _ => None,
    }
}

#[test]
fn a_kits_voice_is_chosen_by_the_cursor_renamed_by_enter_and_given_back_its_name_by_backspace() {
    let mut reader = open_instrument_tab(KIT_TRACK, MSG_OSCILLATORS_TAB);
    let mark = PICKED_MARK.trim_end();
    let first = voices(&reader).first().map(|voice| voice.mark.clone());
    assert_eq!(first.as_deref(), Some(mark), "the first voice is chosen as the page opens");

    let slot_name = chosen_name(&reader);
    assert!(reader.click(&slot_name, UiClickCount::Single));
    let marked: Vec<String> = voices(&reader)
        .into_iter()
        .filter(|voice| voice.mark == mark)
        .map(|voice| voice.name)
        .collect();
    assert_eq!(marked, vec![slot_name.clone()], "the voice clicked is chosen alone");
    assert!(headings(&reader).contains(&slot_name.to_uppercase()), "its settings stand beside");

    reader.press(ENTER);
    assert_eq!(box_text(&reader), Some(slot_name.clone()), "ENTER opens a box holding its name");
    assert!(reader.type_in_box(RENAMED_VOICE));
    reader.press(ENTER);
    assert_eq!(chosen_name(&reader), RENAMED_VOICE);
    let on_name = |place: Option<UiCursorPlace>| match place {
        Some(UiCursorPlace::Field(name)) => name.label,
        _ => String::new(),
    };
    assert_eq!(on_name(reader.cursor()), RENAMED_VOICE, "the cursor follows the name");
    assert!(headings(&reader).contains(&RENAMED_VOICE.to_uppercase()));

    reader.press(BACKSPACE);
    assert_eq!(chosen_name(&reader), slot_name, "Bksp gives back the slot's name");
    assert_eq!(on_name(reader.cursor()), slot_name);
    reader.press(CTRL_Z);
    assert_eq!(chosen_name(&reader), RENAMED_VOICE, "undo brings the typed name back");
}

#[test]
fn reset_part_asks_then_puts_back_the_part_under_the_cursor_and_undo_brings_it_back() {
    let mut reader = open_instrument_tab(TEST_TRACK, MSG_FILTER_TAB);
    let gauge = reader.details().and_then(|page| {
        let mut gauges =
            page.fields().filter(|field| matches!(field.control, UiFieldControl::Gauge { .. }));
        gauges.next().map(|field| field.label.clone())
    });
    let gauge = gauge.expect("the Filter tab has a gauge");
    assert!(reader.click(&gauge, UiClickCount::Single));
    reader.press(RIGHT_BRACKET);
    let stepped = reader.value(&gauge).map(str::to_string);
    reader.press(R);
    let asked = named(MSG_RESET_QUESTION, &[(fill::WHAT, MSG_FILTER_TAB.into())]);
    assert_eq!(dialog_title(&reader), Some(asked), "R asks first, naming the part");
    reader.press(ENTER);
    let reset = reader.value(&gauge).map(str::to_string);
    assert_ne!(reset, stepped, "the part is put back");
    reader.press(R);
    reader.press(ENTER);
    assert_eq!(
        reader.value(&gauge).map(str::to_string),
        reset,
        "put back, it stays as its type starts"
    );
    // A reset that changes nothing makes no step of the set's history, so one undo gives back the stepped value.
    reader.press(CTRL_Z);
    assert_eq!(reader.value(&gauge).map(str::to_string), stepped, "undo brings the part back");

    assert!(reader.click(MSG_INSTRUMENT_SETTINGS_TAB, UiClickCount::Single));
    let own =
        reader.details().and_then(|page| page.fields().next().map(|field| field.label.clone()));
    assert!(reader.click(&own.expect("the instrument has settings"), UiClickCount::Single));
    reader.press(R);
    assert_eq!(
        dialog_title(&reader),
        None,
        "the instrument's own settings are no part to put back"
    );
}

#[test]
fn reset_part_on_a_kits_voice_gives_it_back_as_its_slot_starts() {
    let mut reader = open_instrument_tab(KIT_TRACK, MSG_OSCILLATORS_TAB);
    let slot_name = chosen_name(&reader);
    assert!(reader.click(&slot_name, UiClickCount::Single));
    reader.press(ENTER);
    assert!(reader.type_in_box(RENAMED_VOICE));
    reader.press(ENTER);
    reader.press(R);
    let asked = named(MSG_RESET_QUESTION, &[(fill::WHAT, RENAMED_VOICE.into())]);
    assert_eq!(dialog_title(&reader), Some(asked));
    reader.press(ENTER);
    assert_eq!(chosen_name(&reader), slot_name, "the voice is as its slot starts, its name too");
}
