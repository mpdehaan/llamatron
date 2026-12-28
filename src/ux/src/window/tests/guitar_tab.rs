// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Guitar on a track's Instrument page, by keys and clicks: Guitar chosen as the Type shows its settings at their
//! starting values on its two tabs; `]` and `[` step Pick position within its range and ENTER on Pickups opens its
//! picker on the current choice; Ring time is shown only where the strings ring until the next note, and a bass has its
//! own; the Preset list offers the Guitar's presets, its plain sound first; and the Keyswitch Map shows the Guitar's ten
//! techniques on MIDI notes 0 to 9 with nothing saved, and none once another type is chosen.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::instrument::KEYSWITCHES;
use llamatron_model::objects::pattern::keyswitches::note_text;
use llamatron_session::input::key::Key;
use llamatron_session::open_dialog::OpenDialog;
use llamatron_strings::shown::percent;
use llamatron_strings::synths::{
    MSG_CENTS_SHOWN, MSG_MILLIMETERS_SHOWN, MSG_MILLISECONDS_SHOWN, MSG_NUMBER_SHOWN,
    MSG_PART_TYPE_LABEL, MSG_PRESET_LABEL,
};
use llamatron_strings::{fill, named};
use llamatron_synthesis::synth::oscillators::guitar::MSG_TUNING_NAMES;

use crate::testing::constants::TEST_TRACK;
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::presets::choose_in;

/// The Guitar and another type, as Type's picker names them.
const GUITAR: &str = "Guitar";
const BASIC: &str = "Basic";
/// The names of the Guitar's tabs.
const HARDWARE: &str = "Hardware";
const STYLE: &str = "Style";
/// The Guitar's choices with the ones they start on, each with its tab.
const STARTING_CHOICES: [(&str, &str, &str); 7] = [
    (HARDWARE, MODE, "Electric"),
    (STYLE, "Played with", "Plectrum"),
    (HARDWARE, "Strings", "Regular"),
    (STYLE, STRINGS_RING, TO_NEXT_NOTE),
    (HARDWARE, "Pickups", "Neck"),
    (HARDWARE, "Pickup type", "Single coil"),
    (HARDWARE, "Body", "Solid"),
];
/// Mode's label, and its choice of a bass.
const MODE: &str = "Mode";
const BASS: &str = "Bass";
/// Ring time's label, the milliseconds a guitar's and a bass's start at, the label of the setting it is shown for, the
/// choice it is shown at and the two it is not.
const RING_TIME: &str = "Ring time";
const STARTING_RING: i64 = 1440;
const STARTING_BASS_RING: i64 = 750;
const STRINGS_RING: &str = "Strings ring";
const TO_NEXT_NOTE: &str = "Until the next note";
const OTHER_RINGING: [&str; 2] = ["Until played again", "As long as written"];
/// Tuning's label; it starts on the first tuning its picker names, standard tuning.
const TUNING: &str = "Tuning";
/// The Style tab's settings that are numbers, each with the number it starts at and the text its unit fills.
const STARTING_NUMBERS: [(&str, i64, &str); 5] = [
    ("Pick position", 90, MSG_MILLIMETERS_SHOWN),
    (RING_TIME, STARTING_RING, MSG_MILLISECONDS_SHOWN),
    ("Bend amount", 200, MSG_CENTS_SHOWN),
    ("Bend time", 150, MSG_MILLISECONDS_SHOWN),
    ("Position", 5, MSG_NUMBER_SHOWN),
];
/// The Guitar's percentages with the ones they start at, each with its tab.
const STARTING_PERCENTS: [(&str, &str, i64); 4] = [
    (STYLE, "Hardness", 70),
    (STYLE, "Pick noise", 50),
    (STYLE, "Palm mute depth", 60),
    (HARDWARE, "Tone", 100),
];
/// Pick position's label, the millimeters `]` takes it to from its start, and its least.
const PICK_POSITION: &str = "Pick position";
const STEPPED_PICK: i64 = 91;
const NEAREST_PICK: i64 = 20;
/// Pickups' label, its six choices in order, and the one it starts on.
const PICKUPS: &str = "Pickups";
const PICKUP_CHOICES: [&str; 6] =
    ["Neck", "Neck + Middle", "Middle", "Middle + Bridge", "Bridge", "Neck + Bridge"];
const STARTING_PICKUPS: &str = "Neck";
/// The Guitar's plain sound, the first of its presets.
const PLAIN_PRESET: &str = "Electric: Neck single coil";
/// The Guitar's techniques, in slot order, as its Keyswitch Map names them.
const TECHNIQUES: [&str; 10] = [
    "Palm mute",
    "Legato",
    "Bend",
    "Vibrato",
    "Dead note",
    "Harmonic",
    "Squeal",
    "Tap",
    "Bar vibrato",
    "Bar dip",
];
/// The keys these tests press.
const STEP_UP: Key = Key::Character(']');
const STEP_DOWN: Key = Key::Character('[');
const KEYSWITCH_MAP_KEY: Key = Key::Character('k');

/// The tests' track's Instrument page with Guitar chosen as its Type, on one of its tabs.
fn on_guitar(tab: &str) -> UiDescriptionReader {
    let mut reader = UiDescriptionReader::new();
    assert!(reader.open_instrument(TEST_TRACK), "the track's Instrument page opens");
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, GUITAR);
    show(&mut reader, tab);
    reader
}

/// Shows a tab by a click on its name.
fn show(reader: &mut UiDescriptionReader, tab: &str) {
    assert!(reader.click(tab, UiClickCount::Single), "{tab} is a name on the page");
}

/// The slots the Keyswitch Map shows, opened by K and closed by ESC: each slot's name and note.
fn shown_map(reader: &mut UiDescriptionReader) -> Vec<(Option<String>, Option<String>)> {
    reader.press(KEYSWITCH_MAP_KEY);
    let slots = match reader.window().session.dialog() {
        Some(OpenDialog::KeyswitchMap(map)) => map.slots(),
        _ => panic!("K opens the Keyswitch Map"),
    };
    reader.press(Key::Escape);
    let slot = |index: usize| {
        (slots.name(index).map(str::to_string), slots.note(index).map(str::to_string))
    };
    (0..slots.count()).map(slot).collect()
}

/// Whether the set saves a keyswitch map for the instrument the page shows.
fn saves_a_map(reader: &UiDescriptionReader) -> bool {
    let session = &reader.window().session;
    let instrument = session.sounding_instrument().expect("the Instrument page is shown");
    let setlist = session.document.setlist();
    setlist.instrument(&instrument).and_then(|played| played.own(&KEYSWITCHES)).is_some()
}

#[test]
fn guitar_chosen_as_the_type_shows_its_settings_at_their_starting_values() {
    let mut reader = on_guitar(STYLE);
    for (label, number, unit) in STARTING_NUMBERS {
        assert_eq!(reader.value(label), Some(shown(unit, number).as_str()), "{label}");
    }
    for (tab, label, value) in STARTING_CHOICES {
        show(&mut reader, tab);
        assert_eq!(reader.value(label), Some(value), "{tab}: {label}");
    }
    for (tab, label, number) in STARTING_PERCENTS {
        show(&mut reader, tab);
        assert_eq!(reader.value(label), Some(percent(number).as_str()), "{tab}: {label}");
    }
    show(&mut reader, HARDWARE);
    let (_, standard) = MSG_TUNING_NAMES[0];
    assert_eq!(reader.value(TUNING), Some(standard));
}

/// A number as the text its unit fills shows it.
fn shown(unit: &str, number: i64) -> String {
    named(unit, &[(fill::NUMBER, number.into())])
}

#[test]
fn step_keys_move_pick_position_within_its_range_and_enter_opens_the_pickups_picker_on_its_choice()
{
    let mut reader = on_guitar(STYLE);
    let millimeters = |number: i64| shown(MSG_MILLIMETERS_SHOWN, number);
    assert!(reader.move_to(PICK_POSITION), "the cursor reaches Pick position");
    reader.press(STEP_UP);
    assert_eq!(reader.value(PICK_POSITION), Some(millimeters(STEPPED_PICK).as_str()));
    while reader.value(PICK_POSITION) != Some(millimeters(NEAREST_PICK).as_str()) {
        reader.press(STEP_DOWN);
    }
    reader.press(STEP_DOWN);
    let nearest = millimeters(NEAREST_PICK);
    assert_eq!(reader.value(PICK_POSITION), Some(nearest.as_str()), "[ stops at its least");
    show(&mut reader, HARDWARE);
    assert!(reader.move_to(PICKUPS), "the cursor reaches Pickups");
    reader.press(Key::Enter);
    assert_eq!(reader.subwindow_rows(), PICKUP_CHOICES);
    assert_eq!(reader.list_cursor().as_deref(), Some(STARTING_PICKUPS));
}

#[test]
fn ring_time_is_shown_only_where_strings_ring_until_the_next_note() {
    let mut reader = on_guitar(STYLE);
    let starting = shown(MSG_MILLISECONDS_SHOWN, STARTING_RING);
    for other in OTHER_RINGING {
        choose_with_enter(&mut reader, STRINGS_RING, other);
        assert_eq!(reader.value(RING_TIME), None, "{other}");
        choose_with_enter(&mut reader, STRINGS_RING, TO_NEXT_NOTE);
        assert_eq!(reader.value(RING_TIME), Some(starting.as_str()), "{TO_NEXT_NOTE}");
    }
}

#[test]
fn a_bass_chosen_by_mode_alone_starts_at_a_ring_time_of_its_own() {
    let mut reader = on_guitar(HARDWARE);
    choose_with_enter(&mut reader, MODE, BASS);
    show(&mut reader, STYLE);
    let starting = shown(MSG_MILLISECONDS_SHOWN, STARTING_BASS_RING);
    assert_eq!(reader.value(RING_TIME), Some(starting.as_str()));
}

/// Choose a value of a setting in the picker that ENTER opens.
fn choose_with_enter(reader: &mut UiDescriptionReader, setting: &str, choice: &str) {
    assert!(reader.move_to(setting), "the cursor reaches {setting}");
    reader.press(Key::Enter);
    assert!(reader.click_subwindow_row(choice), "{choice} is offered");
}

#[test]
fn the_preset_list_offers_the_guitars_presets_its_plain_sound_first() {
    let mut reader = on_guitar(HARDWARE);
    assert_eq!(reader.value(MSG_PRESET_LABEL), Some(PLAIN_PRESET));
    let place = reader.field_place(None, MSG_PRESET_LABEL);
    assert!(reader.click_place(&place, UiClickCount::Single), "Preset's list opens");
    let offered = reader.subwindow_rows();
    assert_eq!(offered.first().map(String::as_str), Some(PLAIN_PRESET), "{offered:?}");
    assert!(offered.iter().any(|name| name.starts_with("Bass: ")), "{offered:?}");
}

#[test]
fn the_keyswitch_map_shows_the_guitars_ten_techniques_saves_nothing_and_empties_for_another_type() {
    let mut reader = on_guitar(HARDWARE);
    let shown = shown_map(&mut reader);
    let expected: Vec<(Option<String>, Option<String>)> = TECHNIQUES
        .iter()
        .enumerate()
        .map(|(note, name)| (Some(name.to_string()), Some(note_text(note as i64))))
        .collect();
    assert_eq!(shown[..TECHNIQUES.len()], expected[..]);
    assert!(!saves_a_map(&reader), "the set saves no keyswitch map until one is edited");
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, BASIC);
    let emptied = shown_map(&mut reader);
    assert!(emptied.iter().all(|slot| *slot == (None, None)), "{emptied:?}");
}
