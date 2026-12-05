// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the instrument page.

use llamatron_backend::parts::effects::multitap::names::{NAME, TAP2_ON};
use llamatron_backend::parts::effects::multitap::texts::{
    MSG_EFFECT_TAP_LABEL, MSG_EFFECT_TIME_CHANGE_LABEL,
};
use llamatron_backend::parts::effects::multitap::MULTITAP;
use llamatron_backend::parts::effects::texts::MSG_EFFECT_MIX_LABEL;
use llamatron_backend::parts::effects::{self, pitch_shifter, tilt_eq, REGISTRY};
use llamatron_backend::parts::synth::filters::texts::MSG_CUTOFF;
use llamatron_backend::parts::synth::matrix::texts::{MSG_DESTINATION, MSG_SOURCE};
use llamatron_backend::parts::synth::speeds as lfo_speed;
use llamatron_backend::parts::{Condition, Layout, LayoutItem};
use llamatron_model::file::data::Data;
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::defaults::{DEFAULT_PAN, STARTING_GM_SOUND};
use llamatron_model::schema::tables::limits::{MATRIX_SLOTS, MAX_VOICES};
use llamatron_names::file_format::{
    FileLayout, InstrumentKind, InstrumentRole, InstrumentSetting, ScaleKind, ScaleSetting,
    Section, SongSetting, TrackSetting, FLUIDSYNTH_DEVICE,
};
use llamatron_names::scenario::LEAD;
use llamatron_names::{fill, page_names, test_names};
use llamatron_strings::marks;

use super::lfos::modulator_types;
use super::matrix::sources::{CONTROL_PREFIX, DEFAULT_CC, SOURCES_ONLY};
use super::matrix::{MatrixChoices, SourceCell};
use super::values::{glides_on, listed_types, part_label, sorted_by_name, text, NOT_A_NAME};
use super::wiring::Write;
use super::*;
use crate::document::Document;
use crate::fields::field::Edit;
use crate::fields::field_page::FieldPage;
use crate::fields::gauges::hertz_text;
use crate::fields::handlers::EditOutcome;
use crate::fields::tab_box::Tab;
use crate::main::tracker::Tracker;
use crate::page_core::app::{LARGE_HEIGHT, LARGE_WIDTH};
use crate::playback::instrument_sound::PresetData;
use crate::screen::drawing::BoxCharacters;
use crate::tables::sounds::{setting_control, Control, ENGINES_OF_ROLE, VOICE_PARTS};
use crate::testing::screen_reader::{go_to, press, Screen};
use crate::testing::sets::read_set;

fn edit_field(_editor: &InstrumentEditor, app: &mut App, write: Write, edit: Edit) -> EditOutcome {
    let field = field_writing(app, write).expect("the field");
    let handled = field.handle(app, edit);
    let Some(handled) = handled else {
        panic!("the field answers the edit");
    };
    handled
}

fn field_writing(app: &App, write: Write) -> Option<Field> {
    let editor = InstrumentEditor { name: fish_key() };
    let (_, wiring) = editor.built(app);
    wiring
        .connected
        .into_iter()
        .find(|(found, _)| *found == write)
        .map(|(_, field)| field)
}

fn map(pairs: &[(&str, Data)]) -> Data {
    Data::Map(
        pairs
            .iter()
            .map(|(key, value)| (Data::text(key), value.clone()))
            .collect(),
    )
}

fn sound_of(engine: &str, more: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(spec::ENGINE, Data::text(engine))];
    pairs.extend(more.iter().cloned());
    map(&pairs)
}

fn built_in_fish(sound: Data) -> Data {
    map(&[
        (FileLayout::NAME, Data::text(spec::FISH)),
        (
            InstrumentSetting::KIND,
            Data::text(InstrumentKind::BUILT_IN),
        ),
        (InstrumentSetting::ROLE, Data::text(InstrumentRole::NORMAL)),
        (InstrumentSetting::SOUND, sound),
    ])
}

fn instrument_of(data: &Data) -> Instrument {
    Instrument::from_data(data).expect("the scenario's instrument is valid")
}

fn matrix_choices(engine: &str, slots: &[Data]) -> MatrixChoices {
    let more = [(spec::LFOS, Data::List(slots.to_vec()))];
    let sound = Sound::of(&instrument_of(&built_in_fish(sound_of(engine, &more))));
    MatrixChoices::of(&sound)
}

fn ladder_at(cutoff: i64) -> Instrument {
    let filter = map(&[
        (spec::TYPE, Data::text(spec::LADDER)),
        (spec::CUTOFF, Data::Whole(cutoff.into())),
    ]);
    instrument_of(&built_in_fish(sound_of(
        spec::BASIC,
        &[(spec::FILTER, filter)],
    )))
}

#[test]
fn a_filter_cutoff_shows_in_hertz() {
    let cutoff = 1200;
    let sound = Sound::of(&ladder_at(cutoff));
    let mut wiring = Wiring::of(&InstrumentEditor { name: fish_key() });
    let cutoff_label = part_label(spec::FILTER, MSG_CUTOFF);
    let fields = InstrumentEditor::setting_fields(&sound, spec::FILTER, &mut wiring);
    let field = fields
        .into_iter()
        .find(|field| field.label == cutoff_label)
        .expect("the Ladder shows its Cutoff");
    let hertz = named(synths::MSG_HERTZ_SHOWN, &[(fill::NUMBER, cutoff.into())]);
    assert!(field.value().ends_with(&hertz), "{}", field.value());
}

#[test]
fn a_midi_cc_source_holds_its_number_on_the_row_under_its_lane() {
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let editor = InstrumentEditor { name: fish_key() };
    let lane = 1;
    let source = Write::Item(spec::MATRIX, lane, spec::SOURCE);
    let number_cell = Write::Item(spec::MATRIX, lane, spec::SOURCE_CC);
    let source_read = |app: &App| {
        let editor = InstrumentEditor { name: fish_key() };
        let sound = Sound::of(editor.instrument(app).expect(spec::FISH));
        text(&sound.matrix_setting(lane, spec::SOURCE))
    };
    let cell_shown =
        |app: &App, write: Write| field_writing(app, write).map(|cell| cell.value().to_string());
    let first = format!("{CONTROL_PREFIX}{DEFAULT_CC}");
    let source_cell = source;
    let handled = edit_field(
        &editor,
        &mut app,
        source_cell,
        Edit::Choice(page_names::MIDI_CC.to_string()),
    );
    assert_eq!(source_read(&app), first);
    assert_eq!(handled, EditOutcome::Done, "nothing asked");
    assert_eq!(
        cell_shown(&app, number_cell),
        Some(InstrumentEditor::cc_text(DEFAULT_CC))
    );
    let typed = 20;
    let number_id = number_cell;
    edit_field(&editor, &mut app, number_id, Edit::Number(typed));
    assert_eq!(source_read(&app), format!("{CONTROL_PREFIX}{typed}"));
    edit_field(&editor, &mut app, number_id, Edit::Clear);
    assert_eq!(source_read(&app), first);
    let cleared = field_writing(&app, source).expect("the Source cell");
    let choices = &cleared.choices();
    let before_midi_cc = 2;
    let last_source = choices[choices.len() - before_midi_cc].clone();
    edit_field(&editor, &mut app, source_cell, Edit::Choice(last_source));
    let on_last = field_writing(&app, source).expect("the Source cell");
    assert!(cell_shown(&app, number_cell).is_none(), "no CC row");
    let handled = edit_field(&editor, &mut app, source_cell, on_last.step_edit(1));
    assert_eq!(
        source_read(&app),
        first,
        "] steps onto InstrumentKind::MIDI CC"
    );
    assert_eq!(handled, EditOutcome::Done, "stepping opens nothing");
}

#[test]
fn glide_shows_on_the_oscillators_with_one_voice_and_filter_sharing_on_the_settings_with_more() {
    let labels_with = |voices: i64| {
        let app = engine_app(built_in_fish(sound_of(
            spec::BASIC,
            &[(spec::VOICES, Data::Whole(voices.into()))],
        )));
        let oscillators = tab_named(&app, synths::MSG_OSCILLATORS_TAB);
        let (_, settings) = engine_tabs(&app);
        let mut shown = labels_of(&oscillators.top);
        shown.extend(labels_of(&settings));
        shown
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<String>>()
    };
    let has = |labels: &[String], label: &str| labels.iter().any(|shown| shown == label);
    let (one, several) = (1, 4);
    let mono = labels_with(one);
    assert!(has(&mono, synths::MSG_GLIDE_LABEL));
    assert!(has(&mono, synths::MSG_GLIDE_TIME_LABEL));
    assert!(!has(&mono, synths::MSG_FILTER_SHARING_LABEL));
    let poly = labels_with(several);
    assert!(!has(&poly, synths::MSG_GLIDE_LABEL));
    assert!(has(&poly, synths::MSG_FILTER_SHARING_LABEL));
}

#[test]
fn multitap_shows_its_taps_as_rows_of_switch_time_and_level() {
    let fields_of = |more: &[(&str, Data)]| {
        let mut effect = vec![(spec::EFFECT, Data::text(NAME))];
        effect.extend(more.iter().cloned());
        let instrument = instrument_of(&built_in_fish(sound_of(
            spec::BASIC,
            &[(spec::EFFECTS, Data::List(vec![map(&effect)]))],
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
    let times: Vec<String> = taps
        .iter()
        .map(|tap| tap.cells()[1].value().trim_end().to_string())
        .collect();
    assert_eq!(times, ["1/8", "1/4", "1/4d", "1/2"]);
    assert!(taps
        .iter()
        .all(|tap| tap.cells()[0].is_toggle() && tap.cells()[0].value() == marks::MSG_TOGGLE_ON));
    assert!(taps[0].cells()[time_cell].value().ends_with(&named(
        synths::MSG_SOUND_PERCENT_SHOWN,
        &[(fill::NUMBER, first_tap_level.into())]
    )));
    assert_eq!(taps[0].label, tapped(MSG_EFFECT_TAP_LABEL, 1));
    let bypass = synced.last().expect("a Bypass last");
    assert_eq!(bypass.label, synths::MSG_BYPASS_LABEL);
    assert!(bypass.is_toggle() && bypass.value() == marks::MSG_FIELD_TOGGLE_OFF);
    let mix = synced
        .iter()
        .find(|field| field.label == numbered(MSG_EFFECT_MIX_LABEL))
        .expect("a Mix");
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
    let first = free
        .iter()
        .find(|field| field.is_cells())
        .expect("a tap row");
    assert_eq!(
        first.cells()[1].value().trim_end(),
        named(
            synths::MSG_MILLISECONDS_SHOWN,
            &[(fill::NUMBER, first_tap_milliseconds.into())]
        )
    );
    let second_off = fields_of(&[(TAP2_ON, Data::Bool(false))]);
    let switches: Vec<bool> = second_off
        .iter()
        .filter(|field| field.is_cells())
        .map(|tap| tap.cells()[0].value() == marks::MSG_TOGGLE_ON)
        .collect();
    assert_eq!(switches, [true, false, true, true]);
}

fn fish_key() -> String {
    let held = HoldingTrack {
        song: spec::SONG,
        track: spec::FISH,
    };
    held.key()
}

fn engine_app(instrument: Data) -> App {
    let (scale, root) = ("C Major", "C");
    let named_map = |name: &str, more: &[(&str, Data)]| {
        let mut pairs = vec![(FileLayout::NAME, Data::text(name))];
        pairs.extend(more.iter().cloned());
        map(&pairs)
    };
    let track = named_map(spec::FISH, &[(TrackSetting::INSTRUMENT, instrument)]);
    let set = map(&[
        (
            Section::SCALES,
            Data::List(vec![named_map(
                scale,
                &[
                    (ScaleSetting::ROOT, Data::text(root)),
                    (ScaleSetting::TYPE, Data::text(ScaleKind::MAJOR)),
                ],
            )]),
        ),
        (
            Section::SONGS,
            Data::List(vec![named_map(
                spec::SONG,
                &[
                    (SongSetting::SCALE, Data::text(scale)),
                    (Section::TRACKS, Data::List(vec![track])),
                    (
                        Section::SCENES,
                        Data::List(vec![named_map(test_names::ONE, &[])]),
                    ),
                ],
            )]),
        ),
    ]);
    let setlist = Setlist::read_data(set).expect("the scenario's set is valid");
    App::new(Document::new(setlist, None))
}

fn fish(more: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(FileLayout::NAME, Data::text(spec::FISH))];
    pairs.extend(more.iter().cloned());
    map(&pairs)
}

fn engine_tabs(app: &App) -> (Vec<String>, Vec<Field>) {
    let editor = InstrumentEditor { name: fish_key() };
    let (nodes, _) = editor.built(app);
    let tabs = nodes
        .iter()
        .find_map(|node| match node {
            Node::TabBox(tab_box) => Some(tab_box.tabs.clone()),
            Node::Field(_) => None,
        })
        .expect("a tab box");
    let labels_shown = tabs.iter().map(|tab| tab.label.clone()).collect();
    let settings = tabs
        .iter()
        .find(|tab| tab.label == synths::MSG_SETTINGS_TAB)
        .expect("a Settings tab");
    let engines_own = settings.columns.last().expect("the Engine's column");
    (labels_shown, engines_own.fields.clone())
}

fn tab_named(app: &App, label: &str) -> Tab {
    let editor = InstrumentEditor { name: fish_key() };
    let (nodes, _) = editor.built(app);
    nodes
        .iter()
        .find_map(|node| match node {
            Node::TabBox(tab_box) => tab_box.tabs.iter().find(|tab| tab.label == label).cloned(),
            Node::Field(_) => None,
        })
        .expect("the tab")
}

fn voices_field_of(sound: Data) -> Option<Field> {
    let app = engine_app(built_in_fish(sound));
    let tab = tab_named(&app, synths::MSG_OSCILLATORS_TAB);
    tab.top
        .into_iter()
        .find(|field| field.label == synths::MSG_VOICES_LABEL)
}

fn oscillators_of(kind: &str, more: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(spec::OSCILLATORS, map(&[(spec::TYPE, Data::text(kind))]))];
    pairs.extend(more.iter().cloned());
    sound_of(spec::BASIC, &pairs)
}

#[test]
fn voices_stand_with_the_oscillators_and_play_as_their_type_does() {
    let one = 1.to_string();
    for kind in [spec::SID, spec::POCKET, spec::ASHEVILLE, spec::ACID] {
        let shown = voices_field_of(oscillators_of(kind, &[]));
        let plays_only_one = [spec::ASHEVILLE, spec::ACID].contains(&kind);
        if plays_only_one {
            assert!(shown.is_none(), "{kind} offers no Voices");
        } else {
            let shown = shown.expect("Voices over the oscillators");
            assert_eq!(shown.value(), one, "{kind} starts on one voice");
        }
        let played = Sound::of(&instrument_of(&built_in_fish(oscillators_of(kind, &[]))));
        assert_eq!(
            played.value(spec::VOICES),
            Data::Whole(1),
            "{kind} is sent as one voice"
        );
    }
    let basic =
        voices_field_of(oscillators_of(spec::BASIC, &[])).expect("Voices over Basic's oscillators");
    assert_ne!(basic.value(), one, "Basic plays several voices");
    assert!(
        voices_field_of(oscillators_of(spec::DRUM, &[])).is_none(),
        "a drum shows no Voices"
    );
}

#[test]
fn a_new_type_of_oscillators_plays_its_own_voices() {
    let raised = Data::Whole(MAX_VOICES.into());
    let sound = Sound::of(&instrument_of(&built_in_fish(oscillators_of(
        spec::BASIC,
        &[(spec::VOICES, raised.clone())],
    ))));
    let asheville = sound.with_part_type(spec::OSCILLATORS, spec::ASHEVILLE);
    let mono = Sound::of(&instrument_of(&built_in_fish(asheville)));
    assert_eq!(mono.value(spec::VOICES), Data::Whole(1));
    let raised_again = Sound::of(&instrument_of(&built_in_fish(
        mono.with_value(spec::VOICES, raised.clone()),
    )));
    assert_eq!(raised_again.value(spec::VOICES), raised);
}

fn labels_of(fields: &[Field]) -> Vec<&str> {
    fields.iter().map(|field| field.label.as_str()).collect()
}

#[test]
fn the_settings_tab_shows_its_engines_own_fields_beside_its_own() {
    let outside_device = "a synthesizer";
    let fluid = engine_app(fish(&[
        (InstrumentSetting::DEVICE, Data::text(FLUIDSYNTH_DEVICE)),
        (InstrumentSetting::GM_SOUND, Data::Whole(1)),
    ]));
    let (tabs, fields) = engine_tabs(&fluid);
    assert_eq!(tabs, [synths::MSG_SETTINGS_TAB, synths::MSG_FX_TAB]);
    assert_eq!(
        labels_of(&fields),
        [
            synths::MSG_GM_SOUND_LABEL,
            synths::MSG_MIXER_LABEL,
            synths::MSG_PAN_LABEL,
            synths::MSG_CHANNEL_LABEL
        ]
    );
    let center = named(
        synths::MSG_SOUND_PERCENT_SHOWN,
        &[(fill::NUMBER, DEFAULT_PAN.into())],
    );
    let (pan_place, channel_place) = (2, 3);
    assert!(
        fields[pan_place].value().ends_with(&center),
        "{}",
        fields[pan_place].value()
    );
    assert_eq!(
        fields[channel_place].value(),
        synths::MSG_AUTO_CHANNEL_SHOWN
    );
    let drums = engine_app(fish(&[
        (InstrumentSetting::DEVICE, Data::text(FLUIDSYNTH_DEVICE)),
        (
            InstrumentSetting::ROLE,
            Data::text(InstrumentRole::PERCUSSION),
        ),
    ]));
    let (_, fields) = engine_tabs(&drums);
    assert_eq!(
        labels_of(&fields),
        [
            synths::MSG_MIXER_LABEL,
            synths::MSG_PAN_LABEL,
            synths::MSG_CHANNEL_LABEL
        ]
    );
    let drum_channel_place = 2;
    assert_eq!(
        fields[drum_channel_place].value(),
        synths::MSG_DRUM_CHANNEL_SHOWN
    );
    let outside_channel = 3;
    let outside = engine_app(fish(&[
        (InstrumentSetting::DEVICE, Data::text(outside_device)),
        (InstrumentSetting::CHANNEL, Data::Whole(outside_channel)),
    ]));
    let (_, fields) = engine_tabs(&outside);
    let expected = [
        synths::MSG_DEVICE_LABEL,
        synths::MSG_CHANNEL_LABEL,
        synths::MSG_KEYSWITCH_LEAD_LABEL,
        synths::MSG_LATENCY_LABEL,
        synths::MSG_GLIDE_LABEL,
    ];
    assert_eq!(labels_of(&fields), expected);
    let synth = engine_app(built_in_fish(sound_of(spec::ASHEVILLE, &[])));
    let (tabs, fields) = engine_tabs(&synth);
    assert_eq!(
        tabs.first().map(String::as_str),
        Some(synths::MSG_SETTINGS_TAB)
    );
    assert!(tabs.iter().any(|tab| tab == synths::MSG_OSCILLATORS_TAB));
    let placing = [synths::MSG_MIXER_LABEL, synths::MSG_PAN_LABEL];
    assert_eq!(labels_of(&fields)[..placing.len()], placing);
    assert!(
        !labels_of(&fields).contains(&synths::MSG_VOICES_LABEL),
        "Voices stands with the oscillators, not beside the Settings"
    );
    let off = engine_app(fish(&[(
        InstrumentSetting::KIND,
        Data::text(InstrumentKind::OFF),
    )]));
    let (tabs, fields) = engine_tabs(&off);
    assert_eq!(tabs, [synths::MSG_SETTINGS_TAB]);
    assert!(fields.is_empty());
}

#[test]
fn choosing_an_engine_sets_kind_and_device() {
    let outside_device = "a synthesizer";
    let mut app = engine_app(fish(&[(
        InstrumentSetting::DEVICE,
        Data::text(outside_device),
    )]));
    let instrument_of = |app: &App| match app.document.setlist().instrument(&fish_key()) {
        Some(instrument) => instrument.clone(),
        _ => panic!("the instrument"),
    };
    let editor = InstrumentEditor { name: fish_key() };
    let engine = Write::Engine;
    edit_field(
        &editor,
        &mut app,
        engine,
        Edit::Choice(page_names::FLUIDSYNTH.to_string()),
    );
    assert_eq!(
        InstrumentEditor::engine_of(&instrument_of(&app)),
        page_names::FLUIDSYNTH
    );
    edit_field(
        &editor,
        &mut app,
        engine,
        Edit::Choice(page_names::BUILT_IN_SYNTH.to_string()),
    );
    assert_eq!(
        InstrumentEditor::engine_of(&instrument_of(&app)),
        page_names::BUILT_IN_SYNTH
    );
    edit_field(
        &editor,
        &mut app,
        engine,
        Edit::Choice(spec::OFF.to_string()),
    );
    assert_eq!(InstrumentEditor::engine_of(&instrument_of(&app)), spec::OFF);
    edit_field(
        &editor,
        &mut app,
        engine,
        Edit::Choice(InstrumentKind::MIDI.to_string()),
    );
    let held = instrument_of(&app);
    assert_eq!(InstrumentEditor::engine_of(&held), InstrumentKind::MIDI);
    assert_eq!(
        held.stored_value(InstrumentSetting::DEVICE)
            .and_then(Data::as_str),
        None
    );
}

#[test]
fn choosing_fluidsynth_starts_a_melodic_instrument_on_the_piano_and_a_drum_on_nothing() {
    let gm_sound_of = |app: &App| {
        app.document
            .setlist()
            .instrument(&fish_key())
            .and_then(|instrument| instrument.stored_value(InstrumentSetting::GM_SOUND))
            .and_then(Data::as_i64)
    };
    let fluidsynth = Edit::Choice(page_names::FLUIDSYNTH.to_string());
    let editor = InstrumentEditor { name: fish_key() };
    let mut melodic = engine_app(fish(&[]));
    edit_field(&editor, &mut melodic, Write::Engine, fluidsynth.clone());
    assert_eq!(gm_sound_of(&melodic), Some(STARTING_GM_SOUND));
    let chosen_sound = 34;
    let mut chosen = engine_app(fish(&[(
        InstrumentSetting::GM_SOUND,
        Data::Whole(chosen_sound.into()),
    )]));
    edit_field(&editor, &mut chosen, Write::Engine, fluidsynth.clone());
    assert_eq!(
        gm_sound_of(&chosen),
        Some(chosen_sound),
        "a chosen sound stays"
    );
    let mut drums = engine_app(fish(&[(
        InstrumentSetting::ROLE,
        Data::text(InstrumentRole::PERCUSSION),
    )]));
    edit_field(&editor, &mut drums, Write::Engine, fluidsynth);
    assert_eq!(gm_sound_of(&drums), None);
}

/// A FluidSynth instrument's FX tab stores its effects where a built-in synth's are, in its sound's effect blocks, and
/// what plays its channel takes them.
#[test]
fn a_fluidsynth_instruments_effects_are_stored_as_a_built_in_synths_are() {
    let mut app = engine_app(fish(&[(
        InstrumentSetting::DEVICE,
        Data::text(FLUIDSYNTH_DEVICE),
    )]));
    let editor = InstrumentEditor { name: fish_key() };
    let first_block = Write::Item(spec::EFFECTS, 1, spec::EFFECT);
    let tilt = tilt_eq::names::NAME;
    edit_field(
        &editor,
        &mut app,
        first_block,
        Edit::Choice(tilt.to_string()),
    );
    let instrument = match app.document.setlist().instrument(&fish_key()) {
        Some(instrument) => instrument.clone(),
        _ => panic!("the instrument"),
    };
    assert_eq!(
        Sound::of(&instrument).effect_setting(1, spec::EFFECT),
        Data::text(tilt)
    );
    let effects = crate::playback::sound_spec::instrument_effects(&instrument);
    let first = effects.as_list().and_then(|blocks| blocks.first());
    assert_eq!(
        first.and_then(|block| block.get(spec::EFFECT)),
        Some(&Data::text(tilt))
    );
    let written = dump_file_layout(&as_file_layout(&app.document.setlist().to_data()));
    let read = Setlist::read_text(&written).expect("a saved set reads");
    let saved = read.instrument(&fish_key()).expect("the saved instrument");
    assert_eq!(
        Sound::of(saved).effect_setting(1, spec::EFFECT),
        Data::text(tilt),
        "a saved set keeps it"
    );
}

/// On an instrument, a new Pitch Shifter shows its Pitch as the interval it moves along the scale, an octave up, and
/// offers Climb, which follows the held notes.
#[test]
fn an_instruments_pitch_shifter_shows_its_pitch_as_an_interval_and_offers_climb() {
    let shifter = map(&[(spec::EFFECT, Data::text(pitch_shifter::names::NAME))]);
    let app = engine_app(built_in_fish(sound_of(
        spec::ASHEVILLE,
        &[(spec::EFFECTS, Data::List(vec![shifter]))],
    )));
    let instrument = app
        .document
        .setlist()
        .instrument(&fish_key())
        .expect("the instrument")
        .clone();
    let sound = Sound::of(&instrument);
    let mut wiring = Wiring::of(&InstrumentEditor { name: fish_key() });
    let tab = InstrumentEditor::effects_tab(&sound, &mut wiring);
    let fields: Vec<&Field> = tab
        .columns
        .iter()
        .flat_map(|column| &column.fields)
        .collect();
    let octave = synths::MSG_INTERVAL_NAMES[pitch_shifter::MOST_STEPS as usize / 2];
    let octave_up = named(synths::MSG_INTERVAL_UP, &[(fill::INTERVAL, octave.into())]);
    let pitch = fields
        .iter()
        .find(|field| field.display_label() == pitch_shifter::texts::MSG_PITCH_SHOWN)
        .expect("the Pitch field");
    assert_eq!(pitch.value(), octave_up);
    let climbs = fields
        .iter()
        .any(|field| field.display_label() == pitch_shifter::texts::MSG_CLIMB_SHOWN);
    assert!(climbs, "Climb is offered on an instrument");
}

#[test]
fn choosing_analog_starts_multitap_on_its_warm_dotted_echo() {
    let multitap = map(&[(spec::EFFECT, Data::text(NAME))]);
    let mut app = engine_app(built_in_fish(sound_of(
        spec::ASHEVILLE,
        &[(spec::EFFECTS, Data::List(vec![multitap]))],
    )));
    let editor = InstrumentEditor { name: fish_key() };
    let mode = Write::Item(spec::EFFECTS, 1, spec::MODE);
    edit_field(
        &editor,
        &mut app,
        mode,
        Edit::Choice(spec::ANALOG.to_string()),
    );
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
        assert_eq!(sound.effect_setting(1, name), preset.to_data(), "{name}");
    }
    let mut wiring = Wiring::of(&InstrumentEditor { name: fish_key() });
    let fields = InstrumentEditor::effects_tab(&sound, &mut wiring).columns[0]
        .fields
        .clone();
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
fn an_lfo_rate_shows_its_hertz_and_key_shows_only_at_audio_rate() {
    let fields_of = |lfo: &[(&str, Data)]| {
        let instrument = instrument_of(&built_in_fish(sound_of(
            spec::BASIC,
            &[(spec::LFOS, Data::List(vec![map(lfo)]))],
        )));
        let mut wiring = Wiring::of(&InstrumentEditor { name: fish_key() });
        let tab = InstrumentEditor::lfos_tab(&Sound::of(&instrument), &mut wiring);
        tab.columns[0].fields.clone()
    };
    let labeled = |fields: &[Field], label: &str| {
        fields
            .iter()
            .find(|field| field.label == named(label, &[(fill::NUMBER, 1.into())]))
            .cloned()
    };
    let percent: i64 = 74;
    let medium = fields_of(&[
        (spec::ON, Data::Bool(true)),
        (spec::SPEED, Data::text(spec::MEDIUM)),
        (spec::RATE_PERCENT, Data::Whole(percent.into())),
    ]);
    let rate = labeled(&medium, synths::MSG_LFO_RATE_LABEL).expect("a Rate");
    let shown = named(
        synths::MSG_LFO_RATE_SHOWN,
        &[
            (fill::PERCENT, percent.into()),
            (
                fill::HERTZ,
                hertz_text(lfo_speed::hertz(spec::MEDIUM, percent as f64))
                    .as_str()
                    .into(),
            ),
        ],
    );
    assert!(rate.value().ends_with(&shown), "{}", rate.value());
    assert!(
        labeled(&medium, synths::MSG_LFO_KEY_LABEL).is_none(),
        "no Key below Very High"
    );
    let twice = "2:1";
    let keyed = fields_of(&[
        (spec::ON, Data::Bool(true)),
        (spec::SPEED, Data::text(spec::VERY_HIGH)),
        (spec::KEY, Data::Bool(true)),
        (spec::RATIO, Data::text(twice)),
    ]);
    assert!(labeled(&keyed, synths::MSG_LFO_KEY_LABEL).is_some());
    let ratio = labeled(&keyed, synths::MSG_LFO_RATIO_LABEL).expect("a ratio in the Rate's place");
    assert_eq!(ratio.value(), twice);
}

#[test]
fn every_list_of_types_is_by_name_after_what_is_not_a_name() {
    let mut lists: Vec<Vec<(&str, String)>> =
        VOICE_PARTS.iter().map(|part| listed_types(part)).collect();
    lists.push(modulator_types());
    lists.push(sorted_by_name(effects::offered()));
    for types in lists {
        let names: Vec<String> = types.into_iter().map(|(_, name)| name).collect();
        let keys = names
            .iter()
            .map(|name| (!name.starts_with(NOT_A_NAME), name.to_lowercase()));
        assert!(keys.is_sorted(), "{names:?}");
    }
}

#[test]
fn the_drum_machines_are_listed_by_name() {
    let Some(Control::Choice { names, .. }) = setting_control(spec::DRUM, spec::MACHINE) else {
        panic!("Machine is a choice");
    };
    assert!(names.is_sorted(), "{names:?}");
}

#[test]
fn no_field_shows_an_unfilled_placeholder() {
    let unfilled = '{';
    let engines = ENGINES_OF_ROLE
        .iter()
        .flat_map(|(_, engines)| engines.iter().copied());
    let pairs =
        engines.flat_map(|engine| REGISTRY.iter().map(move |entry| (engine, entry.part.name)));
    for (engine, effect) in pairs {
        let effects = Data::List(vec![map(&[(spec::EFFECT, Data::text(effect))])]);
        let app = engine_app(built_in_fish(sound_of(engine, &[(spec::EFFECTS, effects)])));
        let editor = InstrumentEditor { name: fish_key() };
        let (nodes, _) = editor.built(&app);
        let tab_box = nodes
            .iter()
            .find_map(|node| match node {
                Node::TabBox(tab_box) => Some(tab_box),
                Node::Field(_) => None,
            })
            .expect("a tab box");
        for tab in &tab_box.tabs {
            let drawn = tab
                .columns
                .iter()
                .flat_map(|column| column.fields.iter())
                .flat_map(|field| [field.display_label(), field.value().to_string()]);
            for text in drawn {
                assert!(
                    !text.contains(unfilled),
                    "{engine} with {effect}, {}: {text}",
                    tab.label
                );
            }
        }
    }
}

#[test]
fn basics_tab_shows_its_one_oscillator_alone() {
    let app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let editor = InstrumentEditor { name: fish_key() };
    let (nodes, _) = editor.built(&app);
    let tab_box = nodes
        .iter()
        .find_map(|node| match node {
            Node::TabBox(tab_box) => Some(tab_box),
            Node::Field(_) => None,
        })
        .expect("a tab box");
    let oscillators = tab_box
        .tabs
        .iter()
        .find(|tab| tab.label == synths::MSG_OSCILLATORS_TAB)
        .expect("the Oscillators tab");
    let headings: Vec<Option<String>> = oscillators
        .columns
        .iter()
        .map(|column| column.heading.clone())
        .collect();
    let first = named(synths::MSG_OSCILLATOR_LABEL, &[(fill::NUMBER, 1.into())]);
    assert_eq!(headings, [Some(first)]);
}

#[test]
fn the_matrix_offers_each_oscillators_destinations_by_the_engine() {
    let names = |engine: &str| -> Vec<String> {
        let field = InstrumentEditor::destination_field(
            MSG_DESTINATION,
            spec::NONE,
            &matrix_choices(engine, &[]),
        );
        field.choice_labels()
    };
    let shown = |key: &str| named_in(labels::MSG_MATRIX_DESTINATION_NAMES, key);
    let asheville = names(spec::ASHEVILLE);
    let one = names(spec::BASIC);
    assert!(
        asheville.contains(&shown(spec::OSC2_PITCH)) && !asheville.contains(&shown(spec::PITCH))
    );
    assert!(one.contains(&shown(spec::PITCH)) && !one.contains(&shown(spec::OSC2_PITCH)));
    assert!(asheville.contains(&shown(spec::CUTOFF)) && one.contains(&shown(spec::CUTOFF)));
}

#[test]
fn the_matrix_offers_what_each_modulators_slot_holds() {
    let choices = |field: Field| -> Vec<String> { field.choices() };
    let snail = map(&[(spec::TYPE, Data::text(spec::SNAIL))]);
    for (slots, holds_snail) in [(Vec::new(), false), (vec![snail], true)] {
        let matrix_choices = matrix_choices(spec::BASIC, &slots);
        let cell = SourceCell {
            label: MSG_SOURCE,
            current: spec::NONE,
            via: false,
        };
        let sources = choices(InstrumentEditor::source_field(&cell, &matrix_choices));
        let destinations = choices(InstrumentEditor::destination_field(
            MSG_DESTINATION,
            spec::NONE,
            &matrix_choices,
        ));
        let has = |list: &[String], key: &str| list.iter().any(|choice| choice == key);
        assert_eq!(has(&sources, spec::LFO1_SLOWEST_Z), holds_snail);
        assert_eq!(has(&sources, spec::LFO1), !holds_snail);
        assert_eq!(has(&destinations, spec::LFO1_SLOWER), holds_snail);
        assert_eq!(has(&destinations, spec::LFO1_RATE), !holds_snail);
        assert!(has(&sources, spec::LFO2), "Mod 2 holds an LFO either way");
    }
}

#[test]
fn the_matrix_pickers_name_each_slots_type() {
    use llamatron_backend::parts::synth::envelopes::adsr::ADSR;
    use llamatron_backend::parts::synth::modulators::snail::SNAIL;

    let snail = map(&[(spec::TYPE, Data::text(spec::SNAIL))]);
    let adsr = map(&[(spec::TYPE, Data::text(spec::ADSR))]);
    let more = [(spec::LFOS, Data::List(vec![snail])), (spec::ENV1, adsr)];
    let sound = Sound::of(&instrument_of(&built_in_fish(sound_of(spec::BASIC, &more))));
    let matrix_choices = MatrixChoices::of(&sound);
    let with_type = |shown: &str, kind: &str| {
        named(
            synths::MSG_MATRIX_CHOICE_WITH_TYPE,
            &[(fill::NAME, shown.into()), (fill::KIND, kind.into())],
        )
    };
    let listed = |field: &Field| field.choice_labels();
    let source_name = |key: &str| named_in(labels::MSG_MATRIX_SOURCE_NAMES, key);
    let cell = SourceCell {
        label: MSG_SOURCE,
        current: spec::LFO1_SLOW_X,
        via: false,
    };
    let source = InstrumentEditor::source_field(&cell, &matrix_choices);
    let sources = listed(&source);
    let first_slot = 1;
    let slot = named(synths::MSG_LFO_LABEL, &[(fill::NUMBER, first_slot.into())]);
    let snail_slot = with_type(&slot, SNAIL.shown_name);
    let after_slot = |shown: &str| shown.strip_prefix(&slot).unwrap_or_default().to_string();
    let snail_output = source_name(spec::LFO1_SLOW_X);
    let typed_output = snail_slot.clone() + &after_slot(&snail_output);
    assert!(sources.contains(&typed_output), "{sources:?}");
    let envelope = source_name(spec::ENV1);
    assert!(
        sources.contains(&with_type(&envelope, ADSR.shown_name)),
        "{sources:?}"
    );
    assert_eq!(source.value(), snail_output);
    let destination =
        InstrumentEditor::destination_field(MSG_DESTINATION, spec::NONE, &matrix_choices);
    let snail_input = named_in(labels::MSG_MATRIX_DESTINATION_NAMES, spec::LFO1_SLOW);
    let typed_input = snail_slot + &after_slot(&snail_input);
    let destinations = listed(&destination);
    assert!(destinations.contains(&typed_input), "{destinations:?}");
}

#[test]
fn the_matrix_names_its_oscillators_and_keeps_per_note_sh_a_source() {
    let (as_source, as_via) = (false, true);
    let names_of = |engine: &str, via: bool| -> Vec<String> {
        let cell = SourceCell {
            label: MSG_SOURCE,
            current: spec::NONE,
            via,
        };
        let field = InstrumentEditor::source_field(&cell, &matrix_choices(engine, &[]));
        field.choice_labels()
    };
    let first = named_in(labels::MSG_MATRIX_SOURCE_NAMES, spec::OSC);
    let per_note = named_in(labels::MSG_MATRIX_SOURCE_NAMES, SOURCES_ONLY[0]);
    let one = names_of(spec::BASIC, as_source);
    assert_eq!(
        one.iter().filter(|name| **name == first).count(),
        1,
        "{one:?}"
    );
    let three = names_of(spec::ASHEVILLE, as_source);
    for source in [spec::OSC1, spec::OSC2, spec::OSC3] {
        assert!(
            three.contains(&named_in(labels::MSG_MATRIX_SOURCE_NAMES, source)),
            "{three:?}"
        );
    }
    assert_eq!(
        three.iter().filter(|name| **name == first).count(),
        1,
        "Osc 1 once on Asheville: {three:?}"
    );
    assert!(one.contains(&per_note) && !names_of(spec::BASIC, as_via).contains(&per_note));
}

#[test]
fn the_mod_matrix_draws_its_lanes_as_a_table() {
    use llamatron_backend::parts::synth::matrix::{slot, texts};
    let amount = 30;
    let lane = map(&[
        (spec::SOURCE, Data::text(spec::LFO1)),
        (spec::DESTINATION, Data::text(spec::CUTOFF)),
        (spec::AMOUNT, Data::Whole(amount.into())),
    ]);
    let none = map(&[]);
    let lanes = Data::List(vec![none, lane]);
    let app = engine_app(built_in_fish(sound_of(
        spec::BASIC,
        &[(spec::MATRIX, lanes)],
    )));
    let mut tracker = Tracker::new(app.document);
    tracker.resize(LARGE_WIDTH, LARGE_HEIGHT);
    let editor = InstrumentEditor { name: fish_key() };
    let page = FieldPage::new(editor);
    let page_name = Named::name(&page).to_string();
    tracker
        .app
        .session
        .chosen_tabs
        .insert(page_name, synths::MSG_MATRIX_TAB.to_string());
    tracker.app.show_page(Box::new(page));
    tracker.process_requests();
    let source = named_in(labels::MSG_MATRIX_SOURCE_NAMES, spec::LFO1);
    let destination = named_in(labels::MSG_MATRIX_DESTINATION_NAMES, spec::CUTOFF);
    let routed_lane = 2;
    let lane_two = named(texts::MSG_LANE_LABEL, &[(fill::NUMBER, routed_lane.into())]);
    go_to(&mut tracker, &[&source, &destination]);
    let screen = Screen::of(&tracker);
    let shown = screen.lines();
    let headings = [
        slot::SOURCE.shown.unwrap_or(slot::SOURCE.label),
        slot::VIA.shown.unwrap_or(slot::VIA.label),
        slot::DESTINATION.shown.unwrap_or(slot::DESTINATION.label),
        texts::MSG_POLARITY_HEADING,
        slot::AMOUNT.shown.unwrap_or(slot::AMOUNT.label),
    ];
    assert!(
        shown
            .iter()
            .any(|line| headings.iter().all(|heading| line.contains(heading))),
        "{shown:#?}"
    );
    let row = screen.cursor_row().expect("the cursor on lane 2");
    assert!(row.contains(&lane_two), "{row}");
    let signed = named(
        synths::MSG_SIGNED_PERCENT_SHOWN,
        &[(fill::NUMBER, amount.into())],
    );
    assert!(row.contains(&signed), "{row}");
    for number in 1..=MATRIX_SLOTS as usize {
        let label = named(texts::MSG_LANE_LABEL, &[(fill::NUMBER, number.into())]);
        let none_label = named_in(labels::MSG_MATRIX_SOURCE_NAMES, spec::NONE);
        assert!(
            shown.iter().any(|line| line.contains(&format!("{label} "))
                && (line.contains(&none_label) || line.contains(&source))),
            "lane {number}: {shown:#?}"
        );
    }
    let range = InstrumentEditor::amount_range(amount, spec::LFO1, spec::BIPOLAR);
    let said = named(
        texts::MSG_ROUTE_REMARK,
        &[
            (fill::SOURCE, source.as_str().into()),
            (fill::DESTINATION, destination.as_str().into()),
            (fill::RANGE, range.as_str().into()),
        ],
    );
    let edge = shown
        .iter()
        .find(|line| line.contains(&said))
        .expect("the lane's route said");
    assert!(edge.starts_with(BoxCharacters::BOTTOM_LEFT), "{edge}");
}

fn is_connection_visible(app: &App, key: &'static str) -> bool {
    let field = field_writing(app, Write::Connection(key)).expect("the toggle is drawn");
    field.value() == marks::MSG_TOGGLE_ON
}

#[test]
fn choosing_a_low_pass_gate_switches_its_connections_off_in_one_undo_step() {
    use llamatron_backend::parts::synth::{amp, low_pass_gate};
    let on = true;
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let editor = InstrumentEditor { name: fish_key() };
    // Each edit is a step, as a key leaves one.
    app.document.record_edit();
    let (to_amp, to_filter) = (spec::DISCONNECT_AMP, spec::DISCONNECT_FILTER);
    assert!(is_connection_visible(&app, to_amp) && is_connection_visible(&app, to_filter));
    let amp_type = Write::PartType(spec::AMP);
    let to_amp_toggle = Write::Connection(to_amp);
    let gate = low_pass_gate::IN_AMP.name.to_string();
    edit_field(&editor, &mut app, to_amp_toggle, Edit::Toggle(!on));
    edit_field(&editor, &mut app, to_amp_toggle, Edit::Toggle(on));
    app.document.record_edit();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(gate.clone()));
    app.document.record_edit();
    assert!(
        !is_connection_visible(&app, to_amp),
        "choosing the low-pass gate hides To Amp, even when a person had switched it On"
    );
    assert!(!is_connection_visible(&app, to_filter));
    app.document.undo();
    assert!(
        is_connection_visible(&app, to_amp) && is_connection_visible(&app, to_filter),
        "one undo step"
    );
    edit_field(&editor, &mut app, amp_type, Edit::Choice(gate));
    app.document.record_edit();
    edit_field(
        &editor,
        &mut app,
        amp_type,
        Edit::Choice(amp::clean::CLEAN.name.to_string()),
    );
    app.document.record_edit();
    assert!(
        is_connection_visible(&app, to_amp) && is_connection_visible(&app, to_filter),
        "back on"
    );
    edit_field(&editor, &mut app, to_amp_toggle, Edit::Toggle(false));
    app.document.record_edit();
    let gate = low_pass_gate::IN_AMP.name.to_string();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(gate));
    app.document.record_edit();
    edit_field(
        &editor,
        &mut app,
        amp_type,
        Edit::Choice(amp::clean::CLEAN.name.to_string()),
    );
    app.document.record_edit();
    assert!(
        !is_connection_visible(&app, to_amp),
        "switched off by hand, it stays off"
    );
}

fn connection_drawn(app: &App, key: &'static str) -> bool {
    field_writing(app, Write::Connection(key)).is_some()
}

#[test]
fn to_filter_is_hidden_while_the_filter_tab_holds_the_low_pass_gate() {
    use llamatron_backend::parts::synth::{filters, low_pass_gate};
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let editor = InstrumentEditor { name: fish_key() };
    let to_filter = spec::DISCONNECT_FILTER;
    let filter_type = Write::PartType(spec::FILTER);
    let in_filter = low_pass_gate::IN_FILTER.name.to_string();
    edit_field(&editor, &mut app, filter_type, Edit::Choice(in_filter));
    assert!(
        !connection_drawn(&app, to_filter),
        "nothing for To Filter to reach"
    );
    let ladder = filters::ladder::LADDER.name.to_string();
    let filter_type = Write::PartType(spec::FILTER);
    edit_field(&editor, &mut app, filter_type, Edit::Choice(ladder));
    assert!(
        is_connection_visible(&app, to_filter),
        "back with a filter, on again"
    );
    let amp_type = Write::PartType(spec::AMP);
    let in_amp = low_pass_gate::IN_AMP.name.to_string();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(in_amp));
    assert!(
        connection_drawn(&app, to_filter),
        "a filter still stands on the Filter tab"
    );
    assert!(
        !is_connection_visible(&app, to_filter),
        "switched off by the low-pass gate on the Amp tab"
    );
}

#[test]
fn a_listen_in_the_preview_pattern_belongs_to_the_instruments_page() {
    let app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let mut tracker = Tracker::new(app.document);
    let editor = InstrumentEditor { name: fish_key() };
    tracker.app.show_page(Box::new(FieldPage::new(editor)));
    tracker.process_requests();
    let on_the_instrument = tracker.listen_depth();
    assert_eq!(on_the_instrument, tracker.depth());
    press(&mut tracker, &Keys::PREVIEW_PATTERN);
    assert_eq!(tracker.depth(), on_the_instrument + 1);
    assert_eq!(tracker.listen_depth(), on_the_instrument);
    press(&mut tracker, &Keys::BACK);
    assert_eq!(tracker.depth(), on_the_instrument);
}

#[test]
fn a_typed_time_is_taken_as_typed_and_a_step_by_its_stride() {
    use llamatron_backend::parts::synth::envelopes::ar;
    let ar_envelope = map(&[(spec::TYPE, Data::text(ar::AR.name))]);
    let mut app = engine_app(built_in_fish(sound_of(
        spec::BASIC,
        &[(spec::ENV1, ar_envelope)],
    )));
    let editor = InstrumentEditor { name: fish_key() };
    let release = |app: &App| {
        let Some(instrument) = app.document.setlist().instrument(&fish_key()) else {
            panic!("the instrument")
        };
        Sound::of(instrument)
            .part_value(spec::ENV1, spec::RELEASE)
            .as_i64()
            .unwrap_or(0)
    };
    let field = Write::Part(spec::ENV1, spec::RELEASE);
    let (typed, held, stepped) = (5, 200, 210);
    edit_field(&editor, &mut app, field, Edit::Number(typed));
    assert_eq!(release(&app), typed, "typed, it is taken as typed");
    edit_field(&editor, &mut app, field, Edit::Number(held));
    let step = field_writing(&app, field)
        .expect("the Release")
        .step_edit(1);
    edit_field(&editor, &mut app, field, step);
    assert_eq!(release(&app), stepped, "] steps it by its stride");
}

#[test]
fn an_instrument_a_track_holds_is_edited_inside_the_track() {
    let set = read_set("playing/a_synth_used_by_two_tracks.yml");
    let mut tracker = Tracker::new(Document::new(set, None));
    let lead = HoldingTrack {
        song: spec::SONG,
        track: LEAD,
    };
    let editor = InstrumentEditor { name: lead.key() };
    tracker
        .app
        .show_page(Box::new(FieldPage::new(editor.clone())));
    tracker.process_requests();
    let screen = Screen::of(&tracker);
    assert!(screen.shows(LEAD));
    let switched_on = Edit::Toggle(true);
    editor.edit_write(&mut tracker.app, Write::Sound(spec::GLIDES), &switched_on);
    let _setlist = tracker.app.document.setlist();
    let song = tracker.app.document.song();
    for (track, glides) in [(LEAD, true), ("echo track", true), ("other track", false)] {
        let held = song.track_instrument(track).expect("a synth");
        assert_eq!(glides_on(&Sound::of(held)), glides, "{track}");
    }
    press(&mut tracker, &Keys::PREVIEW_PATTERN);
    let held = tracker.app.document.setlist().instrument(&lead.key());
    assert!(held.and_then(Instrument::preview).is_some());
}
