// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A ramp's Over in a scene's window Fades as a person steps and types it: a gauge that `[` and `]` move through none
//! and the lengths in order, stopping at none and the longest, and a typed length in its place among them.

use llamatron_math::Rational;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::choices::time_lengths::LONGEST_BARS;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::labels::{MSG_OVER_RAMP_PART, MSG_VELOCITY_PERCENT_LABEL};
use llamatron_strings::marks::MSG_NONE_SHOWN;
use llamatron_strings::shown;

use super::choose;
use crate::description::details::{UiColumnDescription, UiFieldControl, UiFieldDescription};
use crate::testing::constants::{TEST_SCENE, TEST_TRACK};
use crate::testing::UiDescriptionReader;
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

/// The box Velocity in the window Fades of the page shown.
fn velocity_box(reader: &UiDescriptionReader) -> &UiColumnDescription {
    let details = reader.details().expect("the window shows its settings");
    details
        .groups
        .iter()
        .flat_map(|group| &group.columns)
        .find(|column| column.heading.as_deref() == Some(MSG_VELOCITY_PERCENT_LABEL))
        .expect("the window has a box Velocity")
}

/// The Over of the velocity's ramp in, in the window Fades of the page shown.
fn over_field(reader: &UiDescriptionReader) -> &UiFieldDescription {
    let over = velocity_box(reader).fields.iter().find(|field| field.label == MSG_OVER_RAMP_PART);
    over.expect("the box Velocity has an Over")
}

/// Open the window Fades of the page shown, with the cursor on the Over of the velocity's ramp in.
fn go_to_over(reader: &mut UiDescriptionReader) {
    reader.send(choose(Command::Fades));
    let over = Focus::Field(over_field(reader).id().expect("the Over is a setting").clone());
    assert!(reader.click_place(&over, UiClickCount::Single));
}

/// The reader in the test scene's window Fades with the cursor on the Over of its velocity's ramp in.
fn on_scenes_over() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.click(TEST_SCENE, UiClickCount::Double));
    go_to_over(&mut reader);
    reader
}

/// The Over as its field shows it, and whether it is a gauge.
fn over(reader: &UiDescriptionReader) -> (String, bool) {
    let field = over_field(reader);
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
    let mut reader = on_scenes_over();
    assert!(over(&reader).1, "the Over is a gauge");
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
    let mut reader = on_scenes_over();
    typed(&mut reader, THREE_EIGHTHS_TYPED);
    assert_eq!(over(&reader).0, THREE_EIGHTHS);
    reader.press(STEP_UP);
    assert_eq!(over(&reader).0, HALF);
    typed(&mut reader, THREE_EIGHTHS_TYPED);
    reader.press(STEP_DOWN);
    assert_eq!(over(&reader).0, QUARTER);
}

/// The lit segments of the Over, from the first to the one after the last.
fn segments(reader: &UiDescriptionReader) -> (u32, u32) {
    match &over_field(reader).control {
        UiFieldControl::Gauge { lit_from, lit_to, .. } => (*lit_from, *lit_to),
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
            go_to_over(&mut reader);
            typed(&mut reader, &length);
            // The first ESC closes the window, and the second the scene's page.
            reader.press(Key::Escape);
            reader.press(Key::Escape);
        }
        assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
        go_to_over(&mut reader);
        typed(&mut reader, HALF_TYPED);
        (over(&reader).0, segments(&reader))
    };
    let alone = own_over(None);
    assert_eq!(alone.0, HALF);
    assert_eq!(own_over(Some(LONGEST_BARS.to_string())), alone, "its scene's is the longest");
}
