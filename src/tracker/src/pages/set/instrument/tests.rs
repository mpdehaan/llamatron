// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the instrument page.

use llamatron_core::data::Data;
use llamatron_core::editing::facts::Facts;
use llamatron_core::editing::plain::Plain;
use llamatron_model::file::constants::file_format::{
    FileLayout, InstrumentKind, InstrumentRole, InstrumentSetting, ScaleSetting, Section,
    SongSetting, TrackSetting, FLUIDSYNTH_DEVICE,
};
use llamatron_model::file::layout::as_file_layout;
use llamatron_model::file::writing::dump_file_layout;
use llamatron_model::objects::instrument::Instrument;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::schema::tables::defaults::{DEFAULT_PAN, STARTING_GM_SOUND};
use llamatron_model::schema::tables::limits::{MATRIX_SLOTS, MAX_VOICES};
use llamatron_music_theory::constants::scales::ScaleKind;
use llamatron_screen_reader::reader::{go_to, press, Screen};
use llamatron_synthesis::constants::file_format::SoundSetting;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{EFFECT, EFFECTS, GLIDES, LFOS, OSCILLATORS};
use llamatron_synthesis::effects::multitap::constants::{NAME, TAP1_LEVEL, TAP2_ON, TAP3_LEVEL};
use llamatron_synthesis::effects::multitap::text::{
    MSG_EFFECT_TAP_LABEL, MSG_EFFECT_TIME_CHANGE_LABEL,
};
use llamatron_synthesis::effects::multitap::MULTITAP;
use llamatron_synthesis::effects::text::MSG_EFFECT_MIX_LABEL;
use llamatron_synthesis::effects::{self, tilt_eq, REGISTRY};
use llamatron_synthesis::synth::filters::text::MSG_CUTOFF;
use llamatron_synthesis::synth::matrix::text::{
    MSG_DESTINATION, MSG_MATRIX_DESTINATION_NAMES, MSG_MATRIX_SOURCE_NAMES, MSG_SOURCE,
};
use llamatron_synthesis::synth::sound::{described, VOICE_PARTS};
use llamatron_synthesis::synth::{modulators, oscillators, speeds as lfo_speed};
use llamatron_synthesis::{Condition, Control, Layout, LayoutItem, Preset};

use super::lfos::modulator_types;
use super::matrix::sources::{CONTROL_PREFIX, DEFAULT_CC, SOURCES_ONLY};
use super::matrix::{MatrixChoices, SourceCell};
use super::values::{glides_on, listed_types, sorted_by_name, text, NOT_A_NAME};
use super::wiring::Write;
use super::*;
use crate::constants::pages;
use crate::constants::spec::{BYPASS, SONG, SOURCE_CC};
use crate::document::settings::named_in;
use crate::document::Document;
use crate::fields::field::Edit;
use crate::fields::field_page::FieldPage;
use crate::fields::gauges::hertz_text;
use crate::fields::handlers::EditOutcome;
use crate::fields::tab_box::Tab;
use crate::main::tracker::Tracker;
use crate::prelude::*;
use crate::screen::drawing::BoxCharacters;
use crate::tables::sounds::ENGINES_OF_ROLE;
use crate::testing::sets::read_set;
use crate::testing::test_names::LEAD;
use crate::testing::{test_names, LARGE_HEIGHT, LARGE_WIDTH};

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
    wiring.connected.into_iter().find(|(found, _)| *found == write).map(|(_, field)| field)
}

fn map(pairs: &[(&str, Data)]) -> Data {
    Data::Map(pairs.iter().map(|(key, value)| (Data::text(key), value.clone())).collect())
}

fn sound_of(engine: &str, more: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(SoundSetting::ENGINE, Data::text(engine))];
    pairs.extend(more.iter().cloned());
    map(&pairs)
}

fn built_in_fish(sound: Data) -> Data {
    map(&[
        (FileLayout::NAME, Data::text(test_names::FISH)),
        (InstrumentSetting::KIND, Data::text(InstrumentKind::BUILT_IN)),
        (InstrumentSetting::ROLE, Data::text(InstrumentRole::NORMAL)),
        (InstrumentSetting::SOUND, sound),
    ])
}

fn instrument_of(data: &Data) -> Instrument {
    Instrument::from_data(data).expect("the scenario's instrument is valid")
}

fn matrix_choices(engine: &str, slots: &[Data]) -> MatrixChoices {
    let more = [(LFOS, Data::List(slots.to_vec()))];
    let sound = Sound::of(&instrument_of(&built_in_fish(sound_of(engine, &more))));
    MatrixChoices::of(&sound)
}

fn ladder_filter(cutoff: i64) -> Data {
    map(&[(spec::TYPE, Data::text(spec::LADDER)), (spec::CUTOFF, Data::Whole(cutoff.into()))])
}

#[test]
fn a_filter_cutoff_shows_in_hertz() {
    let cutoff = 1200;
    let ladder = sound_of(spec::BASIC, &[(SoundSetting::FILTER, ladder_filter(cutoff))]);
    let mut tracker = Tracker::new(engine_app(built_in_fish(ladder)).document);
    tracker.resize(LARGE_WIDTH, LARGE_HEIGHT);
    let page = FieldPage::new(InstrumentEditor { name: fish_key() });
    let page_name = Named::name(&page).to_string();
    tracker.app.session.chosen_tabs.insert(page_name, synths::MSG_FILTER_TAB.to_string());
    tracker.app.show_page(Box::new(page));
    tracker.process_requests();
    let screen = Screen::of(&tracker);
    let row = screen.row_with(MSG_CUTOFF).expect("the Ladder shows its Cutoff");
    let hertz = named(synths::MSG_HERTZ_SHOWN, &[(fill::NUMBER, cutoff.into())]);
    assert!(row.contains(&hertz), "{row}");
}

#[test]
fn a_midi_cc_source_holds_its_number_on_the_row_under_its_lane() {
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let editor = InstrumentEditor { name: fish_key() };
    let lane = 1;
    let source = Write::Item(spec::MATRIX, lane, spec::SOURCE);
    let number_cell = Write::Item(spec::MATRIX, lane, SOURCE_CC);
    let source_read = |app: &App| {
        let editor = InstrumentEditor { name: fish_key() };
        let sound = Sound::of(editor.instrument(app).expect(test_names::FISH));
        text(&sound.matrix_setting(lane, spec::SOURCE))
    };
    let cell_shown =
        |app: &App, write: Write| field_writing(app, write).map(|cell| cell.value().to_string());
    let first = format!("{CONTROL_PREFIX}{DEFAULT_CC}");
    let source_cell = source;
    let handled =
        edit_field(&editor, &mut app, source_cell, Edit::Choice(pages::MIDI_CC.to_string()));
    assert_eq!(source_read(&app), first);
    assert_eq!(handled, EditOutcome::Done, "nothing asked");
    assert_eq!(cell_shown(&app, number_cell), Some(InstrumentEditor::cc_text(DEFAULT_CC)));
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
    assert_eq!(source_read(&app), first, "] steps onto InstrumentKind::MIDI CC");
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
        shown.into_iter().map(str::to_string).collect::<Vec<String>>()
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

fn fish_key() -> String {
    let held = HoldingTrack { song: SONG, track: test_names::FISH };
    held.key()
}

fn engine_app(instrument: Data) -> App {
    let (scale, root) = ("C Major", "C");
    let named_map = |name: &str, more: &[(&str, Data)]| {
        let mut pairs = vec![(FileLayout::NAME, Data::text(name))];
        pairs.extend(more.iter().cloned());
        map(&pairs)
    };
    let track = named_map(test_names::FISH, &[(TrackSetting::INSTRUMENT, instrument)]);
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
                SONG,
                &[
                    (SongSetting::SCALE, Data::text(scale)),
                    (Section::TRACKS, Data::List(vec![track])),
                    (Section::SCENES, Data::List(vec![named_map(test_names::ONE, &[])])),
                ],
            )]),
        ),
    ]);
    let setlist = Setlist::read_data(set).expect("the scenario's set is valid");
    App::new(Document::new(setlist, None))
}

fn fish(more: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(FileLayout::NAME, Data::text(test_names::FISH))];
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
        .find(|tab| tab.label == synths::MSG_INSTRUMENT_SETTINGS_TAB)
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
    tab.top.into_iter().find(|field| field.label == synths::MSG_VOICES_LABEL)
}

fn oscillators_of(kind: &str, more: &[(&str, Data)]) -> Data {
    let mut pairs = vec![(OSCILLATORS, map(&[(spec::TYPE, Data::text(kind))]))];
    pairs.extend(more.iter().cloned());
    sound_of(spec::BASIC, &pairs)
}

#[test]
fn voices_stand_with_the_oscillators_and_play_as_their_type_does() {
    let one = 1.to_string();
    for kind in [spec::SID, spec::POCKET, spec::ASHEVILLE, spec::OH3] {
        let shown = voices_field_of(oscillators_of(kind, &[]));
        let plays_only_one = [spec::ASHEVILLE, spec::OH3].contains(&kind);
        if plays_only_one {
            assert!(shown.is_none(), "{kind} offers no Voices");
        } else {
            let shown = shown.expect("Voices over the oscillators");
            assert_eq!(shown.value(), one, "{kind} starts on one voice");
        }
        let played = Sound::of(&instrument_of(&built_in_fish(oscillators_of(kind, &[]))));
        assert_eq!(played.value(spec::VOICES), Data::Whole(1), "{kind} is sent as one voice");
    }
    let basic =
        voices_field_of(oscillators_of(spec::BASIC, &[])).expect("Voices over Basic's oscillators");
    assert_ne!(basic.value(), one, "Basic plays several voices");
    assert!(voices_field_of(oscillators_of(spec::DRUM, &[])).is_none(), "a drum shows no Voices");
}

#[test]
fn a_new_type_of_oscillators_plays_its_own_voices() {
    let raised = Data::Whole(MAX_VOICES.into());
    let sound = Sound::of(&instrument_of(&built_in_fish(oscillators_of(
        spec::BASIC,
        &[(spec::VOICES, raised.clone())],
    ))));
    let asheville = sound.with_part_type(OSCILLATORS, spec::ASHEVILLE);
    let mono = Sound::of(&instrument_of(&built_in_fish(asheville)));
    assert_eq!(mono.value(spec::VOICES), Data::Whole(1));
    let raised_again =
        Sound::of(&instrument_of(&built_in_fish(mono.with_value(spec::VOICES, raised.clone()))));
    assert_eq!(raised_again.value(spec::VOICES), raised);
}

#[test]
fn a_new_type_of_oscillators_keeps_every_envelope_and_the_filter() {
    let own_attack = 7;
    let attack = Data::Whole(own_attack);
    let chosen = Sound::of(&instrument_of(&built_in_fish(oscillators_of(spec::BASIC, &[]))));
    let mut sound = chosen.with_part_type(SoundSetting::FILTER, spec::LADDER);
    for envelope in [spec::ENV1, spec::ENV2, spec::ENV3] {
        let typed =
            Sound::of(&instrument_of(&built_in_fish(sound))).with_part_type(envelope, spec::ADSR);
        sound = Sound::of(&instrument_of(&built_in_fish(typed))).with_part_value(
            envelope,
            spec::ATTACK,
            attack.clone(),
        );
    }
    let before = Sound::of(&instrument_of(&built_in_fish(sound)));
    for (kind, _) in oscillators::offered() {
        let after =
            Sound::of(&instrument_of(&built_in_fish(before.with_part_type(OSCILLATORS, kind))));
        for part in [SoundSetting::FILTER, spec::ENV1, spec::ENV2, spec::ENV3] {
            assert_eq!(after.part(part), before.part(part), "choosing {kind} keeps {part}");
        }
    }
}

/// The fields of a FluidSynth instrument's Voice tab.
fn voice_fields(app: &App) -> Vec<Field> {
    let voice = tab_named(app, synths::MSG_VOICE_TAB);
    voice.columns.iter().flat_map(|column| column.fields.clone()).collect()
}

fn labels_of(fields: &[Field]) -> Vec<&str> {
    fields.iter().map(|field| field.label.as_str()).collect()
}

#[test]
fn the_settings_tab_shows_its_engines_own_fields_and_fluidsynths_voice_tab_its_sound() {
    let outside_device = "a synthesizer";
    let fluid = engine_app(fish(&[
        (InstrumentSetting::DEVICE, Data::text(FLUIDSYNTH_DEVICE)),
        (InstrumentSetting::GM_SOUND, Data::Whole(1)),
    ]));
    let (tabs, fields) = engine_tabs(&fluid);
    assert_eq!(
        tabs,
        [synths::MSG_INSTRUMENT_SETTINGS_TAB, synths::MSG_VOICE_TAB, synths::MSG_FX_TAB]
    );
    assert_eq!(labels_of(&fields), [synths::MSG_MIXER_LABEL, synths::MSG_PAN_LABEL]);
    let center = named(synths::MSG_SOUND_PERCENT_SHOWN, &[(fill::NUMBER, DEFAULT_PAN.into())]);
    let pan_place = 1;
    assert!(fields[pan_place].value().ends_with(&center), "{}", fields[pan_place].value());
    let voice = voice_fields(&fluid);
    assert_eq!(labels_of(&voice), [synths::MSG_GM_SOUND_LABEL, synths::MSG_CHANNEL_LABEL]);
    let channel_place = 1;
    assert_eq!(voice[channel_place].value(), synths::MSG_AUTO_CHANNEL_SHOWN);
    let drums = engine_app(fish(&[
        (InstrumentSetting::DEVICE, Data::text(FLUIDSYNTH_DEVICE)),
        (InstrumentSetting::ROLE, Data::text(InstrumentRole::PERCUSSION)),
    ]));
    let (_, fields) = engine_tabs(&drums);
    assert_eq!(labels_of(&fields), [synths::MSG_MIXER_LABEL, synths::MSG_PAN_LABEL]);
    let drum_voice = voice_fields(&drums);
    assert_eq!(labels_of(&drum_voice), [synths::MSG_CHANNEL_LABEL]);
    assert_eq!(drum_voice[0].value(), synths::MSG_DRUM_CHANNEL_SHOWN);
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
    assert_eq!(tabs.first().map(String::as_str), Some(synths::MSG_INSTRUMENT_SETTINGS_TAB));
    assert!(tabs.iter().any(|tab| tab == synths::MSG_OSCILLATORS_TAB));
    let placing = [synths::MSG_MIXER_LABEL, synths::MSG_PAN_LABEL];
    assert_eq!(labels_of(&fields)[..placing.len()], placing);
    assert!(
        !labels_of(&fields).contains(&synths::MSG_VOICES_LABEL),
        "Voices stands with the oscillators, not beside the Settings"
    );
    let off = engine_app(fish(&[(InstrumentSetting::KIND, Data::text(InstrumentKind::OFF))]));
    let (tabs, fields) = engine_tabs(&off);
    assert_eq!(tabs, [synths::MSG_INSTRUMENT_SETTINGS_TAB]);
    assert!(fields.is_empty());
}

#[test]
fn choosing_an_engine_sets_kind_and_device() {
    let outside_device = "a synthesizer";
    let mut app = engine_app(fish(&[(InstrumentSetting::DEVICE, Data::text(outside_device))]));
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
        Edit::Choice(llamatron_model::objects::choices::constants::pages::FLUIDSYNTH.to_string()),
    );
    assert_eq!(
        InstrumentEditor::engine_of(&instrument_of(&app)),
        llamatron_model::objects::choices::constants::pages::FLUIDSYNTH
    );
    edit_field(
        &editor,
        &mut app,
        engine,
        Edit::Choice(
            llamatron_model::objects::choices::constants::pages::BUILT_IN_SYNTH.to_string(),
        ),
    );
    assert_eq!(
        InstrumentEditor::engine_of(&instrument_of(&app)),
        llamatron_model::objects::choices::constants::pages::BUILT_IN_SYNTH
    );
    edit_field(&editor, &mut app, engine, Edit::Choice(spec::OFF.to_string()));
    assert_eq!(InstrumentEditor::engine_of(&instrument_of(&app)), spec::OFF);
    edit_field(&editor, &mut app, engine, Edit::Choice(InstrumentKind::MIDI.to_string()));
    let held = instrument_of(&app);
    assert_eq!(InstrumentEditor::engine_of(&held), InstrumentKind::MIDI);
    assert_eq!(held.device(), None);
}

#[test]
fn choosing_fluidsynth_starts_a_melodic_instrument_on_the_piano_and_a_drum_on_nothing() {
    let gm_sound_of =
        |app: &App| app.document.setlist().instrument(&fish_key()).and_then(Instrument::gm_sound);
    let fluidsynth =
        Edit::Choice(llamatron_model::objects::choices::constants::pages::FLUIDSYNTH.to_string());
    let editor = InstrumentEditor { name: fish_key() };
    let mut melodic = engine_app(fish(&[]));
    edit_field(&editor, &mut melodic, Write::Engine, fluidsynth.clone());
    assert_eq!(gm_sound_of(&melodic), Some(STARTING_GM_SOUND));
    let chosen_sound = 34;
    let mut chosen =
        engine_app(fish(&[(InstrumentSetting::GM_SOUND, Data::Whole(chosen_sound.into()))]));
    edit_field(&editor, &mut chosen, Write::Engine, fluidsynth.clone());
    assert_eq!(gm_sound_of(&chosen), Some(chosen_sound), "a chosen sound stays");
    let mut drums =
        engine_app(fish(&[(InstrumentSetting::ROLE, Data::text(InstrumentRole::PERCUSSION))]));
    edit_field(&editor, &mut drums, Write::Engine, fluidsynth);
    assert_eq!(gm_sound_of(&drums), None);
}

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
fn an_lfo_rate_shows_its_hertz_and_key_shows_only_at_audio_rate() {
    let fields_of = |lfo: &[(&str, Data)]| {
        let app =
            engine_app(built_in_fish(sound_of(spec::BASIC, &[(LFOS, Data::List(vec![map(lfo)]))])));
        let editor = InstrumentEditor { name: fish_key() };
        let mut wiring = Wiring::of(&editor);
        let instrument = app.document.setlist().instrument(&fish_key()).expect("the instrument");
        let tab = editor.lfos_tab(&app, &Sound::of(instrument), &mut wiring);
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
    let rate = labeled(&medium, modulators::text::MSG_RATE).expect("a Rate");
    let shown = named(
        synths::MSG_LFO_RATE_SHOWN,
        &[
            (fill::PERCENT, percent.into()),
            (
                fill::HERTZ,
                hertz_text(lfo_speed::hertz(spec::MEDIUM, percent as f64)).as_str().into(),
            ),
        ],
    );
    assert!(rate.value().ends_with(&shown), "{}", rate.value());
    assert!(labeled(&medium, modulators::text::MSG_KEY).is_none(), "no Key below Very High");
    let twice = "2:1";
    let keyed = fields_of(&[
        (spec::ON, Data::Bool(true)),
        (spec::SPEED, Data::text(spec::VERY_HIGH)),
        (spec::KEY, Data::Bool(true)),
        (spec::RATIO, Data::text(twice)),
    ]);
    assert!(labeled(&keyed, modulators::text::MSG_KEY).is_some());
    let ratio = labeled(&keyed, modulators::text::MSG_RATIO).expect("a ratio in the Rate's place");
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
        let keys = names.iter().map(|name| (!name.starts_with(NOT_A_NAME), name.to_lowercase()));
        assert!(keys.is_sorted(), "{names:?}");
    }
}

#[test]
fn the_drum_machines_are_listed_by_name() {
    let machine = described(spec::DRUM).and_then(|part| part.setting(spec::MACHINE));
    let Some(Control::Choice { names, .. }) = machine.map(|setting| setting.control) else {
        panic!("Machine is a choice");
    };
    assert!(names.is_sorted(), "{names:?}");
}

#[test]
fn no_field_shows_an_unfilled_placeholder() {
    let unfilled = '{';
    let engines = ENGINES_OF_ROLE.iter().flat_map(|(_, engines)| engines.iter().copied());
    let pairs =
        engines.flat_map(|engine| REGISTRY.iter().map(move |entry| (engine, entry.part.name)));
    for (engine, effect) in pairs {
        let effects = Data::List(vec![map(&[(EFFECT, Data::text(effect))])]);
        let app = engine_app(built_in_fish(sound_of(engine, &[(EFFECTS, effects)])));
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
                assert!(!text.contains(unfilled), "{engine} with {effect}, {}: {text}", tab.label);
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
    let headings: Vec<Option<String>> =
        oscillators.columns.iter().map(|column| column.heading.clone()).collect();
    let first = named(oscillators::text::MSG_OSCILLATOR_HEADING, &[(fill::NUMBER, 1.into())]);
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
    let shown = |key: &str| named_in(MSG_MATRIX_DESTINATION_NAMES, key);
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
        let cell = SourceCell { label: MSG_SOURCE, current: spec::NONE, via: false };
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
    use llamatron_synthesis::synth::envelopes::adsr::ADSR;
    use llamatron_synthesis::synth::modulators::snail::SNAIL;

    let snail = map(&[(spec::TYPE, Data::text(spec::SNAIL))]);
    let adsr = map(&[(spec::TYPE, Data::text(spec::ADSR))]);
    let more = [(LFOS, Data::List(vec![snail])), (spec::ENV1, adsr)];
    let sound = Sound::of(&instrument_of(&built_in_fish(sound_of(spec::BASIC, &more))));
    let matrix_choices = MatrixChoices::of(&sound);
    let with_type = |shown: &str, kind: &str| {
        named(
            synths::MSG_MATRIX_CHOICE_WITH_TYPE,
            &[(fill::NAME, shown.into()), (fill::KIND, kind.into())],
        )
    };
    let listed = |field: &Field| field.choice_labels();
    let source_name = |key: &str| named_in(MSG_MATRIX_SOURCE_NAMES, key);
    let cell = SourceCell { label: MSG_SOURCE, current: spec::LFO1_SLOW_X, via: false };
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
    assert!(sources.contains(&with_type(&envelope, ADSR.shown_name)), "{sources:?}");
    assert_eq!(source.value(), snail_output);
    let destination =
        InstrumentEditor::destination_field(MSG_DESTINATION, spec::NONE, &matrix_choices);
    let snail_input = named_in(MSG_MATRIX_DESTINATION_NAMES, spec::LFO1_SLOW);
    let typed_input = snail_slot + &after_slot(&snail_input);
    let destinations = listed(&destination);
    assert!(destinations.contains(&typed_input), "{destinations:?}");
}

#[test]
fn the_matrix_names_its_oscillators_and_keeps_per_note_sh_a_source() {
    let (as_source, as_via) = (false, true);
    let names_of = |engine: &str, via: bool| -> Vec<String> {
        let cell = SourceCell { label: MSG_SOURCE, current: spec::NONE, via };
        let field = InstrumentEditor::source_field(&cell, &matrix_choices(engine, &[]));
        field.choice_labels()
    };
    let first = named_in(MSG_MATRIX_SOURCE_NAMES, spec::OSC);
    let per_note = named_in(MSG_MATRIX_SOURCE_NAMES, SOURCES_ONLY[0]);
    let one = names_of(spec::BASIC, as_source);
    assert_eq!(one.iter().filter(|name| **name == first).count(), 1, "{one:?}");
    let three = names_of(spec::ASHEVILLE, as_source);
    for source in [spec::OSC1, spec::OSC2, spec::OSC3] {
        assert!(three.contains(&named_in(MSG_MATRIX_SOURCE_NAMES, source)), "{three:?}");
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
    use llamatron_synthesis::synth::matrix::{slot, text};
    let amount = 30;
    let lane = map(&[
        (spec::SOURCE, Data::text(spec::LFO1)),
        (spec::DESTINATION, Data::text(spec::CUTOFF)),
        (spec::AMOUNT, Data::Whole(amount.into())),
    ]);
    let none = map(&[]);
    let lanes = Data::List(vec![none, lane]);
    let app = engine_app(built_in_fish(sound_of(spec::BASIC, &[(spec::MATRIX, lanes)])));
    let mut tracker = Tracker::new(app.document);
    tracker.resize(LARGE_WIDTH, LARGE_HEIGHT);
    let editor = InstrumentEditor { name: fish_key() };
    let page = FieldPage::new(editor);
    let page_name = Named::name(&page).to_string();
    tracker.app.session.chosen_tabs.insert(page_name, synths::MSG_MATRIX_TAB.to_string());
    tracker.app.show_page(Box::new(page));
    tracker.process_requests();
    let source = named_in(MSG_MATRIX_SOURCE_NAMES, spec::LFO1);
    let destination = named_in(MSG_MATRIX_DESTINATION_NAMES, spec::CUTOFF);
    let routed_lane = 2;
    let lane_two = named(text::MSG_LANE_LABEL, &[(fill::NUMBER, routed_lane.into())]);
    go_to(&mut tracker, &[&source, &destination]);
    let screen = Screen::of(&tracker);
    let shown = screen.lines();
    let headings = [
        slot::SOURCE.shown.unwrap_or(slot::SOURCE.label),
        slot::VIA.shown.unwrap_or(slot::VIA.label),
        slot::DESTINATION.shown.unwrap_or(slot::DESTINATION.label),
        text::MSG_POLARITY_HEADING,
        slot::AMOUNT.shown.unwrap_or(slot::AMOUNT.label),
    ];
    assert!(
        shown.iter().any(|line| headings.iter().all(|heading| line.contains(heading))),
        "{shown:#?}"
    );
    let row = screen.cursor_row().expect("the cursor on lane 2");
    assert!(row.contains(&lane_two), "{row}");
    let signed = named(synths::MSG_SIGNED_PERCENT_SHOWN, &[(fill::NUMBER, amount.into())]);
    assert!(row.contains(&signed), "{row}");
    for number in 1..=MATRIX_SLOTS as usize {
        let label = named(text::MSG_LANE_LABEL, &[(fill::NUMBER, number.into())]);
        let none_label = named_in(MSG_MATRIX_SOURCE_NAMES, spec::NONE);
        assert!(
            shown.iter().any(|line| line.contains(&format!("{label} "))
                && (line.contains(&none_label) || line.contains(&source))),
            "lane {number}: {shown:#?}"
        );
    }
    let range = InstrumentEditor::amount_range(amount, spec::LFO1, spec::BIPOLAR);
    let said = named(
        text::MSG_ROUTE_REMARK,
        &[
            (fill::SOURCE, source.as_str().into()),
            (fill::DESTINATION, destination.as_str().into()),
            (fill::RANGE, range.as_str().into()),
        ],
    );
    let edge = shown.iter().find(|line| line.contains(&said)).expect("the lane's route said");
    assert!(edge.starts_with(BoxCharacters::BOTTOM_LEFT), "{edge}");
}

fn is_connection_visible(app: &App, key: &'static str) -> bool {
    let field = field_writing(app, Write::Connection(key)).expect("the toggle is drawn");
    field.value() == marks::MSG_TOGGLE_ON
}

#[test]
fn choosing_a_low_pass_gate_switches_its_connections_off_in_one_undo_step() {
    use llamatron_synthesis::synth::{amp, low_pass_gate};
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
    edit_field(&editor, &mut app, amp_type, Edit::Choice(amp::clean::CLEAN.name.to_string()));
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
    edit_field(&editor, &mut app, amp_type, Edit::Choice(amp::clean::CLEAN.name.to_string()));
    app.document.record_edit();
    assert!(!is_connection_visible(&app, to_amp), "switched off by hand, it stays off");
}

fn connection_drawn(app: &App, key: &'static str) -> bool {
    field_writing(app, Write::Connection(key)).is_some()
}

#[test]
fn to_filter_is_hidden_while_the_filter_tab_holds_the_low_pass_gate() {
    use llamatron_synthesis::synth::{filters, low_pass_gate};
    let mut app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let editor = InstrumentEditor { name: fish_key() };
    let to_filter = spec::DISCONNECT_FILTER;
    let filter_type = Write::PartType(SoundSetting::FILTER);
    let in_filter = low_pass_gate::IN_FILTER.name.to_string();
    edit_field(&editor, &mut app, filter_type, Edit::Choice(in_filter));
    assert!(!connection_drawn(&app, to_filter), "nothing for To Filter to reach");
    let ladder = filters::ladder::LADDER.name.to_string();
    let filter_type = Write::PartType(SoundSetting::FILTER);
    edit_field(&editor, &mut app, filter_type, Edit::Choice(ladder));
    assert!(is_connection_visible(&app, to_filter), "back with a filter, on again");
    let amp_type = Write::PartType(spec::AMP);
    let in_amp = low_pass_gate::IN_AMP.name.to_string();
    edit_field(&editor, &mut app, amp_type, Edit::Choice(in_amp));
    assert!(connection_drawn(&app, to_filter), "a filter still stands on the Filter tab");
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
    use llamatron_core::editing::edited::Edited;
    use llamatron_screen_reader::reader::{go_down_to, press, turn_to_tab};
    use llamatron_synthesis::synth::envelopes::adsr::AdsrEnvelope;
    use llamatron_synthesis::synth::envelopes::text::MSG_RELEASE;

    use super::reset_tests::{on_a_synth, sound};
    use crate::keybindings::ValueField;
    use crate::keys::constants::keys;

    let mut tracker = on_a_synth();
    turn_to_tab(&mut tracker, keys::PAGEDOWN, synths::MSG_ENVELOPES_TAB);
    go_down_to(&mut tracker, MSG_RELEASE);
    let release =
        |tracker: &Tracker| AdsrEnvelope::from_data(&sound(tracker).part(spec::ENV1)).release();
    let type_in = |tracker: &mut Tracker, milliseconds: i64| {
        let shown = release(tracker).to_string();
        press(tracker, &ValueField::ENTER);
        for _ in shown.chars() {
            tracker.press(keys::BACKSPACE);
        }
        for digit in milliseconds.to_string().chars() {
            tracker.press(&digit.to_string());
        }
        tracker.press(keys::ENTER);
    };
    let (typed, held, stepped) = (5, 200, 210);
    type_in(&mut tracker, typed);
    assert_eq!(release(&tracker), typed, "typed, it is taken as typed");
    type_in(&mut tracker, held);
    press(&mut tracker, &ValueField::MORE);
    assert_eq!(release(&tracker), stepped, "] steps it by its stride");
}

#[test]
fn an_instrument_a_track_holds_is_edited_inside_the_track() {
    let set = read_set("playing/a_synth_used_by_two_tracks.yml");
    let mut tracker = Tracker::new(Document::new(set, None));
    let lead = HoldingTrack { song: SONG, track: LEAD };
    let editor = InstrumentEditor { name: lead.key() };
    tracker.app.show_page(Box::new(FieldPage::new(editor.clone())));
    tracker.process_requests();
    let screen = Screen::of(&tracker);
    assert!(screen.shows(LEAD));
    let switched_on = Edit::Toggle(true);
    editor.edit_write(&mut tracker.app, Write::Sound(GLIDES), &switched_on);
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
