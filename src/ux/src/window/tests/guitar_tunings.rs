// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tunings of a guitar's open strings, chosen by clicks on the Guitar's page and on an Accompaniment's: the same
//! list in both, a bass's own in the Guitar's Bass mode, and each choice shown again by the set saved and opened.

use llamatron_document::Document;
use llamatron_model::objects::generators::accompaniment::MSG_TUNING_LABEL;
use llamatron_model::objects::generators::constants::generators::ACCOMPANIMENT;
use llamatron_model::objects::setlist::Setlist;
use llamatron_strings::synths::MSG_PART_TYPE_LABEL;
use llamatron_synthesis::synth::oscillators::guitar::constants::STANDARD;

use crate::testing::constants::TEST_TRACK;
use crate::testing::live_pages::{reader_on_generator, reader_on_generator_of};
use crate::testing::{test_window, window_on, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::presets::choose_in;
use crate::window::UiWindow;

/// The Guitar as Type's picker names it, its tab with its tuning, its Mode's label, and the mode that is a bass.
const GUITAR: &str = "Guitar";
const HARDWARE: &str = "Hardware";
const MODE: &str = "Mode";
const BASS: &str = "Bass";
/// A guitar's tunings and a bass's, in the order of their lists.
const GUITAR_TUNINGS: [&str; 10] = [
    "DADGAD",
    "drop C",
    "drop C sharp",
    "drop D",
    "half step down",
    "open D",
    "open E",
    "open G",
    STANDARD,
    "whole step down",
];
const BASS_TUNINGS: [&str; 4] = [
    "4-string (E A D G)",
    "4-string drop D (D A D G)",
    "4-string half step down (Eb Ab Db Gb)",
    "5-string (B E A D G)",
];

/// The tests' track's Instrument page in a window.
fn on_instrument(window: UiWindow) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    reader
}

/// The tests' track's Instrument page in a window, on the Guitar's Hardware tab.
fn on_hardware(window: UiWindow) -> UiDescriptionReader {
    let mut reader = on_instrument(window);
    assert!(reader.click(HARDWARE, UiClickCount::Single), "{HARDWARE} is a name on the page");
    reader
}

/// The set of a window as it is saved and opened again, in a window of its own.
fn opened_again(reader: &UiDescriptionReader) -> UiWindow {
    let written = reader.window().session.document.file_text();
    let read = Setlist::read_text(&written).expect("a saved set reads");
    window_on(Document::new(read, None))
}

/// Checks that Tuning offers some tunings in order, shows each once it is chosen, and shows it again on its page of the
/// set saved and opened.
fn check_tunings(
    reader: &mut UiDescriptionReader,
    tunings: &[&str],
    on_page: impl Fn(UiWindow) -> UiDescriptionReader,
) {
    for tuning in tunings {
        assert!(reader.click(MSG_TUNING_LABEL, UiClickCount::Single), "Tuning's list opens");
        assert_eq!(reader.subwindow_rows(), tunings);
        assert!(reader.click_subwindow_row(tuning), "{tuning} is offered");
        assert_eq!(reader.value(MSG_TUNING_LABEL), Some(*tuning));
        let opened = on_page(opened_again(reader));
        assert_eq!(opened.value(MSG_TUNING_LABEL), Some(*tuning), "saved and opened");
    }
}

#[test]
fn each_tuning_chosen_on_the_guitars_page_is_shown_saved_and_opened() {
    let mut reader = on_instrument(test_window());
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, GUITAR);
    assert!(reader.click(HARDWARE, UiClickCount::Single), "{HARDWARE} is a name on the page");
    check_tunings(&mut reader, &GUITAR_TUNINGS, on_hardware);
    assert!(reader.click(MODE, UiClickCount::Single), "Mode's list opens");
    assert!(reader.click_subwindow_row(BASS), "{BASS} is offered");
    check_tunings(&mut reader, &BASS_TUNINGS, on_hardware);
}

#[test]
fn each_tuning_chosen_on_an_accompaniments_page_is_shown_saved_and_opened() {
    let mut reader = reader_on_generator(ACCOMPANIMENT);
    let on_page = |window| reader_on_generator_of(window, ACCOMPANIMENT);
    check_tunings(&mut reader, &GUITAR_TUNINGS, on_page);
}
