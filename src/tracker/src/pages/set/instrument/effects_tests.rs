// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Effects tab.
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::{RowIndex, SavedObjectAccess};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_model::file::constants::file_format::{InstrumentWords, SoundEngineWords};
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::setlist::Setlist;
use llamatron_session::document::settings::drums_from;
use llamatron_session::document::sound_tabs::SoundTabKind;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_session::playback::sound_spec::{fluid_channel_effects, synth_spec};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{BYPASS, EFFECT, EFFECTS};
use llamatron_synthesis::effects::multitap::constants::{NAME, TAP2_ON};
use llamatron_synthesis::effects::multitap::text::{
    MSG_EFFECT_DARKNESS_LABEL, MSG_EFFECT_MODE_LABEL, MSG_EFFECT_NOISE_LABEL, MSG_EFFECT_TAP_LABEL,
    MSG_EFFECT_TIME_CHANGE_LABEL,
};
use llamatron_synthesis::effects::text::{
    MSG_EFFECT_BLOCK_LABEL, MSG_EFFECT_MIX_LABEL, MSG_FLUTTER_LABEL, MSG_WOW_LABEL,
};
use llamatron_synthesis::effects::{self, tilt_eq, REGISTRY};
use llamatron_synthesis::synth::sound::{block, editor};

use super::tests::{built_in_fish, engine_app, fish, fish_key, labels_of, map, sound_of};
use super::*;
use crate::fields::field::Edit;
use crate::prelude::*;
use crate::testing::test_names;

/// A FluidSynth instrument's FX tab stores its effects where a built-in synth's are, in its sound's effect blocks, and
/// what plays its channel takes them.
#[test]
fn a_fluidsynth_instruments_effects_are_stored_as_a_built_in_synths_are() {
    let fluidsynth = Data::text(SoundEngineWords::FLUIDSYNTH);
    let mut app = engine_app(fish(&[(InstrumentWords::SOUND_ENGINE, fluidsynth)]));
    let tilt = tilt_eq::constants::NAME;
    let first_block = named(MSG_EFFECT_BLOCK_LABEL, &[(fill::NUMBER, 1.into())]);
    edit_on_effects_tab(&mut app, &first_block, Edit::Choice(tilt.to_string()));
    let instrument = match app.session.document.setlist().instrument(&fish_key()) {
        Some(instrument) => instrument.clone(),
        _ => panic!("the instrument"),
    };
    assert_eq!(first_effect(&Sound::of(&instrument)), tilt);
    let effects = fluid_channel_effects(&instrument);
    let first = effects.as_list().and_then(|blocks| blocks.first());
    assert_eq!(first.and_then(|block| block.get(EFFECT)), Some(&Data::text(tilt)));
    let written = dump_file_layout(&as_file_layout(&app.session.document.setlist().to_data()));
    let read = Setlist::read_text(&written).expect("a saved set reads");
    let saved = read.instrument(&fish_key()).expect("the saved instrument");
    assert_eq!(first_effect(&Sound::of(saved)), tilt, "a saved set keeps it");
}

/// The effect a sound's first block holds.
fn first_effect(sound: &Sound) -> String {
    sound.synth().list_item::<block::EffectBlock>(1).get(&block::EFFECT)
}

/// The values the Effects tab could write to a row other than the one it plays, each as the edit that writes it and
/// the plain value it then plays: both ends of a range, another choice, or the other side of a switch.
fn other_values(facts: &ResolvedRow) -> Vec<(Edit, PlainValue)> {
    if let Some(choices) = &facts.choices {
        let other = choices.iter().find(|choice| choice.value != facts.effective);
        let edit = other.and_then(|choice| match &choice.value {
            PlainValue::Text(word) => Some(Edit::Choice(word.clone())),
            PlainValue::Whole(number) => Some(Edit::Number(*number)),
            _ => None,
        });
        return edit.into_iter().zip(other.map(|choice| choice.value.clone())).collect();
    }
    if let Some((lowest, highest)) = facts.range {
        let ends =
            [lowest, highest].into_iter().filter(|end| facts.effective != PlainValue::Whole(*end));
        return ends.map(|end| (Edit::Number(end), PlainValue::Whole(end))).collect();
    }
    match facts.effective {
        PlainValue::Flag(on) => vec![(Edit::Toggle(!on), PlainValue::Flag(!on))],
        _ => Vec::new(),
    }
}

/// The label a row of the first effect block shows by on the Effects tab: filled with the block's number and, for a
/// row in a line of cells, the line's place.
fn first_block_label(facts: &ResolvedRow) -> String {
    let mut fills = vec![(fill::NUMBER, 1.into())];
    fills.extend(facts.line.map(|line| (fill::TAP, line.place.into())));
    named(facts.label, &fills)
}

/// Edits the field of a label on the instrument's Effects tab as a person does, a cell of a line of cells included.
fn edit_on_effects_tab(app: &mut App, label: &str, edit: Edit) {
    let editor = InstrumentEditor { name: fish_key() };
    let mut wiring = Wiring::of(&editor);
    let tab = editor.sound_tab(app, SoundTabKind::Effects, &mut wiring);
    let fields = tab.columns.into_iter().flat_map(|column| column.fields);
    let mut every_field = fields.flat_map(|field| [field.cells().to_vec(), vec![field]].concat());
    let field = every_field.find(|field| field.label == label);
    let field = field.unwrap_or_else(|| panic!("{label} is on the Effects tab"));
    field.handle(app, edit).expect("the field answers the edit");
}

/// What every setting of an effect's block plays, by its file key.
fn played_settings(
    effect_editor: &SavedObjectAccess,
    block: &Data,
) -> Vec<(&'static str, PlainValue)> {
    let rows =
        (effect_editor.columns)(block, &Data::Null).into_iter().flat_map(|column| column.rows);
    rows.filter_map(|row| Some((row.facts.setting?, row.facts.effective))).collect()
}

/// Every setting of every effect, written on the Effects tab at another value, plays what was written in the block and
/// in the sound the engine is sent; the block plays every setting as the effect's own object stores the value, although
/// settings of several items share labels; and the block keeps its effect and its Bypass, which are the block's own.
#[test]
fn every_effect_setting_written_on_the_effects_tab_lands_alone_and_keeps_its_block() {
    for entry in REGISTRY {
        let name = entry.name;
        let effect_editor = editor(EFFECTS, name).expect("every effect has an object");
        let rows: Vec<_> = (effect_editor.columns)(&effect_block(name, Bypass::Off), &Data::Null)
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
                let key = row.key;
                let written = WrittenEffectSetting {
                    entry,
                    setting,
                    key,
                    label: label.clone(),
                    edit,
                    plays: written,
                };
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
struct WrittenEffectSetting {
    entry: &'static effects::EffectEntry,
    setting: &'static str,
    /// The row of the effect's object that stores it.
    key: RowIndex,
    /// The label its field shows by on the Effects tab.
    label: String,
    edit: Edit,
    plays: PlainValue,
}

impl WrittenEffectSetting {
    fn context(&self) -> String {
        format!("{} {} {:?}", self.entry.name, self.setting, self.plays)
    }

    /// The instrument after the value is written into its only block, bypassed or not.
    fn app_after(&self, bypass: Bypass) -> App {
        let block = effect_block(self.entry.name, bypass);
        let mut app = engine_app(built_in_fish(sound_of(
            spec::ASHEVILLE,
            &[(EFFECTS, Data::List(vec![block]))],
        )));
        edit_on_effects_tab(&mut app, &self.label, self.edit.clone());
        app
    }

    /// The value plays in the block and in what the engine is sent, the block plays every setting as the effect's own
    /// object stores the value, and the block keeps its effect.
    fn lands_alone(&self) {
        let name = self.entry.name;
        let effect_editor = editor(EFFECTS, name).expect("every effect has an object");
        let block = effect_block(name, Bypass::Off);
        let stored = (effect_editor.store)(&block, &Data::Null, self.key, &self.plays)
            .expect("the object takes it");
        let as_stored = played_settings(&effect_editor, &stored);
        let app = self.app_after(Bypass::Off);
        let editor = InstrumentEditor { name: fish_key() };
        let sound = Sound::of(editor.instrument(&app).expect(test_names::FISH));
        assert_eq!(first_effect(&sound), name, "{}", self.context());
        let after = played_settings(&effect_editor, &sound.item(EFFECTS, 1));
        let played = |setting: &str| after.iter().find(|(each, _)| *each == setting);
        assert_eq!(
            played(self.setting).map(|(_, now)| now),
            Some(&self.plays),
            "{}",
            self.context()
        );
        assert_eq!(after, as_stored, "{}", self.context());
        let drums_from = drums_from(app.session.document.setlist());
        let sent = synth_spec(editor.instrument(&app).expect(test_names::FISH), drums_from)
            .expect("the set's drum tuning is a MIDI note");
        let sent_blocks = sent.get(EFFECTS).and_then(Data::as_list);
        let sent_block = sent_blocks.and_then(|blocks| blocks.first()).cloned();
        let sent_value = sent_block.and_then(|block| block.get(self.setting).cloned());
        assert_eq!(
            sent_value,
            self.plays.clone().into_data(),
            "{}: the engine is sent it",
            self.context()
        );
    }

    /// A bypassed block stays bypassed, with its effect.
    fn keeps_bypass(&self) {
        let app = self.app_after(Bypass::On);
        let editor = InstrumentEditor { name: fish_key() };
        let sound = Sound::of(editor.instrument(&app).expect(test_names::FISH));
        let name = self.entry.name;
        assert_eq!(first_effect(&sound), name, "{}", self.context());
        let bypassed = sound.synth().list_item::<block::EffectBlock>(1).get(&block::BYPASS);
        assert!(bypassed, "{}", self.context());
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
    let instrument = match app.session.document.setlist().instrument(&fish_key()) {
        Some(instrument) => instrument.clone(),
        _ => panic!("the instrument"),
    };
    let sound = Sound::of(&instrument);
    let first_block = sound.item(EFFECTS, 1);
    assert_eq!(first_block.get(spec::MODE), Some(&Data::text(spec::ANALOG)));
    assert_eq!(
        first_block.get(TAP2_ON),
        Some(&Data::Bool(false)),
        "the analog echo turns its second tap off"
    );
    let mut wiring = Wiring::of(&editor);
    let fields =
        editor.sound_tab(&app, SoundTabKind::Effects, &mut wiring).columns[0].fields.clone();
    let numbered = |label: &str| named(label, &[(fill::NUMBER, 1.into())]);
    let shown = labels_of(&fields);
    for label in
        [MSG_EFFECT_DARKNESS_LABEL, MSG_EFFECT_NOISE_LABEL, MSG_WOW_LABEL, MSG_FLUTTER_LABEL]
    {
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
        let mut wiring = Wiring::of(&editor);
        editor.sound_tab(&app, SoundTabKind::Effects, &mut wiring).columns[0].fields.clone()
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
