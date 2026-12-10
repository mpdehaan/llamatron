// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Effects tab.
use llamatron_core::data::Data;
use llamatron_core::editing::edited::Editor;
use llamatron_core::editing::facts::Facts;
use llamatron_core::editing::plain::Plain;
use llamatron_model::file::constants::file_format::{InstrumentSetting, FLUIDSYNTH_DEVICE};
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::setlist::Setlist;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{EFFECT, EFFECTS};
use llamatron_synthesis::effects::multitap::constants::{NAME, TAP2_ON};
use llamatron_synthesis::effects::multitap::text::{
    MSG_EFFECT_MODE_LABEL, MSG_EFFECT_TAP_LABEL, MSG_EFFECT_TIME_CHANGE_LABEL,
};
use llamatron_synthesis::effects::multitap::MULTITAP;
use llamatron_synthesis::effects::text::MSG_EFFECT_MIX_LABEL;
use llamatron_synthesis::effects::{self, tilt_eq, REGISTRY};
use llamatron_synthesis::{Condition, Layout, LayoutItem, Part, Preset};

use super::tests::{
    built_in_fish, edit_field, engine_app, fish, fish_key, labels_of, map, sound_of,
};
use super::wiring::Write;
use super::*;
use crate::constants::spec::BYPASS;
use crate::document::settings::drums_from;
use crate::fields::field::Edit;
use crate::fields::plain_data::data_of;
use crate::playback::sound_spec::{fluid_channel_effects, synth_spec};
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
    let effects = fluid_channel_effects(&instrument);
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

/// The values the Effects tab could write to a row other than the one it plays, each as the edit that writes it and
/// the plain value it then plays: both ends of a range, another choice, or the other side of a switch.
fn other_values(facts: &Facts) -> Vec<(Edit, Plain)> {
    if let Some(choices) = &facts.choices {
        let other = choices.iter().find(|choice| choice.value != facts.played);
        let edit = other.and_then(|choice| match &choice.value {
            Plain::Text(word) => Some(Edit::Choice(word.clone())),
            Plain::Whole(number) => Some(Edit::Number(*number)),
            _ => None,
        });
        return edit.into_iter().zip(other.map(|choice| choice.value.clone())).collect();
    }
    if let Some((lowest, highest)) = facts.range {
        let ends = [lowest, highest].into_iter().filter(|end| facts.played != Plain::Whole(*end));
        return ends.map(|end| (Edit::Number(end), Plain::Whole(end))).collect();
    }
    match facts.played {
        Plain::Flag(on) => vec![(Edit::Toggle(!on), Plain::Flag(!on))],
        _ => Vec::new(),
    }
}

/// The label a row of the first effect block shows by on the Effects tab: filled with the block's number and, for a
/// row in a line of cells, the line's place.
fn first_block_label(facts: &Facts) -> String {
    let mut fills = vec![(fill::NUMBER, 1.into())];
    fills.extend(facts.line.map(|line| (fill::TAP, line.place.into())));
    named(facts.label, &fills)
}

/// Edits the field of a label on the instrument's Effects tab as a person does, a cell of a line of cells included.
fn edit_on_effects_tab(app: &mut App, label: &str, edit: Edit) {
    let editor = InstrumentEditor { name: fish_key() };
    let sound = Sound::of(editor.instrument(app).expect(test_names::FISH));
    let mut wiring = Wiring::of(&editor);
    let tab = editor.effects_tab(app, &sound, &mut wiring);
    let fields = tab.columns.into_iter().flat_map(|column| column.fields);
    let mut every_field = fields.flat_map(|field| [field.cells().to_vec(), vec![field]].concat());
    let field = every_field.find(|field| field.label == label);
    let field = field.unwrap_or_else(|| panic!("{label} is on the Effects tab"));
    field.handle(app, edit).expect("the field answers the edit");
}

/// What every setting of an effect's block plays, by its file key.
fn played_settings(effect_editor: &Editor, block: &Data) -> Vec<(&'static str, Plain)> {
    let rows = (effect_editor.columns)(block).into_iter().flat_map(|column| column.rows);
    rows.filter_map(|row| Some((row.facts.setting?, row.facts.played))).collect()
}

/// Whether writing a setting of an effect moves the effect to a starting point of its own, changing other settings.
fn starts_somewhere(part: &Part, setting: &str) -> bool {
    part.changes.iter().any(|change| change.key == setting)
}

/// Every setting of every effect, written on the Effects tab at another value, plays what was written in the block and
/// in the sound the engine is sent; every other setting of the block plays as it did, although settings of several
/// items share labels; and the block keeps its effect and its Bypass, which are the block's own.
#[test]
fn every_effect_setting_written_on_the_effects_tab_lands_alone_and_keeps_its_block() {
    for entry in REGISTRY {
        let name = entry.part.name;
        let effect_editor = effects::editor(name).expect("every effect has an object");
        let rows: Vec<_> = (effect_editor.columns)(&effect_block(name, Bypass::Off))
            .into_iter()
            .flat_map(|column| column.rows)
            .collect();
        assert!(
            rows.iter().any(|row| !other_values(&row.facts).is_empty()),
            "{name} writes nothing"
        );
        for row in rows {
            let Some(setting) = row.facts.setting else { continue };
            let label = first_block_label(&row.facts);
            for (edit, written) in other_values(&row.facts) {
                let written =
                    Written { entry, setting, label: label.clone(), edit, plays: written };
                written.lands_alone();
                written.keeps_bypass();
            }
        }
    }
}

/// Whether an effect block is bypassed, which the block holds and a write to its effect keeps.
#[derive(Clone, Copy)]
enum Bypass {
    Off,
    On,
}

/// A block of an effect, bypassed or not.
fn effect_block(name: &str, bypass: Bypass) -> Data {
    let bypassed = matches!(bypass, Bypass::On);
    map(&[(EFFECT, Data::text(name)), (BYPASS, Data::Bool(bypassed))])
}

/// A value written to a setting of an effect on the Effects tab, as the edit that writes it and the value it plays.
struct Written {
    entry: &'static effects::Entry,
    setting: &'static str,
    /// The label its field shows by on the Effects tab.
    label: String,
    edit: Edit,
    plays: Plain,
}

impl Written {
    fn context(&self) -> String {
        format!("{} {} {:?}", self.entry.part.name, self.setting, self.plays)
    }

    /// The instrument after the value is written into its only block, bypassed or not.
    fn app_after(&self, bypass: Bypass) -> App {
        let block = effect_block(self.entry.part.name, bypass);
        let mut app = engine_app(built_in_fish(sound_of(
            spec::ASHEVILLE,
            &[(EFFECTS, Data::List(vec![block]))],
        )));
        edit_on_effects_tab(&mut app, &self.label, self.edit.clone());
        app
    }

    /// The value plays in the block and in what the engine is sent, every other setting plays as it did, and the
    /// block keeps its effect.
    fn lands_alone(&self) {
        let name = self.entry.part.name;
        let effect_editor = effects::editor(name).expect("every effect has an object");
        let before = played_settings(&effect_editor, &effect_block(name, Bypass::Off));
        let app = self.app_after(Bypass::Off);
        let editor = InstrumentEditor { name: fish_key() };
        let sound = Sound::of(editor.instrument(&app).expect(test_names::FISH));
        assert_eq!(sound.effect_setting(1, EFFECT), Data::text(name), "{}", self.context());
        let after = played_settings(&effect_editor, &sound.item(EFFECTS, 1));
        let played = |setting: &str| after.iter().find(|(each, _)| *each == setting);
        assert_eq!(
            played(self.setting).map(|(_, now)| now),
            Some(&self.plays),
            "{}",
            self.context()
        );
        if !starts_somewhere(self.entry.part, self.setting) {
            let moved = before
                .iter()
                .filter(|(other, _)| *other != self.setting)
                .find(|(other, was)| played(other).is_some_and(|(_, now)| now != was));
            assert!(moved.is_none(), "{}: {moved:?} moved", self.context());
        }
        let drums_from = drums_from(app.document.setlist());
        let sent = synth_spec(&sound, drums_from);
        let sent_blocks = sent.get(EFFECTS).and_then(Data::as_list);
        let sent_block = sent_blocks.and_then(|blocks| blocks.first()).cloned();
        let sent_value = sent_block.and_then(|block| block.get(self.setting).cloned());
        assert_eq!(
            sent_value,
            data_of(self.plays.clone()),
            "{}: the engine is sent it",
            self.context()
        );
    }

    /// A bypassed block stays bypassed, with its effect.
    fn keeps_bypass(&self) {
        let app = self.app_after(Bypass::On);
        let editor = InstrumentEditor { name: fish_key() };
        let sound = Sound::of(editor.instrument(&app).expect(test_names::FISH));
        let name = self.entry.part.name;
        assert_eq!(sound.effect_setting(1, EFFECT), Data::text(name), "{}", self.context());
        assert_eq!(sound.effect_setting(1, BYPASS), Data::Bool(true), "{}", self.context());
    }
}

#[test]
fn choosing_analog_starts_multitap_on_its_warm_dotted_echo() {
    let multitap = map(&[(EFFECT, Data::text(NAME))]);
    let mut app = engine_app(built_in_fish(sound_of(
        spec::ASHEVILLE,
        &[(EFFECTS, Data::List(vec![multitap]))],
    )));
    let mode = named(MSG_EFFECT_MODE_LABEL, &[(fill::NUMBER, 1.into())]);
    edit_on_effects_tab(&mut app, &mode, Edit::Choice(spec::ANALOG.to_string()));
    let editor = InstrumentEditor { name: fish_key() };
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
    let mut wiring = Wiring::of(&editor);
    let fields = editor.effects_tab(&app, &sound, &mut wiring).columns[0].fields.clone();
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
        let app = engine_app(built_in_fish(sound_of(
            spec::BASIC,
            &[(EFFECTS, Data::List(vec![map(&effect)]))],
        )));
        let editor = InstrumentEditor { name: fish_key() };
        let sound = Sound::of(editor.instrument(&app).expect(test_names::FISH));
        let mut wiring = Wiring::of(&editor);
        editor.effects_tab(&app, &sound, &mut wiring).columns[0].fields.clone()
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
