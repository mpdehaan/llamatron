// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Type in the box of one part of a track's instrument changes that part alone, every other part staying as a person
//! made it, where Type above the tiles loads a whole sound; one undo gives back each.

use std::collections::BTreeMap;

use llamatron_core::data::Data;
use llamatron_drawing::part_drawing::PartDrawing;
use llamatron_model::commands::command::Command;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_strings::synths::{
    MSG_AMP_TAB, MSG_FILTER_TAB, MSG_OSCILLATORS_TAB, MSG_PART_TYPE_LABEL, MSG_PRESET_LABEL,
    MSG_TO_AMP_LABEL, MSG_TO_FILTER_LABEL,
};
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;

use crate::testing::constants::{TEST_TRACK, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::choose;
use crate::window::tests::dropped_routes::{choose_effect, choose_route, choose_type, routes};
use crate::window::tests::instrument_page::open_instrument_tab;
use crate::window::tests::presets::{choose_in, own_sound};

const OH3: &str = "Oh3";
const DRONE: &str = "Drone";
const ENV_1: &str = "Env 1 (amp)";
const ENV_2: &str = "Env 2 (filter)";
const ENV_3: &str = "Env 3";
const MOD_1: &str = "Mod 1";
const FX_1: &str = "FX 1";
/// A lane of the Mod Matrix that Oh3's plain sound does not use, and the route the tests put there.
const FREE_LANE: usize = 5;
const ROUTE: (&str, &str) = ("Velocity", "Filter / Cutoff");
const STEP_UP: Key = Key::Character(']');
const STEPS: usize = 3;

/// A setting of a tab's box stepped up a few times.
pub(super) fn tune(reader: &mut UiDescriptionReader, tab: &str, label: &str) {
    assert!(reader.click(tab, UiClickCount::Single), "the page shows {tab}");
    assert!(reader.click(label, UiClickCount::Single), "{tab} shows {label}");
    for _ in 0..STEPS {
        reader.press(STEP_UP);
    }
}

/// The track's instrument playing Oh3's plain sound, its filter, an envelope, a route and an effect then changed by
/// hand.
pub(super) fn on_a_tuned_oh3() -> UiDescriptionReader {
    let mut reader = open_instrument_tab(TEST_TRACK, MSG_OSCILLATORS_TAB);
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, OH3);
    tune(&mut reader, MSG_FILTER_TAB, "Cutoff");
    tune(&mut reader, ENV_2, "Decay");
    choose_route(&mut reader, FREE_LANE, ROUTE);
    choose_effect(&mut reader, "Chorus");
    assert!(reader.wait_for_pictures());
    reader
}

/// The words of the parts of a sound that are other than in another.
fn changed_parts(before: Option<&Data>, after: Option<&Data>) -> Vec<String> {
    let entries = |sound: Option<&Data>| sound.and_then(Data::as_map).map(<[_]>::to_vec);
    let (before, after) = (entries(before).unwrap_or_default(), entries(after).unwrap_or_default());
    let names = before.iter().chain(&after).filter_map(|(name, _)| name.as_str());
    let mut names: Vec<String> = names.map(str::to_string).collect();
    names.sort();
    names.dedup();
    let part = |sound: &[(Data, Data)], name: &str| {
        let found = sound.iter().find(|(each, _)| each.as_str() == Some(name));
        found.map(|(_, part)| part.clone())
    };
    names.retain(|name| part(&before, name) != part(&after, name));
    names
}

/// The parts of the instrument shown whose drawings are other than before, by their keys.
fn changed_drawings(
    before: &BTreeMap<String, PartDrawing>,
    reader: &UiDescriptionReader,
) -> Vec<String> {
    reader
        .part_pictures()
        .iter()
        .filter(|(part, drawing)| before.get(*part) != Some(*drawing))
        .map(|(part, _)| part.clone())
        .collect()
}

/// Down from the tiles goes to the Oscillators' Type, its box's first row; ENTER opens its dropdown and a name typed
/// chooses it: the oscillators alone change, with how many Voices they play, in the set and in their picture, Preset is blank, Type above the tiles
/// names the new oscillators, and one undo gives all of it back.
#[test]
fn type_in_the_oscillators_box_changes_the_oscillators_alone() {
    let mut reader = on_a_tuned_oh3();
    let before = own_sound(&reader);
    let drawings = reader.part_pictures().clone();
    let every_route = routes(&mut reader);

    assert!(reader.click(MSG_OSCILLATORS_TAB, UiClickCount::Single));
    reader.press(Key::Down);
    assert_eq!(reader.cursor_name().as_deref(), Some(MSG_PART_TYPE_LABEL), "its first row");
    reader.press(Key::Enter);
    for letter in DRONE.chars() {
        reader.press(Key::Character(letter));
    }
    reader.press(Key::Enter);
    assert_eq!(reader.value(MSG_PART_TYPE_LABEL), Some(DRONE));
    let changed = changed_parts(before.as_ref(), own_sound(&reader).as_ref());
    assert_eq!(changed, [spec::OSCILLATORS, spec::VOICES], "nothing else in the set");
    assert!(reader.wait_for_pictures());
    assert_eq!(changed_drawings(&drawings, &reader), [spec::OSCILLATORS], "no other picture");
    let above = |reader: &UiDescriptionReader, label: &str| {
        let page = reader.details().expect("the page");
        let field = page.fields_above_tabs().find(|field| field.label == label);
        field.map(|field| field.value_text.clone())
    };
    assert_eq!(above(&reader, MSG_PART_TYPE_LABEL).as_deref(), Some(DRONE));
    assert_eq!(above(&reader, MSG_PRESET_LABEL).as_deref(), Some(""), "the sound is no preset's");
    assert_eq!(routes(&mut reader), every_route);

    reader.press(UNDO_KEY);
    assert_eq!(own_sound(&reader), before, "one undo");
    assert_eq!(above(&reader, MSG_PART_TYPE_LABEL).as_deref(), Some(OH3));
}

/// Type above the tiles replaces every part with the first preset of the type chosen, and one undo gives the sound made
/// by hand back.
#[test]
fn type_above_the_tiles_replaces_every_part() {
    let mut reader = on_a_tuned_oh3();
    let before = own_sound(&reader);
    choose_in(&mut reader, MSG_PART_TYPE_LABEL, DRONE);
    let changed = changed_parts(before.as_ref(), own_sound(&reader).as_ref());
    for part in [spec::OSCILLATORS, SoundWords::FILTER, spec::ENVELOPES, spec::EFFECTS] {
        assert!(changed.iter().any(|name| name == part), "{part} is replaced: {changed:?}");
    }
    assert_ne!(reader.value(MSG_PRESET_LABEL), Some(""), "a preset is loaded");
    reader.press(UNDO_KEY);
    assert_eq!(own_sound(&reader), before, "one undo");
}

/// To Amp and To Filter are the row under Type, on a synth that starts with them on and on one that starts with them off
/// or with no filter, and are there after each click on them; a second click on the same place puts the switch back.
#[test]
fn a_second_click_on_the_same_place_puts_an_envelopes_connection_back() {
    let cases = [
        ("Basic", None, ENV_1, MSG_TO_AMP_LABEL, true),
        ("Basic", None, ENV_2, MSG_TO_FILTER_LABEL, true),
        ("Guitar", None, ENV_1, MSG_TO_AMP_LABEL, false),
        ("Guitar", Some("Ladder"), ENV_2, MSG_TO_FILTER_LABEL, true),
    ];
    for (synth, filter, envelope, switch, is_on) in cases {
        let mut reader = open_instrument_tab(TEST_TRACK, MSG_OSCILLATORS_TAB);
        choose_in(&mut reader, MSG_PART_TYPE_LABEL, synth);
        if let Some(filter) = filter {
            choose_type(&mut reader, MSG_FILTER_TAB, filter);
        }
        assert!(reader.click(envelope, UiClickCount::Single), "the page shows {envelope}");
        let id = reader.field(switch).and_then(|field| field.id().cloned());
        let place = Focus::Field(id.expect("the box shows the switch"));
        for expected in [is_on, !is_on, is_on, !is_on] {
            let rows = [MSG_PART_TYPE_LABEL, switch];
            let labels = reader.tab_fields_first().map(|field| field.label.as_str());
            assert!(labels.take(rows.len()).eq(rows), "{switch} is under Type on {synth}");
            assert_eq!(reader.is_on(switch), Some(expected), "{switch} of {synth}");
            // The page follows a click on a switch's square with Toggle.
            assert!(reader.click_place(&place, UiClickCount::Single));
            reader.send(choose(Command::Toggle));
        }
    }
}

/// The type of each other part, chosen in that part's own box, changes that part alone.
#[test]
fn the_type_of_each_part_changes_that_part_alone() {
    let parts = [
        (MSG_FILTER_TAB, "Multimode", SoundWords::FILTER),
        (MSG_AMP_TAB, "OTA", spec::AMP),
        (ENV_1, "ADSR", spec::ENVELOPES),
        (ENV_2, "ADSR", spec::ENVELOPES),
        (ENV_3, "AR", spec::ENVELOPES),
        (MOD_1, "Snail", spec::LFOS),
    ];
    for (tab, kind, part) in parts {
        let mut reader = on_a_tuned_oh3();
        let before = own_sound(&reader);
        choose_type(&mut reader, tab, kind);
        let changed = changed_parts(before.as_ref(), own_sound(&reader).as_ref());
        assert_eq!(changed, [part], "{tab} set to {kind}");
        reader.press(UNDO_KEY);
        assert_eq!(own_sound(&reader), before, "{tab}: one undo");
    }
    let mut reader = on_a_tuned_oh3();
    let before = own_sound(&reader);
    choose_effect(&mut reader, "Tape");
    let changed = changed_parts(before.as_ref(), own_sound(&reader).as_ref());
    assert_eq!(changed, [spec::EFFECTS], "{FX_1}");
}
