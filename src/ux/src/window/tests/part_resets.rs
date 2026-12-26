// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Reset part on a track's Instrument page covers the box it is asked in: what the sound has there, and nothing that
//! another box shows; one undo gives it back.

use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::messages::MSG_RESET_QUESTION;
use llamatron_strings::shown::percent;
use llamatron_strings::synths::{
    MSG_AMP_TAB, MSG_FILTER_SHARING_LABEL, MSG_FILTER_TAB, MSG_OUTPUT_TAB, MSG_PAN_LABEL,
    MSG_PART_TYPE_LABEL, MSG_VOLUME_LABEL,
};
use llamatron_strings::{fill, named};

use crate::testing::constants::{TEST_TRACK, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::instrument_page::{open_instrument_tab, RESET_PART_KEY};
use crate::window::tests::part_types::{on_a_tuned_oh3, tune};
use crate::window::tests::presets::{choose_in, own_sound};

const RESPONSE: &str = "Response";
/// A synth whose notes can share a filter.
const PLAYS_CHORDS: &str = "Ultrasawrus";
/// The Volume a sound starts at, in percent.
const STARTING_VOLUME: i64 = 90;

/// What a tab's box shows of a setting.
fn shown(reader: &mut UiDescriptionReader, tab: &str, label: &str) -> String {
    assert!(reader.click(tab, UiClickCount::Single), "the page shows {tab}");
    reader.value(label).unwrap_or_else(|| panic!("{tab} shows {label}")).to_string()
}

/// The cursor put on a field of a tab's box by a click, the dropdown it opens closed.
fn put_cursor(reader: &mut UiDescriptionReader, tab: &str, label: &str) {
    assert!(reader.click(tab, UiClickCount::Single), "the page shows {tab}");
    let id = reader.field(label).and_then(|field| field.id().cloned());
    let place = Focus::Field(id.unwrap_or_else(|| panic!("{tab} shows {label}")));
    assert!(reader.click_place(&place, UiClickCount::Single));
    if reader.is_subwindow_open() {
        reader.press(Key::Escape);
    }
}

/// R pressed on a field of a tab's box: the question names what it resets, and ENTER answers it.
fn reset(reader: &mut UiDescriptionReader, (tab, label): (&str, &str), what: &str) {
    put_cursor(reader, tab, label);
    reader.press(RESET_PART_KEY);
    let asked = named(MSG_RESET_QUESTION, &[(fill::WHAT, what.into())]);
    assert_eq!(reader.subwindow_title(), Some(asked.as_str()));
    reader.press(Key::Enter);
}

/// An instrument whose Amp, Volume and Pan are changed by hand.
fn with_a_tuned_output() -> UiDescriptionReader {
    let mut reader = on_a_tuned_oh3();
    tune(&mut reader, MSG_AMP_TAB, RESPONSE);
    tune(&mut reader, MSG_OUTPUT_TAB, MSG_VOLUME_LABEL);
    tune(&mut reader, MSG_OUTPUT_TAB, MSG_PAN_LABEL);
    reader
}

#[test]
fn reset_part_in_the_amps_box_leaves_volume() {
    let mut reader = with_a_tuned_output();
    let before = own_sound(&reader);
    let volume = shown(&mut reader, MSG_OUTPUT_TAB, MSG_VOLUME_LABEL);
    let response = shown(&mut reader, MSG_AMP_TAB, RESPONSE);
    reset(&mut reader, (MSG_AMP_TAB, MSG_PART_TYPE_LABEL), MSG_AMP_TAB);
    assert_ne!(shown(&mut reader, MSG_AMP_TAB, RESPONSE), response);
    assert_eq!(shown(&mut reader, MSG_OUTPUT_TAB, MSG_VOLUME_LABEL), volume);
    reader.press(UNDO_KEY);
    assert_eq!(own_sound(&reader), before, "one undo");
}

#[test]
fn reset_part_on_volume_puts_it_back_alone() {
    let mut reader = with_a_tuned_output();
    let before = own_sound(&reader);
    let pan = shown(&mut reader, MSG_OUTPUT_TAB, MSG_PAN_LABEL);
    let response = shown(&mut reader, MSG_AMP_TAB, RESPONSE);
    reset(&mut reader, (MSG_OUTPUT_TAB, MSG_VOLUME_LABEL), MSG_VOLUME_LABEL);
    assert_eq!(shown(&mut reader, MSG_OUTPUT_TAB, MSG_VOLUME_LABEL), percent(STARTING_VOLUME));
    assert_eq!(shown(&mut reader, MSG_OUTPUT_TAB, MSG_PAN_LABEL), pan, "the instrument's own");
    assert_eq!(shown(&mut reader, MSG_AMP_TAB, RESPONSE), response);
    reader.press(UNDO_KEY);
    assert_eq!(own_sound(&reader), before, "one undo");
}

#[test]
fn reset_part_in_the_filters_box_puts_filter_sharing_back() {
    let sharing = (MSG_FILTER_TAB, MSG_FILTER_SHARING_LABEL);
    let mut reader = open_instrument_tab(TEST_TRACK, sharing.0);
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, PLAYS_CHORDS);
    let starting = shown(&mut reader, sharing.0, sharing.1);
    put_cursor(&mut reader, sharing.0, sharing.1);
    for step in ['[', ']'] {
        if shown(&mut reader, sharing.0, sharing.1) == starting {
            put_cursor(&mut reader, sharing.0, sharing.1);
            reader.press(Key::Character(step));
        }
    }
    let before = own_sound(&reader);
    assert_ne!(shown(&mut reader, sharing.0, sharing.1), starting);
    reset(&mut reader, sharing, MSG_FILTER_TAB);
    assert_eq!(shown(&mut reader, sharing.0, sharing.1), starting);
    reader.press(UNDO_KEY);
    assert_eq!(own_sound(&reader), before, "one undo");
}
