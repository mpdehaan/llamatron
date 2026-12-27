// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The panel of a modulator whose type is LFO: the order of its settings, and its Rate shown and typed in hertz.

use llamatron_session::input::key::Key;

use crate::description::details::UiFieldControl;
use crate::testing::constants::TEST_TRACK;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::dropped_routes::choose_type;

const MOD_1: &str = "Mod 1";
const LFO: &str = "LFO";
const RATE: &str = "Rate";
/// The settings of an LFO that is not synced, in the panel's order.
const DROPDOWNS: [&str; 4] = ["Type", "Shape", "Speed", "Restart"];
const GAUGES: [&str; 2] = [RATE, "Fade in"];
const CHECKBOXES: [&str; 2] = ["Sync", "On"];
/// A rate as a person types it, and the unit it is shown with.
const TYPED_HERTZ: f64 = 10.0;
const HERTZ_UNIT: &str = "Hz";

/// The panel of the track's first modulator, set to LFO.
fn on_an_lfo() -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    choose_type(&mut reader, MOD_1, LFO);
    reader
}

/// The number and the unit that Rate's gauge shows.
fn shown_rate(reader: &UiDescriptionReader) -> (f64, String) {
    match reader.field(RATE).map(|field| &field.control) {
        Some(UiFieldControl::Gauge { number, unit, .. }) => {
            (number.parse().expect("Rate shows a number"), unit.clone())
        }
        other => panic!("Rate is a gauge, not {other:?}"),
    }
}

/// The labels of the panel's settings that a control draws, in the panel's order.
fn labels_of(
    reader: &UiDescriptionReader,
    is_drawn_so: impl Fn(&UiFieldControl) -> bool,
) -> Vec<(usize, String)> {
    let columns = reader.details().into_iter().flat_map(|page| &page.groups);
    let fields = columns.flat_map(|group| &group.columns).flat_map(|column| &column.fields);
    let drawn = fields.enumerate().filter(|(_, field)| is_drawn_so(&field.control));
    drawn.map(|(place, field)| (place, field.label.clone())).collect()
}

/// An LFO's dropdowns come first, then its gauges, then its checkboxes.
#[test]
fn an_lfos_dropdowns_come_first_then_its_gauges_then_its_checkboxes() {
    let reader = on_an_lfo();
    let dropdowns = labels_of(&reader, |control| matches!(control, UiFieldControl::Choice { .. }));
    let gauges = labels_of(&reader, |control| matches!(control, UiFieldControl::Gauge { .. }));
    let checkboxes = labels_of(&reader, |control| matches!(control, UiFieldControl::Toggle { .. }));
    let in_order: Vec<(usize, String)> = [dropdowns, gauges, checkboxes].concat();
    assert!(in_order.is_sorted_by_key(|(place, _)| *place), "{in_order:?}");
    let labels: Vec<String> = in_order.into_iter().map(|(_, label)| label).collect();
    assert_eq!(labels, [DROPDOWNS.as_slice(), &GAUGES, &CHECKBOXES].concat());
}

/// ENTER on Rate and a number of hertz set the nearest step, shown as that number and its unit.
#[test]
fn a_rate_typed_in_hertz_is_the_rate_shown() {
    let mut reader = on_an_lfo();
    assert_ne!(shown_rate(&reader).0, TYPED_HERTZ, "another rate at the start");
    assert!(reader.click(RATE, UiClickCount::Double), "Rate opens its box");
    assert!(reader.type_in_box(&TYPED_HERTZ.to_string()), "Rate is typed in a box");
    reader.press(Key::Enter);
    assert_eq!(shown_rate(&reader), (TYPED_HERTZ, HERTZ_UNIT.to_string()));
}
