// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Effects tab.
use llamatron_core::data::Data;
use llamatron_core::editing::facts::Facts;
use llamatron_core::editing::plain::Plain;
use llamatron_model::file::constants::file_format::{InstrumentSetting, FLUIDSYNTH_DEVICE};
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::setlist::Setlist;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{EFFECT, EFFECTS};
use llamatron_synthesis::effects::multitap::constants::{NAME, TAP1_LEVEL, TAP2_ON, TAP3_LEVEL};
use llamatron_synthesis::effects::multitap::text::{
    MSG_EFFECT_TAP_LABEL, MSG_EFFECT_TIME_CHANGE_LABEL,
};
use llamatron_synthesis::effects::multitap::MULTITAP;
use llamatron_synthesis::effects::text::MSG_EFFECT_MIX_LABEL;
use llamatron_synthesis::effects::{self, tilt_eq, REGISTRY};
use llamatron_synthesis::{Condition, Layout, LayoutItem, Preset};

use super::tests::{
    built_in_fish, edit_field, engine_app, fish, fish_key, instrument_of, labels_of, map, sound_of,
};
use super::wiring::Write;
use super::*;
use crate::constants::spec::BYPASS;
use crate::fields::field::Edit;
use crate::prelude::*;
use crate::testing::test_names;

/// A FluidSynth instrument's FX tab stores its effects where a built-in synth's are, in its sound's effect blocks, and
/// what plays its channel takes them.
#[test]
fn a_fluidsynth_instruments_effects_are_stored_as_a_built_in_synths_are() {
    let mut app = engine_app(fish(&[(InstrumentSetting::DEVICE, Data::text(FLUIDSYNTH_DEVICE))]));
    let editor = InstrumentEditor { name: fish_key() };
    let first_block = Write::Item(EFFECTS, 1, EFFECT);
    let tilt = tilt_eq::constants::NAME;
    edit_field(&editor, &mut app, first_block, Edit::Choice(tilt.to_string()));
    let instrument = match app.document.setlist().instrument(&fish_key()) {
        Some(instrument) => instrument.clone(),
        _ => panic!("the instrument"),
    };
    assert_eq!(Sound::of(&instrument).effect_setting(1, EFFECT), Data::text(tilt));
    let effects = crate::playback::sound_spec::instrument_effects(&instrument);
    let first = effects.as_list().and_then(|blocks| blocks.first());
    assert_eq!(first.and_then(|block| block.get(EFFECT)), Some(&Data::text(tilt)));
    let written = dump_file_layout(&as_file_layout(&app.document.setlist().to_data()));
    let read = Setlist::read_text(&written).expect("a saved set reads");
    let saved = read.instrument(&fish_key()).expect("the saved instrument");
    assert_eq!(
        Sound::of(saved).effect_setting(1, EFFECT),
        Data::text(tilt),
        "a saved set keeps it"
    );
}

/// The Effects tab stores each of MultiTap's taps in its own setting, although the four taps' rows share one label.
#[test]
fn each_multitap_tap_stores_its_own_level() {
    let multitap = map(&[(EFFECT, Data::text(NAME)), (BYPASS, Data::Bool(true))]);
    let mut app = engine_app(built_in_fish(sound_of(
        spec::ASHEVILLE,
        &[(EFFECTS, Data::List(vec![multitap]))],
    )));
    let editor = InstrumentEditor { name: fish_key() };
    let sound_of_fish = |app: &App| match app.document.setlist().instrument(&fish_key()) {
        Some(instrument) => Sound::of(instrument),
        _ => panic!("the instrument"),
    };
    let first_tap = sound_of_fish(&app).effect_setting(1, TAP1_LEVEL);
    let typed = 33;
    edit_field(&editor, &mut app, Write::Item(EFFECTS, 1, TAP3_LEVEL), Edit::Number(typed));
    let sound = sound_of_fish(&app);
    assert_eq!(sound.effect_setting(1, TAP3_LEVEL), Data::whole(typed));
    assert_eq!(sound.effect_setting(1, TAP1_LEVEL), first_tap, "tap 1 stays as it was");
    assert_eq!(sound.effect_setting(1, EFFECT), Data::text(NAME), "the block keeps its effect");
    assert_eq!(sound.effect_setting(1, BYPASS), Data::Bool(true), "the block keeps its Bypass");
}

/// A value the Effects tab could write to a row other than the one it plays, as the edit that writes it and the plain
/// value it then plays; None for a row offering nothing else.
fn other_value(facts: &Facts) -> Option<(Edit, Plain)> {
    if let Some(choices) = &facts.choices {
        let other = choices.iter().find(|choice| choice.value != facts.played)?;
        let edit = match &other.value {
            Plain::Text(word) => Edit::Choice(word.clone()),
            Plain::Whole(number) => Edit::Number(*number),
            _ => return None,
        };
        return Some((edit, other.value.clone()));
    }
    if let Some((lowest, highest)) = facts.range {
        let number = if facts.played == Plain::Whole(lowest) { highest } else { lowest };
        return Some((Edit::Number(number), Plain::Whole(number)));
    }
    match facts.played {
        Plain::Flag(on) => Some((Edit::Toggle(!on), Plain::Flag(!on))),
        _ => None,
    }
}

/// Every setting of every effect, written on the Effects tab, plays what was written, and the block keeps its effect
/// and its Bypass, which are the block's own.
#[test]
fn every_effect_setting_written_on_the_effects_tab_lands_and_keeps_its_block() {
    let editor = InstrumentEditor { name: fish_key() };
    for entry in REGISTRY {
        let name = entry.part.name;
        let block = map(&[(EFFECT, Data::text(name)), (BYPASS, Data::Bool(true))]);
        let effect_editor = effects::editor(name).expect("every effect has an object");
        let rows: Vec<_> =
            (effect_editor.columns)(&block).into_iter().flat_map(|column| column.rows).collect();
        assert!(rows.iter().any(|row| other_value(&row.facts).is_some()), "{name} writes nothing");
        for row in rows {
            let Some(setting) = row.facts.setting else { continue };
            let Some((edit, written)) = other_value(&row.facts) else { continue };
            let mut app = engine_app(built_in_fish(sound_of(
                spec::ASHEVILLE,
                &[(EFFECTS, Data::List(vec![block.clone()]))],
            )));
            edit_field(&editor, &mut app, Write::Item(EFFECTS, 1, setting), edit);
            let instrument = editor.instrument(&app).expect(test_names::FISH).clone();
            let sound = Sound::of(&instrument);
            assert_eq!(sound.effect_setting(1, EFFECT), Data::text(name), "{name} {setting}");
            assert_eq!(sound.effect_setting(1, BYPASS), Data::Bool(true), "{name} {setting}");
            let stored = sound.item(EFFECTS, 1);
            let after = (effect_editor.columns)(&stored).into_iter().flat_map(|column| column.rows);
            let played = after.into_iter().find(|row| row.facts.setting == Some(setting));
            let played = played.map(|row| row.facts.played);
            assert_eq!(played, Some(written), "{name} {setting}");
        }
    }
}

#[test]
fn choosing_analog_starts_multitap_on_its_warm_dotted_echo() {
    let multitap = map(&[(EFFECT, Data::text(NAME))]);
    let mut app = engine_app(built_in_fish(sound_of(
        spec::ASHEVILLE,
        &[(EFFECTS, Data::List(vec![multitap]))],
    )));
    let editor = InstrumentEditor { name: fish_key() };
    let mode = Write::Item(EFFECTS, 1, spec::MODE);
    edit_field(&editor, &mut app, mode, Edit::Choice(spec::ANALOG.to_string()));
    let instrument = match app.document.setlist().instrument(&fish_key()) {
        Some(instrument) => instrument.clone(),
        _ => panic!("the instrument"),
    };
    let sound = Sound::of(&instrument);
    let described = &MULTITAP;
    let analog = described
        .changes
        .iter()
        .find(|change| change.key == spec::MODE && change.value == spec::ANALOG)
        .expect("MultiTap starts somewhere new on Analog");
    for (name, preset) in analog.sets {
        assert_eq!(sound.effect_setting(1, name), Preset::to_data(*preset), "{name}");
    }
    let mut wiring = Wiring::of(&InstrumentEditor { name: fish_key() });
    let fields = InstrumentEditor::effects_tab(&sound, &mut wiring).columns[0].fields.clone();
    let numbered = |label: &str| named(label, &[(fill::NUMBER, 1.into())]);
    let shown = labels_of(&fields);
    let Layout::Items(items) = described.layout else {
        panic!("MultiTap lays out its own items");
    };
    let analog_only = items.iter().filter_map(|item| match item {
        LayoutItem::When(Condition::Is(key, value), setting)
            if *key == spec::MODE && *value == spec::ANALOG =>
        {
            Some(setting.label)
        }
        _ => None,
    });
    for label in analog_only {
        assert!(shown.contains(&numbered(label).as_str()), "{label}");
    }
    assert!(!shown.contains(&numbered(MSG_EFFECT_TIME_CHANGE_LABEL).as_str()));
}

#[test]
fn multitap_shows_its_taps_as_rows_of_switch_time_and_level() {
    let fields_of = |more: &[(&str, Data)]| {
        let mut effect = vec![(EFFECT, Data::text(NAME))];
        effect.extend(more.iter().cloned());
        let instrument = instrument_of(&built_in_fish(sound_of(
            spec::BASIC,
            &[(EFFECTS, Data::List(vec![map(&effect)]))],
        )));
        let mut wiring = Wiring::of(&InstrumentEditor { name: fish_key() });
        InstrumentEditor::effects_tab(&Sound::of(&instrument), &mut wiring).columns[0]
            .fields
            .clone()
    };
    let synced = fields_of(&[]);
    let (first_tap_level, mix_percent) = (70, 35);
    let numbered = |label: &str| named(label, &[(fill::NUMBER, 1.into())]);
    let tapped = |label: &str, tap: usize| {
        named(label, &[(fill::NUMBER, 1.into()), (fill::TAP, tap.into())])
    };
    let taps: Vec<&Field> = synced.iter().filter(|field| field.is_cells()).collect();
    let (tap_count, time_cell) = (4, 2);
    assert_eq!(taps.len(), tap_count);
    let times: Vec<String> =
        taps.iter().map(|tap| tap.cells()[1].value().trim_end().to_string()).collect();
    assert_eq!(times, ["1/8", "1/4", "1/4d", "1/2"]);
    assert!(taps.iter().all(|tap| tap.cells()[0].value() == marks::MSG_TOGGLE_ON));
    assert!(taps[0].cells()[time_cell].value().ends_with(&named(
        synths::MSG_SOUND_PERCENT_SHOWN,
        &[(fill::NUMBER, first_tap_level.into())]
    )));
    assert_eq!(taps[0].label, tapped(MSG_EFFECT_TAP_LABEL, 1));
    let bypass = synced.last().expect("a Bypass last");
    assert_eq!(bypass.label, synths::MSG_BYPASS_LABEL);
    assert_eq!(bypass.value(), marks::MSG_FIELD_TOGGLE_OFF);
    let mix =
        synced.iter().find(|field| field.label == numbered(MSG_EFFECT_MIX_LABEL)).expect("a Mix");
    assert!(
        mix.value().ends_with(&named(
            synths::MSG_SOUND_PERCENT_SHOWN,
            &[(fill::NUMBER, mix_percent.into())]
        )),
        "{}",
        mix.value()
    );
    let free = fields_of(&[(spec::SYNC, Data::Bool(false))]);
    let first_tap_milliseconds = 250;
    let first = free.iter().find(|field| field.is_cells()).expect("a tap row");
    let first_time = first.cells()[1].value();
    let milliseconds =
        named(synths::MSG_MILLISECONDS_SHOWN, &[(fill::NUMBER, first_tap_milliseconds.into())]);
    assert!(first_time.trim_end().ends_with(&milliseconds), "{first_time}");
    let second_off = fields_of(&[(TAP2_ON, Data::Bool(false))]);
    let switches: Vec<bool> = second_off
        .iter()
        .filter(|field| field.is_cells())
        .map(|tap| tap.cells()[0].value() == marks::MSG_TOGGLE_ON)
        .collect();
    assert_eq!(switches, [true, false, true, true]);
}
