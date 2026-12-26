// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A ramp's Over on a scene's page as a person steps and types it: a gauge that `[` and `]` move through none and the
//! lengths in order, stopping at none and the longest, and a typed length standing among them in its place.

use llamatron_math::Rational;
use llamatron_model::objects::choices::time_lengths::LONGEST_BARS;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{
    MSG_OVER_RAMP_PART, MSG_RAMP_IN_HEADING, MSG_TEMPO_RAMPS_TAB, MSG_VELOCITY_RAMPS_TAB,
};
use llamatron_strings::marks::MSG_NONE_SHOWN;
use llamatron_strings::shown;

use crate::description::details::UiFieldControl;
use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::{field_named, UiDescriptionReader};
use crate::window::input::UiClickCount;

/// The keys that step a value down and up.
const STEP_DOWN: Key = Key::Character('[');
const STEP_UP: Key = Key::Character(']');
/// The shortest and the longest lengths the Over steps through as it shows them, the longest as typed, and the length
/// beside it.
const SHORTEST: &str = "1/64 bar";
/// The longest length under a bar, as typed and as shown, and the bar after it.
const HALF_TYPED: &str = "1/2";
const HALF: &str = "1/2 bar";
/// A length typed that none of the steps is, as typed and as shown, and the step before it.
const THREE_EIGHTHS_TYPED: &str = "3/8";
const THREE_EIGHTHS: &str = "3/8 bar";
const QUARTER: &str = "1/4 bar";

/// A count of bars as the Over shows it.
fn bars(count: i64) -> String {
    shown::bars(Rational::whole(count.into()))
}

/// The reader on the test scene's Tempo tab with the cursor on its Ramp In's Over.
fn on_tempo_ramp_in_over() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    assert!(reader.click(MSG_TEMPO_RAMPS_TAB, UiClickCount::Single));
    assert!(reader.move_to(MSG_OVER_RAMP_PART));
    assert_eq!(
        reader.cursor(),
        Some(reader.field_place(Some(MSG_RAMP_IN_HEADING), MSG_OVER_RAMP_PART))
    );
    reader
}

/// The Ramp In's Over as its field shows it, and whether it is drawn as a gauge.
fn over(reader: &UiDescriptionReader) -> (String, bool) {
    let details = reader.details().expect("the scene's page shows its settings");
    let id = field_named(details, Some(MSG_RAMP_IN_HEADING), MSG_OVER_RAMP_PART);
    let field = details.fields().find(|field| field.id().is_some() && field.id() == id.as_ref());
    let field = field.expect("the tab shows the Ramp In's Over");
    (field.value_text.clone(), matches!(field.control, UiFieldControl::Gauge { .. }))
}

/// A length typed into the Over's box, as a person types it after ENTER.
fn typed(reader: &mut UiDescriptionReader, length: &str) {
    reader.press(Key::Enter);
    assert!(reader.type_in_box(length), "ENTER opens the Over's box");
    reader.press(Key::Enter);
}

/// The Over is a gauge from none: `[` stops at none, `]` from none goes to the shortest length and `[` back to none,
/// `]` from a half note goes on to one bar, and `]` stops at the longest, where `[` goes back to the bar before it.
#[test]
fn a_ramps_over_steps_through_the_lengths_in_order_and_stops_at_either_end() {
    let mut reader = on_tempo_ramp_in_over();
    assert!(over(&reader).1, "the Over is drawn as a gauge");
    reader.press(STEP_DOWN);
    assert_eq!(over(&reader).0, MSG_NONE_SHOWN, "none stops a step down");
    reader.press(STEP_UP);
    assert_eq!(over(&reader).0, SHORTEST);
    reader.press(STEP_DOWN);
    assert_eq!(over(&reader).0, MSG_NONE_SHOWN);
    typed(&mut reader, HALF_TYPED);
    reader.press(STEP_UP);
    assert_eq!(over(&reader).0, bars(1));
    typed(&mut reader, &LONGEST_BARS.to_string());
    reader.press(STEP_UP);
    assert_eq!(over(&reader).0, bars(LONGEST_BARS), "the longest length stops a step up");
    reader.press(STEP_DOWN);
    assert_eq!(over(&reader).0, bars(LONGEST_BARS - 1));
}

/// A fraction of a bar typed into the Over shows with its unit, and steps from its place among the lengths: `]` to the
/// next longer length and `[` to the next shorter.
#[test]
fn a_typed_fraction_stands_among_the_lengths_in_its_place() {
    let mut reader = on_tempo_ramp_in_over();
    typed(&mut reader, THREE_EIGHTHS_TYPED);
    assert_eq!(over(&reader).0, THREE_EIGHTHS);
    reader.press(STEP_UP);
    assert_eq!(over(&reader).0, HALF);
    typed(&mut reader, THREE_EIGHTHS_TYPED);
    reader.press(STEP_DOWN);
    assert_eq!(over(&reader).0, QUARTER);
}

/// A length typed in words is refused, the Over keeping the length it held.
#[test]
fn a_length_typed_in_words_is_refused() {
    let mut reader = on_tempo_ramp_in_over();
    typed(&mut reader, HALF_TYPED);
    typed(&mut reader, "8 bars");
    assert_eq!(over(&reader).0, HALF);
}

/// The lit segments of the Ramp In's Over, from the first to the one after the last.
fn segments(reader: &UiDescriptionReader) -> (u32, u32) {
    let details = reader.details().expect("the page shows its settings");
    let id = field_named(details, Some(MSG_RAMP_IN_HEADING), MSG_OVER_RAMP_PART);
    let field = details.fields().find(|field| field.id().is_some() && field.id() == id.as_ref());
    match field.map(|field| &field.control) {
        Some(UiFieldControl::Gauge { lit_from, lit_to, .. }) => (*lit_from, *lit_to),
        control => panic!("the Over is a gauge, not {control:?}"),
    }
}

/// A clip's own Over is drawn as long as it says, whether or not its scene has an Over too.
#[test]
fn a_clips_own_over_is_drawn_at_its_own_length_over_its_scenes() {
    let own_over = |scene_over: Option<String>| {
        let mut reader = UiDescriptionReader::new();
        if let Some(length) = scene_over {
            assert!(reader.click(TEST_SCENE, UiClickCount::Double));
            assert!(reader.click(MSG_VELOCITY_RAMPS_TAB, UiClickCount::Single));
            assert!(reader.move_to(MSG_OVER_RAMP_PART));
            typed(&mut reader, &length);
            reader.press(Key::Escape);
        }
        assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
        assert!(reader.click(MSG_VELOCITY_RAMPS_TAB, UiClickCount::Single));
        assert!(reader.move_to(MSG_OVER_RAMP_PART));
        typed(&mut reader, HALF_TYPED);
        (over(&reader).0, segments(&reader))
    };
    let alone = own_over(None);
    assert_eq!(alone.0, HALF);
    assert_eq!(own_over(Some(LONGEST_BARS.to_string())), alone, "its scene's is the longest");
}
