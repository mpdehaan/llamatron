// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the engine's Settings tab and the choice of engine.
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::file::constants::file_format::{
    InstrumentKind, InstrumentRole, InstrumentWords, TrackWords, FLUIDSYNTH_DEVICE,
};
use llamatron_model::objects::instrument::{DEVICE, GM_SOUND};
use llamatron_model::schema::tables::defaults::{DEFAULT_PAN, STARTING_GM_SOUND};
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::synth::oscillators::drum_voice;

use super::tests::{
    built_in_fish, edit_field, engine_app, engine_tabs, fish, fish_key, labels_of, sound_of,
    tab_named, track_app,
};
use super::wiring::Write;
use super::*;
use crate::fields::field::Edit;
use crate::playback::instrument_sound::Sound;
use crate::prelude::*;

/// The fields of a FluidSynth instrument's Voice tab.
fn voice_fields(app: &App) -> Vec<Field> {
    let voice = tab_named(app, synths::MSG_VOICE_TAB);
    voice.columns.iter().flat_map(|column| column.fields.clone()).collect()
}

#[test]
fn the_settings_tab_shows_its_engines_own_fields_and_fluidsynths_voice_tab_its_sound() {
    let outside_device = "a synthesizer";
    let fluid = engine_app(fish(&[
        (InstrumentWords::DEVICE, Data::text(FLUIDSYNTH_DEVICE)),
        (InstrumentWords::GM_SOUND, Data::Whole(1)),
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
        (InstrumentWords::DEVICE, Data::text(FLUIDSYNTH_DEVICE)),
        (InstrumentWords::ROLE, Data::text(InstrumentRole::PERCUSSION)),
    ]));
    let (_, fields) = engine_tabs(&drums);
    assert_eq!(labels_of(&fields), [synths::MSG_MIXER_LABEL, synths::MSG_PAN_LABEL]);
    let drum_voice = voice_fields(&drums);
    assert_eq!(labels_of(&drum_voice), [synths::MSG_CHANNEL_LABEL]);
    assert_eq!(drum_voice[0].value(), synths::MSG_DRUM_CHANNEL_SHOWN);
    let outside_channel = 3;
    let outside = engine_app(fish(&[
        (InstrumentWords::DEVICE, Data::text(outside_device)),
        (InstrumentWords::CHANNEL, Data::Whole(outside_channel)),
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
    let off = engine_app(fish(&[(InstrumentWords::KIND, Data::text(InstrumentKind::OFF))]));
    let (tabs, fields) = engine_tabs(&off);
    assert_eq!(tabs, [synths::MSG_INSTRUMENT_SETTINGS_TAB]);
    assert!(fields.is_empty());
}

#[test]
fn choosing_an_engine_sets_kind_and_device() {
    let outside_device = "a synthesizer";
    let mut app = engine_app(fish(&[(InstrumentWords::DEVICE, Data::text(outside_device))]));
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
    let midi = instrument_of(&app);
    assert_eq!(InstrumentEditor::engine_of(&midi), InstrumentKind::MIDI);
    assert_eq!(midi.own(&DEVICE), None);
}

#[test]
fn choosing_fluidsynth_starts_a_melodic_instrument_on_the_piano_and_a_drum_on_nothing() {
    let gm_sound_of = |app: &App| {
        app.document.setlist().instrument(&fish_key()).and_then(|fish| fish.own(&GM_SOUND))
    };
    let fluidsynth =
        Edit::Choice(llamatron_model::objects::choices::constants::pages::FLUIDSYNTH.to_string());
    let editor = InstrumentEditor { name: fish_key() };
    let mut melodic = engine_app(fish(&[]));
    edit_field(&editor, &mut melodic, Write::Engine, fluidsynth.clone());
    assert_eq!(gm_sound_of(&melodic), Some(STARTING_GM_SOUND));
    let chosen_sound = 34;
    let mut chosen =
        engine_app(fish(&[(InstrumentWords::GM_SOUND, Data::Whole(chosen_sound.into()))]));
    edit_field(&editor, &mut chosen, Write::Engine, fluidsynth.clone());
    assert_eq!(gm_sound_of(&chosen), Some(chosen_sound), "a chosen sound stays");
    let mut drums =
        engine_app(fish(&[(InstrumentWords::ROLE, Data::text(InstrumentRole::PERCUSSION))]));
    edit_field(&editor, &mut drums, Write::Engine, fluidsynth);
    assert_eq!(gm_sound_of(&drums), None);
}

/// Choosing Synth for an instrument with no sound of its own starts it on the first oscillators its track takes: Basic
/// on a normal track, MechaDrum's single voice as a kick on a drum track, MechaDrum's kit on a kit track.
#[test]
fn choosing_synth_with_no_sound_starts_on_what_the_track_takes() {
    let synth = Edit::Choice(
        llamatron_model::objects::choices::constants::pages::BUILT_IN_SYNTH.to_string(),
    );
    let editor = InstrumentEditor { name: fish_key() };
    let tracks = [
        (None, spec::BASIC),
        (Some(TrackWords::DRUM), spec::DRUM),
        (Some(TrackWords::KIT), spec::KIT),
    ];
    for (marked, oscillators) in tracks {
        let marks: Vec<(&str, Data)> =
            marked.map(|word| (word, Data::Bool(true))).into_iter().collect();
        let off = fish(&[(InstrumentWords::KIND, Data::text(InstrumentKind::OFF))]);
        let mut app = track_app(off, &marks);
        edit_field(&editor, &mut app, Write::Engine, synth.clone());
        let instrument = app.document.setlist().instrument(&fish_key()).expect("the fish");
        let sound = Sound::of(instrument).synth().clone();
        assert_eq!(sound.part_type(spec::OSCILLATORS), oscillators, "{marked:?}");
        let machine = sound.part_value(spec::OSCILLATORS, spec::MACHINE);
        assert!(machine.is_null(), "the drum plays its Machine's default");
    }
    assert_eq!(drum_voice::MACHINE.default_value(), spec::KICK);
}
