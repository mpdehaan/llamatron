// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An Accompaniment's Preset, in guitar mode: a preset chosen writes its bar and the settings that go with it, and no
//! other setting; Preset names what the guitar plays, and is blank once a setting that the preset sets differs.

use std::path::Path;

use llamatron_core::data::Data;
use llamatron_core::editing::kinds::time::UNIT_SUFFIX;
use llamatron_model::addresses::generator_address::GeneratorAddress;
use llamatron_model::objects::generators::accompaniment::{
    ACCENTS, BAR, CELL, FADE, LET_RING, MSG_APPROACH_LABEL, MSG_BAR_LABEL, MSG_CAPO_LABEL,
    MSG_COLOR_LABEL, MSG_FADE_LABEL, MSG_KEYS_BAND, MSG_LET_RING_LABEL, MSG_LOOSE_TIMING_LABEL,
    MSG_MODE_LABEL, MSG_PLAY_STROKES_LABEL, MSG_POSITION_LABEL, MSG_SHAPE_CHORDS_LABEL,
    MSG_SINGLE_NOTES_LABEL, MSG_SPREAD_LABEL, MSG_STRINGS_LABEL, MSG_STRUM, MSG_TAB_LABEL,
    MSG_TUNING_LABEL, MSG_UPSTROKE_STRINGS_LABEL, POSITION, SHAPE, SINGLE_NOTES, SPREAD, STRINGS,
    STROKES, TUNING,
};
use llamatron_model::objects::generators::chords::MSG_CHORDS_FROM_LABEL;
use llamatron_model::objects::generators::constants::generators;
use llamatron_model::objects::generators::registry::GeneratorEntry;
use llamatron_session::input::key::Key;
use llamatron_strings::labels::{
    MSG_ALL_DOWN_BAR, MSG_ARENA_BAR, MSG_AS_WRITTEN_BAR, MSG_BACKBEAT_BAR,
    MSG_BACKBEAT_EIGHTHS_BAR, MSG_BOOM_CHICK_BAR, MSG_CHIME_BAR, MSG_CHUG_BAR, MSG_CROSSPICK_BAR,
    MSG_DADGAD_STRUM, MSG_DISCO_BAR, MSG_FIVE_BEAT_BAR, MSG_FOLK_STRUM_BAR, MSG_FOUR_STOMPS_BAR,
    MSG_FOUR_TO_THE_BAR_BAR, MSG_GALLOP_BAR, MSG_OFFBEAT_STABS_BAR, MSG_OPEN_D_STRUM,
    MSG_OPEN_G_STRUM, MSG_OWN_BAR, MSG_PEDAL_RIFF_BAR, MSG_PICK_THEN_STRUM_BAR,
    MSG_POWER_GROOVE_BAR, MSG_RESTART_LABEL, MSG_ROLL_DOWN_BAR, MSG_ROLL_UP_BAR, MSG_SCRATCH_BAR,
    MSG_SHUFFLE_BAR, MSG_SLOW_PICK_BAR, MSG_STRUM_AND_CLICK_BAR, MSG_THRASH_BAR,
    MSG_TRAVIS_PICK_BAR, MSG_TREMOLO_BAR, MSG_WHOLE_NOTES_BAR,
};

use crate::description::details::UiFieldControl;
use crate::testing::constants::{PRESET_FIELD, TEST_SCENE, TEST_TRACK, UNDO_KEY};
use crate::testing::live_pages::{added_generator_name, reader_on_generator};
use crate::testing::{window_of, UiDescriptionReader};
use crate::window::input::UiClickCount;
use crate::window::tests::picker_search::type_text;

/// The set of the guitar's twenty-one examples, one a scene.
const GUITAR_SET: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/learning/21_guitarify.yml");
/// Every preset, in the order of its list.
const PRESETS: [&str; 32] = [
    MSG_ALL_DOWN_BAR,
    MSG_ARENA_BAR,
    MSG_AS_WRITTEN_BAR,
    MSG_BACKBEAT_BAR,
    MSG_BACKBEAT_EIGHTHS_BAR,
    MSG_BOOM_CHICK_BAR,
    MSG_CHIME_BAR,
    MSG_CHUG_BAR,
    MSG_CROSSPICK_BAR,
    MSG_DADGAD_STRUM,
    MSG_DISCO_BAR,
    MSG_FIVE_BEAT_BAR,
    MSG_FOLK_STRUM_BAR,
    MSG_FOUR_STOMPS_BAR,
    MSG_FOUR_TO_THE_BAR_BAR,
    MSG_GALLOP_BAR,
    MSG_OFFBEAT_STABS_BAR,
    MSG_OPEN_D_STRUM,
    MSG_OPEN_G_STRUM,
    MSG_PEDAL_RIFF_BAR,
    MSG_PICK_THEN_STRUM_BAR,
    MSG_POWER_GROOVE_BAR,
    MSG_ROLL_DOWN_BAR,
    MSG_ROLL_UP_BAR,
    MSG_SCRATCH_BAR,
    MSG_SHUFFLE_BAR,
    MSG_SLOW_PICK_BAR,
    MSG_STRUM_AND_CLICK_BAR,
    MSG_THRASH_BAR,
    MSG_TRAVIS_PICK_BAR,
    MSG_TREMOLO_BAR,
    MSG_WHOLE_NOTES_BAR,
];
/// The presets that share the folk strum's bar.
const SHARING_ITS_BAR: [&str; 3] = [MSG_DADGAD_STRUM, MSG_OPEN_D_STRUM, MSG_OPEN_G_STRUM];
/// Letters typed with a capital, and the presets whose names contain them, in either case.
const TYPED: &str = "Strum";
const MATCHING_TYPED: [&str; 6] = [
    MSG_DADGAD_STRUM,
    MSG_FOLK_STRUM_BAR,
    MSG_OPEN_D_STRUM,
    MSG_OPEN_G_STRUM,
    MSG_PICK_THEN_STRUM_BAR,
    MSG_STRUM_AND_CLICK_BAR,
];

/// The settings that a preset sets besides its bar.
const SETUP_LABELS: [&str; 7] = [
    MSG_TUNING_LABEL,
    MSG_POSITION_LABEL,
    MSG_STRINGS_LABEL,
    MSG_SINGLE_NOTES_LABEL,
    MSG_LET_RING_LABEL,
    MSG_SPREAD_LABEL,
    MSG_FADE_LABEL,
];
/// The switches that every preset sets: both on, but for the preset that plays what is written.
const SWITCH_LABELS: [&str; 2] = [MSG_SHAPE_CHORDS_LABEL, MSG_PLAY_STROKES_LABEL];
/// What a test reads of a switch, and what is between the values of two settings.
const ON: &str = "is on";
const OFF: &str = "is off";
const JOINER: &str = ", ";
/// Every setting at its default, and as each preset that has settings of its own sets them.
const DEFAULTS: &str = "standard, open, 6, leave, is off, 8 ms, 20";
const RINGING: &str = "standard, open, 6, leave, is on, 8 ms, 20";
const HEAVY: &str = "standard, open, 6, power chord, is off, 2 ms, 0";
const SETUPS: [(&str, &str); 22] = [
    (MSG_AS_WRITTEN_BAR, DEFAULTS),
    (MSG_FOLK_STRUM_BAR, DEFAULTS),
    (MSG_BOOM_CHICK_BAR, DEFAULTS),
    (MSG_TRAVIS_PICK_BAR, RINGING),
    (MSG_CROSSPICK_BAR, RINGING),
    (MSG_CHIME_BAR, RINGING),
    (MSG_ROLL_UP_BAR, RINGING),
    (MSG_PICK_THEN_STRUM_BAR, RINGING),
    (MSG_FOUR_TO_THE_BAR_BAR, "standard, fret 3, 4, leave, is off, 4 ms, 20"),
    (MSG_BACKBEAT_EIGHTHS_BAR, "standard, open, 6, power chord, is off, 2 ms, 20"),
    (MSG_TREMOLO_BAR, "standard, fret 5, 6, leave, is off, 8 ms, 20"),
    (MSG_BACKBEAT_BAR, "standard, fret 4, 4, leave, is off, 3 ms, 20"),
    (MSG_SCRATCH_BAR, "standard, fret 6, 4, leave, is off, 2 ms, 20"),
    (MSG_ARENA_BAR, "standard, open, 6, power chord, is on, 2 ms, 20"),
    (MSG_ALL_DOWN_BAR, HEAVY),
    (MSG_GALLOP_BAR, HEAVY),
    (MSG_THRASH_BAR, HEAVY),
    (MSG_WHOLE_NOTES_BAR, "drop D, open, 6, power chord, is on, 2 ms, 0"),
    (MSG_SHUFFLE_BAR, "standard, open, 4, leave, is off, 4 ms, 20"),
    (MSG_OPEN_G_STRUM, "open G, open, 6, leave, is on, 14 ms, 20"),
    (MSG_OPEN_D_STRUM, "open D, open, 6, leave, is on, 14 ms, 20"),
    (MSG_DADGAD_STRUM, "DADGAD, open, 6, leave, is on, 14 ms, 20"),
];
/// The settings that no preset sets.
const LEFT_ALONE: [&str; 7] = [
    MSG_CHORDS_FROM_LABEL,
    MSG_CAPO_LABEL,
    MSG_COLOR_LABEL,
    MSG_LOOSE_TIMING_LABEL,
    MSG_UPSTROKE_STRINGS_LABEL,
    MSG_APPROACH_LABEL,
    MSG_RESTART_LABEL,
];
/// Each scene of the guitar's set in guitar mode, with the preset its clip shows; the last plays none.
const SCENES: [(&str, &str); 20] = [
    ("country: porch", MSG_BOOM_CHICK_BAR),
    ("country: thumb and fingers", MSG_TRAVIS_PICK_BAR),
    ("bluegrass: crosspick", MSG_CROSSPICK_BAR),
    ("jazz: four to the bar", MSG_FOUR_TO_THE_BAR_BAR),
    ("blues: open g", MSG_OPEN_G_STRUM),
    ("rock and roll: backbeat eighths", MSG_BACKBEAT_EIGHTHS_BAR),
    ("surf: tremolo", MSG_TREMOLO_BAR),
    ("folk: campfire", MSG_FOLK_STRUM_BAR),
    ("folk rock: chime", MSG_CHIME_BAR),
    ("soul: backbeat", MSG_BACKBEAT_BAR),
    ("funk: scratch", MSG_SCRATCH_BAR),
    ("singer-songwriter: harp", MSG_ROLL_UP_BAR),
    ("hard rock: arena", MSG_ARENA_BAR),
    ("punk: three chords loud", MSG_ALL_DOWN_BAR),
    ("metal: gallop", MSG_GALLOP_BAR),
    ("metal: thrash", MSG_THRASH_BAR),
    ("metal: low and slow", MSG_WHOLE_NOTES_BAR),
    ("alternative: quiet loud", MSG_PICK_THEN_STRUM_BAR),
    ("blues: shuffle", MSG_SHUFFLE_BAR),
    ("finale: last chord", ""),
];

const STEP_UP: Key = Key::Character(']');
const STEP_DOWN: Key = Key::Character('[');

/// The page of an Accompaniment of the set's own.
fn on_page() -> UiDescriptionReader {
    reader_on_generator(generators::ACCOMPANIMENT)
}

/// The Accompaniment's settings, as the set's file writes them.
fn saved(reader: &UiDescriptionReader) -> Data {
    let entry = GeneratorEntry::of_kind(generators::ACCOMPANIMENT).expect("the kind");
    let name = added_generator_name(entry.name);
    let address = GeneratorAddress::Named { section: entry.section, name };
    let settings = address.settings(reader.window().session.document.scope());
    settings.expect("it is there").to_data()
}

/// Preset's list opened by a click on the field.
fn open_presets(reader: &mut UiDescriptionReader) {
    let place = reader.field_place(None, PRESET_FIELD);
    assert!(reader.click_place(&place, UiClickCount::Single));
    assert!(reader.is_subwindow_open(), "a click opens the list");
}

/// A preset chosen by clicks.
fn choose(reader: &mut UiDescriptionReader, preset: &str) {
    open_presets(reader);
    assert!(reader.click_subwindow_row(preset), "{preset} is offered");
}

/// The preset that the page shows.
fn preset(reader: &UiDescriptionReader) -> Option<&str> {
    reader.value(PRESET_FIELD)
}

/// What a field of the page shows, a switch as on or off.
fn shown<'r>(reader: &'r UiDescriptionReader, label: &str) -> &'r str {
    match reader.is_on(label) {
        Some(true) => ON,
        Some(false) => OFF,
        None => reader.value(label).unwrap_or_else(|| panic!("the page shows {label}")),
    }
}

/// The settings that a preset sets besides its bar, as the page shows them.
fn setup(reader: &UiDescriptionReader) -> String {
    SETUP_LABELS.map(|label| shown(reader, label)).join(JOINER)
}

/// Whether the switches that every preset sets are on, as the page shows them.
fn switches(reader: &UiDescriptionReader) -> [Option<bool>; SWITCH_LABELS.len()] {
    SWITCH_LABELS.map(|label| reader.is_on(label))
}

/// Preset is under Mode, opened and marked as Mode is, on the tab of a clip and of a track and on a generator's page, in
/// guitar mode, and is not there in the other two modes.
#[test]
fn preset_is_under_mode_in_guitar_mode_alone_wherever_an_accompaniment_is_shown() {
    let mut on_clip = UiDescriptionReader::new();
    assert!(on_clip.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
    assert!(on_clip.click(MSG_TAB_LABEL, UiClickCount::Single));
    let mut on_track = UiDescriptionReader::new();
    let track = on_track.track_header(TEST_TRACK).expect("the track");
    assert!(on_track.click_place(&track, UiClickCount::Double));
    assert!(on_track.click(MSG_TAB_LABEL, UiClickCount::Single));
    for mut reader in [on_clip, on_track, on_page()] {
        let details = reader.details().expect("a page of fields");
        let labels: Vec<&str> = details.fields().map(|field| field.label.as_str()).collect();
        let mode = labels.iter().position(|label| *label == MSG_MODE_LABEL).expect("Mode");
        assert_eq!(labels.get(mode + 1), Some(&PRESET_FIELD), "{labels:?}");
        assert_eq!(preset(&reader), Some(MSG_FOLK_STRUM_BAR), "a new Accompaniment plays it");
        let field = reader.field(PRESET_FIELD).expect("Preset");
        assert!(matches!(field.control, UiFieldControl::Choice { .. }), "it is marked as a list");
        for mode in [MSG_KEYS_BAND, MSG_STRUM] {
            assert!(reader.click(MSG_MODE_LABEL, UiClickCount::Single));
            assert!(reader.click_subwindow_row(mode));
            assert_eq!(preset(&reader), None, "{mode} has no presets");
        }
    }
}

/// ENTER opens the presets by name, whatever their letters' case, typing narrows them, and `]` and `[` go through them
/// in that order.
#[test]
fn presets_are_listed_searched_and_stepped_through_by_name() {
    let mut reader = on_page();
    assert!(reader.move_to(PRESET_FIELD));
    reader.press(Key::Enter);
    assert_eq!(reader.subwindow_rows(), PRESETS);
    assert_eq!(reader.list_cursor().as_deref(), Some(MSG_FOLK_STRUM_BAR), "on what plays");
    type_text(&mut reader, TYPED);
    assert_eq!(reader.subwindow_rows(), MATCHING_TYPED);
    reader.press(Key::Escape);
    let first = PRESETS.iter().position(|name| *name == MSG_FOLK_STRUM_BAR).expect("a preset");
    for step in 1..=PRESETS.len() {
        reader.press(STEP_UP);
        assert_eq!(preset(&reader), Some(PRESETS[(first + step) % PRESETS.len()]));
    }
    reader.press(STEP_DOWN);
    assert_eq!(preset(&reader), Some(PRESETS[first - 1]));
}

/// Presets stepped through with `]` and `[` one after another are one undo step, and a step after another key starts a
/// new one.
#[test]
fn presets_stepped_through_are_one_undo_step() {
    let mut reader = on_page();
    assert!(reader.move_to(PRESET_FIELD));
    let before = saved(&reader);
    for key in [STEP_UP, STEP_UP, STEP_UP, STEP_DOWN] {
        reader.press(key);
    }
    let stepped = saved(&reader);
    assert_ne!(stepped, before);
    reader.press(Key::Down);
    assert!(reader.move_to(PRESET_FIELD));
    for key in [STEP_UP, STEP_UP] {
        reader.press(key);
    }
    reader.press(UNDO_KEY);
    assert_eq!(saved(&reader), stepped, "one undo takes back the steps since the cursor came back");
    reader.press(UNDO_KEY);
    assert_eq!(saved(&reader), before, "and one more those before it left");
}

/// A preset chosen sets its bar and the settings that go with it to what they are, whatever preset was there before,
/// and one undo gives back all of them.
#[test]
fn a_preset_chosen_sets_its_bar_and_its_settings_and_one_undo_gives_them_back() {
    let mut reader = on_page();
    choose(&mut reader, MSG_GALLOP_BAR);
    for (name, expected) in SETUPS {
        let before = saved(&reader);
        choose(&mut reader, name);
        assert_eq!(preset(&reader), Some(name));
        assert_eq!(setup(&reader), expected, "{name}");
        let bar = if SHARING_ITS_BAR.contains(&name) { MSG_FOLK_STRUM_BAR } else { name };
        assert_eq!(reader.value(MSG_BAR_LABEL), Some(bar));
        if saved(&reader) != before {
            reader.press(UNDO_KEY);
        }
        assert_eq!(saved(&reader), before, "one undo takes {name} back");
    }
}

/// A preset that is its bar alone leaves every setting but the bar as it was, and still shows its name.
#[test]
fn a_preset_that_is_its_bar_alone_changes_only_the_bar() {
    let mut reader = on_page();
    choose(&mut reader, MSG_GALLOP_BAR);
    let cell_unit = format!("{}{UNIT_SUFFIX}", CELL.name());
    let bar = [BAR.name(), ACCENTS.name(), CELL.name(), &cell_unit];
    let before = without(&saved(&reader), &bar);
    for name in PRESETS.iter().filter(|name| SETUPS.iter().all(|(each, _)| each != *name)) {
        choose(&mut reader, name);
        assert_eq!((preset(&reader), reader.value(MSG_BAR_LABEL)), (Some(*name), Some(*name)));
        assert_eq!(setup(&reader), HEAVY, "{name}");
        assert_eq!(without(&saved(&reader), &bar), before, "{name}");
    }
}

/// Settings as a file writes them, some of them left out.
fn without(settings: &Data, names: &[&str]) -> Data {
    let is_left = |name: &Data| names.iter().all(|each| name.as_str() != Some(*each));
    let pairs = settings.pairs().iter().filter(|(name, _)| is_left(name));
    Data::Map(pairs.cloned().collect())
}

/// Preset is blank once a setting that the preset sets differs, names the preset again once the setting is back, and
/// says nothing of a setting that no preset sets.
#[test]
fn preset_is_blank_while_a_setting_it_sets_differs() {
    let mut reader = on_page();
    choose(&mut reader, MSG_GALLOP_BAR);
    for label in SETUP_LABELS.into_iter().chain(SWITCH_LABELS) {
        let place = shown(&reader, label).to_string();
        change(&mut reader, label);
        assert_eq!(preset(&reader), Some(""), "{label} differs");
        reader.press(UNDO_KEY);
        assert_eq!(
            (shown(&reader, label), preset(&reader)),
            (place.as_str(), Some(MSG_GALLOP_BAR))
        );
    }
    choose(&mut reader, MSG_DISCO_BAR);
    for label in LEFT_ALONE.iter().chain(&SETUP_LABELS) {
        change(&mut reader, label);
        assert_eq!(preset(&reader), Some(MSG_DISCO_BAR), "{label} is no part of the preset");
    }
}

/// A preset chosen shapes the chords and plays the strokes, whatever the two switches were, and the preset that plays
/// what is written does neither.
#[test]
fn a_preset_chosen_turns_shaping_and_strokes_on_and_as_written_turns_both_off() {
    let mut reader = on_page();
    for name in PRESETS {
        for label in SWITCH_LABELS {
            change(&mut reader, label);
        }
        choose(&mut reader, name);
        let is_on = Some(name != MSG_AS_WRITTEN_BAR);
        assert_eq!(
            (preset(&reader), switches(&reader)),
            (Some(name), SWITCH_LABELS.map(|_| is_on))
        );
    }
}

/// A field's value changed by a key, a switch by Space and any other value by `]`, or by `[` where it is at its last.
fn change(reader: &mut UiDescriptionReader, label: &str) {
    let before = shown(reader, label).to_string();
    open_presets(reader);
    reader.press(Key::Escape);
    assert!(reader.move_to(label), "the cursor reaches {label} from Preset");
    for key in [if reader.is_on(label).is_some() { Key::Space } else { STEP_UP }, STEP_DOWN] {
        if shown(reader, label) == before {
            reader.press(key);
        }
    }
    assert_ne!(shown(reader, label), before, "{label} changes");
}

/// The settings that no preset sets stay as they are, whichever preset is chosen.
#[test]
fn a_preset_leaves_every_other_setting_as_it_is() {
    let mut reader = on_page();
    for label in LEFT_ALONE {
        change(&mut reader, label);
    }
    let cell_unit = format!("{}{UNIT_SUFFIX}", CELL.name());
    let set = [
        BAR.name(),
        ACCENTS.name(),
        CELL.name(),
        &cell_unit,
        TUNING.name(),
        POSITION.name(),
        STRINGS.name(),
        SINGLE_NOTES.name(),
        LET_RING.name(),
        SPREAD.name(),
        FADE.name(),
        SHAPE.name(),
        STROKES.name(),
    ];
    let before = without(&saved(&reader), &set);
    assert_eq!(before.pairs().len(), LEFT_ALONE.len(), "each differs from its default");
    for name in PRESETS {
        choose(&mut reader, name);
        assert_eq!(without(&saved(&reader), &set), before, "{name}");
    }
}

/// Every scene of the guitar's set shows its preset by name, but the last, whose bar is one of its own.
#[test]
fn each_scene_of_the_guitars_set_shows_its_preset_by_name() {
    let mut reader = UiDescriptionReader::of(window_of(Path::new(GUITAR_SET)));
    for (scene, expected) in SCENES {
        let has_clip = |track: &String| reader.clip(track, scene).is_some();
        let track = reader.track_names().into_iter().find(has_clip).expect("the scene's guitar");
        assert!(reader.click_cell(&track, scene, UiClickCount::Double));
        assert!(reader.click(MSG_TAB_LABEL, UiClickCount::Single));
        assert_eq!(preset(&reader), Some(expected), "{scene}");
        if expected.is_empty() {
            assert_eq!(reader.value(MSG_BAR_LABEL), Some(MSG_OWN_BAR));
        }
        reader.press(Key::Escape);
    }
}
