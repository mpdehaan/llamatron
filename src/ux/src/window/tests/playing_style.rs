// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The playing style of a track, by clicks and keys, in the window that the button Style of the track's page opens: it
//! shows no Tuning over the Guitar, which has its own; it stays as it was with another preset or another instrument; and
//! a style with a tuning tunes the Guitar.

use llamatron_model::commands::command::Command;
use llamatron_model::objects::generators::accompaniment::{MSG_TAB_LABEL, MSG_TUNING_LABEL};
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{MSG_AS_WRITTEN_BAR, MSG_FOLK_STRUM_BAR, MSG_OPEN_G_STRUM};
use llamatron_strings::synths::MSG_PART_TYPE_LABEL;

use crate::testing::constants::{PRESET_FIELD, TEST_TRACK, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::tests::presets::choose_in;

/// The Guitar and an instrument that no hand frets, as Type's picker names them, and one of the Guitar's presets.
const GUITAR: &str = "Guitar";
const BASIC: &str = "Basic";
const OTHER_PRESET: &str = "Electric: Bridge, light strings";
/// The Guitar's tuning with the style of an open G chosen, as its Tuning shows it.
const OPEN_G: &str = "open G";

/// The page of the tests' track with the Guitar as its instrument.
fn on_guitar() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    reader.open_instrument(TEST_TRACK);
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, GUITAR);
    reader
}

/// What a person reads or does in the window Style, which is closed after.
fn in_style_window<T>(
    reader: &mut UiDescriptionReader,
    act: impl FnOnce(&mut UiDescriptionReader) -> T,
) -> T {
    reader.click_placed_button(Command::Style);
    let result = act(reader);
    reader.press(Key::Escape);
    result
}

fn choose_style(reader: &mut UiDescriptionReader, style: &str) {
    in_style_window(reader, |window| choose_in(window, PRESET_FIELD, style));
}

fn shown_style(reader: &mut UiDescriptionReader) -> String {
    in_style_window(reader, |window| window.value(PRESET_FIELD).to_string())
}

/// The tuning that the window Style shows; none where it shows no Tuning.
fn styles_tuning(reader: &mut UiDescriptionReader) -> Option<String> {
    in_style_window(reader, |window| {
        window.is_shown(MSG_TUNING_LABEL).then(|| window.value(MSG_TUNING_LABEL).to_string())
    })
}

fn is_button_lit(reader: &UiDescriptionReader) -> bool {
    reader.lit_buttons().iter().any(|title| title == MSG_TAB_LABEL)
}

/// The style is the track's, so a preset of the Guitar and another instrument leave it as it is, lit and with the tuning
/// that it played in.
#[test]
fn a_tracks_style_stays_with_another_preset_and_on_another_instrument() {
    let mut reader = on_guitar();
    let starting_tuning = reader.value(MSG_TUNING_LABEL).to_string();
    assert!(!is_button_lit(&reader), "until a style is chosen");
    choose_style(&mut reader, MSG_FOLK_STRUM_BAR);
    assert!(is_button_lit(&reader));
    assert_eq!(styles_tuning(&mut reader), None, "the Guitar has its own");
    choose_in(&mut reader, PRESET_FIELD, OTHER_PRESET);
    assert_eq!(shown_style(&mut reader), MSG_FOLK_STRUM_BAR, "with another preset");
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, BASIC);
    assert!(is_button_lit(&reader));
    assert_eq!(styles_tuning(&mut reader), Some(starting_tuning));
    assert_eq!(shown_style(&mut reader), MSG_FOLK_STRUM_BAR, "on another instrument");
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, GUITAR);
    assert_eq!(shown_style(&mut reader), MSG_FOLK_STRUM_BAR, "on the Guitar again");
}

#[test]
fn a_style_with_a_tuning_tunes_the_guitar_and_one_undo_takes_back_both() {
    let mut reader = on_guitar();
    let starting_tuning = reader.value(MSG_TUNING_LABEL).to_string();
    assert_ne!(starting_tuning, OPEN_G);
    choose_style(&mut reader, MSG_OPEN_G_STRUM);
    assert_eq!(reader.value(MSG_TUNING_LABEL), OPEN_G);
    reader.press(UNDO_KEY);
    assert_eq!(reader.value(MSG_TUNING_LABEL), starting_tuning);
    assert_eq!(shown_style(&mut reader), MSG_AS_WRITTEN_BAR);
}
