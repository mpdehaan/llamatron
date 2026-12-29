// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Fades tab of a pattern's page: the Apply of its fade in and of its fade out, each on its own.

use llamatron_session::input::key::Key;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_strings::labels::{
    MSG_APPLY_RAMP_PART, MSG_EACH_TIME_FADE_APPLY, MSG_FADES_TAB, MSG_FADE_IN_HEADING,
    MSG_FADE_OUT_HEADING, MSG_ONCE_FADE_APPLY,
};

use crate::testing::{field_named, test_window, UiDescriptionReader};
use crate::window::input::UiClickCount;

/// The key that steps a value up.
const STEP_UP: Key = Key::Character(']');
/// A melodic pattern of the tests' set.
const MELODIC_PATTERN: &str = "verse tune";

/// The reader on a melodic pattern's page.
fn on_pattern_page() -> UiDescriptionReader {
    let mut window = test_window();
    assert!(window.open(PageAddress::pattern(MELODIC_PATTERN)));
    UiDescriptionReader::of(window)
}

/// A pattern's fade plays once where Apply is left alone, and `]` on Apply chooses each time, the fade out's Apply
/// left as it was.
#[test]
fn apply_offers_once_and_each_time_for_each_fade_on_its_own() {
    let mut reader = on_pattern_page();
    assert!(reader.click(MSG_FADES_TAB, UiClickCount::Single));
    let apply = |reader: &UiDescriptionReader, heading: &str| {
        let details = reader.details()?;
        let id = field_named(details, Some(heading), MSG_APPLY_RAMP_PART)?;
        details.fields().find(|field| field.id() == Some(&id)).map(|field| field.value_text.clone())
    };
    assert_eq!(apply(&reader, MSG_FADE_IN_HEADING).as_deref(), Some(MSG_ONCE_FADE_APPLY));
    let place = reader.field_place(Some(MSG_FADE_IN_HEADING), MSG_APPLY_RAMP_PART);
    assert!(reader.move_to(MSG_APPLY_RAMP_PART));
    assert_eq!(reader.cursor(), Some(place), "the fade in's Apply comes first");
    reader.press(STEP_UP);
    assert_eq!(apply(&reader, MSG_FADE_IN_HEADING).as_deref(), Some(MSG_EACH_TIME_FADE_APPLY));
    assert_eq!(apply(&reader, MSG_FADE_OUT_HEADING).as_deref(), Some(MSG_ONCE_FADE_APPLY));
}
