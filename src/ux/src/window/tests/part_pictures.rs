// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pictures of an instrument's parts as its page is used: all of them once the page opens, only what a changed
//! setting moves made again, and none by a key that changes nothing, by the page opened again or by another page.

use std::collections::BTreeMap;

use llamatron_drawing::part_picture::PartPicture;
use llamatron_session::input::key::Key;
use llamatron_strings::synths::MSG_FILTER_TAB;

use crate::testing::constants::{KIT_TRACK, TEST_TRACK};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::instrument_page::open_instrument_tab;

const STEP_UP: Key = Key::Character(']');
const UNDO_KEY: Key = Key::Control('z');
/// The label of a setting of the filter's, whose steps move no picture of another part.
const CUTOFF: &str = "Cutoff";
/// The steps of a key pressed again and again.
const FAST_STEPS: usize = 8;

/// A track's Filter tab with the cursor on the Cutoff, every picture of its instrument arrived.
fn on_cutoff() -> UiDescriptionReader {
    let mut reader = open_instrument_tab(TEST_TRACK, MSG_FILTER_TAB);
    assert!(reader.click(CUTOFF, UiClickCount::Single), "the filter has a Cutoff");
    assert!(reader.wait_for_pictures(), "every picture arrives");
    reader
}

/// How many entries of pictures the window made.
fn made_count(reader: &UiDescriptionReader) -> usize {
    reader.window().part_pictures.made_count()
}

/// The pictures that are other than they were, each by its part and its heading.
fn changed_pictures(
    before: &BTreeMap<String, Vec<PartPicture>>,
    reader: &UiDescriptionReader,
) -> Vec<(String, &'static str)> {
    let mut changed = Vec::new();
    for (part, shown) in reader.part_pictures() {
        let was_shown = |picture: &&PartPicture| {
            before.get(part).is_some_and(|before| before.contains(picture))
        };
        for picture in shown.iter().filter(|picture| !was_shown(picture)) {
            changed.push((part.clone(), picture.heading));
        }
    }
    changed
}

#[test]
fn the_pictures_of_an_instruments_parts_arrive_once_its_page_opens() {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.wait_for_pictures());
    assert!(reader.part_pictures().is_empty(), "Arrange shows none");
    assert_eq!(made_count(&reader), 0, "none is made while another page is shown");
    for track in [TEST_TRACK, KIT_TRACK] {
        let mut reader = UiDescriptionReader::new();
        assert!(reader.open_instrument(track));
        assert!(reader.wait_for_pictures(), "{track}");
        let pictures = reader.part_pictures();
        assert!(pictures.values().any(|shown| !shown.is_empty()), "{track}: {pictures:?}");
    }
}

#[test]
fn a_changed_setting_makes_again_only_the_picture_it_moves() {
    let mut reader = on_cutoff();
    let (before, made) = (reader.part_pictures().clone(), made_count(&reader));
    let value = reader.value(CUTOFF).map(str::to_string);

    reader.press(STEP_UP);
    assert_ne!(reader.value(CUTOFF).map(str::to_string), value, "the value shows at once");
    assert!(reader.wait_for_pictures());
    let changed = changed_pictures(&before, &reader);
    let (part, _) = changed.first().expect("the Cutoff moves a picture");
    assert!(changed.iter().all(|(other, _)| other == part), "the filter's alone: {changed:?}");
    let moved = changed.len();
    assert_eq!(made_count(&reader) - made, moved, "none is made but {changed:?}");

    reader.press(UNDO_KEY);
    assert!(reader.wait_for_pictures());
    assert_eq!(made_count(&reader) - made, moved, "undo finds the pictures made before");
    assert_eq!(changed_pictures(&before, &reader), Vec::new());
}

/// Steps that do not wait for their pictures end with the pictures of the last value, as steps that wait do.
#[test]
fn fast_steps_end_with_the_pictures_of_the_last_value() {
    let mut fast = on_cutoff();
    let mut waiting = on_cutoff();
    for _ in 0..FAST_STEPS {
        fast.press(STEP_UP);
        waiting.press(STEP_UP);
        assert!(waiting.wait_for_pictures());
    }
    assert!(fast.wait_for_pictures());
    assert_eq!(changed_pictures(waiting.part_pictures(), &fast), Vec::new());
    assert!(made_count(&fast) <= made_count(&waiting), "none is made that no step asked for");
}

#[test]
fn an_arrow_makes_no_picture() {
    let mut reader = on_cutoff();
    let made = made_count(&reader);
    for arrow in [Key::Down, Key::Up, Key::Right, Key::Left] {
        reader.press(arrow);
        assert!(reader.wait_for_pictures());
    }
    assert_eq!(made_count(&reader), made);
}

#[test]
fn the_page_opened_again_makes_no_picture() {
    let mut reader = on_cutoff();
    let (before, made) = (reader.part_pictures().clone(), made_count(&reader));
    reader.press(Key::Escape);
    assert!(reader.wait_for_pictures());
    assert!(reader.open_instrument(TEST_TRACK), "ESC goes back to Arrange");
    assert!(reader.wait_for_pictures());
    assert_eq!(made_count(&reader), made);
    assert_eq!(changed_pictures(&before, &reader), Vec::new());
}
