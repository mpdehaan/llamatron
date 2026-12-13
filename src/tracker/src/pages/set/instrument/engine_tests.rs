// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the engine's Settings tab and the choice of engine.
use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::word::ClosedSet as _;
use llamatron_midi::MAX_CHANNEL;
use llamatron_model::file::constants::file_format::{
    InstrumentWords, SoundEngineWords, TrackTypeWords, TrackWords,
};
use llamatron_model::objects::choices::sound_engine::SoundEngine;
use llamatron_model::objects::instrument::{Instrument, CHANNEL, DEVICE, GM_SOUND, SOUND_ENGINE};
use llamatron_model::objects::instrument_settings::STARTING_GM_SOUND;
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::instrument_spec::CENTER_PAN;
use llamatron_synthesis::synth::oscillators::drum_voice;

use super::tests::{
    built_in_fish, edit_labeled, engine_app, engine_tabs, field_labeled, fish, fish_key, labels_of,
    sound_of, tab_named, track_app,
};
use super::*;
use crate::fields::field::Edit;
use crate::prelude::*;

/// The fields of a FluidSynth instrument's Voice tab.
fn voice_fields(app: &App) -> Vec<Field> {
    let voice = tab_named(app, synths::MSG_VOICE_TAB);
    voice.columns.iter().flat_map(|column| column.fields.clone()).collect()
}

/// An instrument's setting naming its engine, as its file writes it.
fn engine_word(engine: &str) -> (&str, Data) {
    (InstrumentWords::SOUND_ENGINE, Data::text(engine))
}

/// A track's setting naming its type, as its file writes it.
fn track_type(word: &str) -> [(&str, Data); 1] {
    [(TrackWords::TRACK_TYPE, Data::text(word))]
}

/// The fish's instrument as the set holds it.
fn instrument_of(app: &App) -> Instrument {
    app.session.document.setlist().instrument(&fish_key()).expect("the fish").clone()
}

#[test]
fn a_number_typed_into_a_prompted_number_is_stored_and_one_past_its_limits_takes_the_limit() {
    let outside_device = "a synthesizer";
    let mut app = engine_app(fish(&[
        engine_word(SoundEngineWords::MIDI),
        (InstrumentWords::DEVICE, Data::text(outside_device)),
    ]));
    let typed = 5;
    edit_labeled(&mut app, synths::MSG_CHANNEL_LABEL, Edit::Text(typed.to_string()));
    assert_eq!(instrument_of(&app).own(&CHANNEL), Some(typed));
    edit_labeled(&mut app, synths::MSG_CHANNEL_LABEL, Edit::Text((MAX_CHANNEL + 1).to_string()));
    assert_eq!(instrument_of(&app).own(&CHANNEL), Some(MAX_CHANNEL));
}

/// Chooses an engine on the Engine field.
fn choose(app: &mut App, engine: SoundEngine) {
    edit_labeled(app, synths::MSG_ENGINE_LABEL, Edit::Choice(engine.word().to_string()));
}

#[test]
fn the_settings_tab_shows_its_engines_own_fields_and_fluidsynths_voice_tab_its_sound() {
    let outside_device = "a synthesizer";
    let fluid = engine_app(fish(&[
        engine_word(SoundEngineWords::FLUIDSYNTH),
        (InstrumentWords::GM_SOUND, Data::Whole(1)),
    ]));
    let (tabs, fields) = engine_tabs(&fluid);
    assert_eq!(
        tabs,
        [synths::MSG_INSTRUMENT_SETTINGS_TAB, synths::MSG_VOICE_TAB, synths::MSG_FX_TAB]
    );
    assert_eq!(labels_of(&fields), [synths::MSG_MIXER_LABEL, synths::MSG_PAN_LABEL]);
    let center = named(synths::MSG_SOUND_PERCENT_SHOWN, &[(fill::NUMBER, CENTER_PAN.into())]);
    let pan_place = 1;
    assert!(fields[pan_place].value().ends_with(&center), "{}", fields[pan_place].value());
    let voice = voice_fields(&fluid);
    assert_eq!(labels_of(&voice), [synths::MSG_GM_SOUND_LABEL, synths::MSG_CHANNEL_LABEL]);
    let channel_place = 1;
    assert_eq!(voice[channel_place].value(), synths::MSG_AUTO_CHANNEL_SHOWN);
    let drums = track_app(
        fish(&[engine_word(SoundEngineWords::FLUIDSYNTH)]),
        &track_type(TrackTypeWords::DRUM),
    );
    let (_, fields) = engine_tabs(&drums);
    assert_eq!(labels_of(&fields), [synths::MSG_MIXER_LABEL, synths::MSG_PAN_LABEL]);
    let drum_voice = voice_fields(&drums);
    assert_eq!(labels_of(&drum_voice), [synths::MSG_CHANNEL_LABEL]);
    assert_eq!(drum_voice[0].value(), synths::MSG_DRUM_CHANNEL_SHOWN);
    let outside_channel = 3;
    let outside = engine_app(fish(&[
        engine_word(SoundEngineWords::MIDI),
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
    let off = engine_app(fish(&[]));
    let (tabs, fields) = engine_tabs(&off);
    assert_eq!(tabs, [synths::MSG_INSTRUMENT_SETTINGS_TAB]);
    assert!(fields.is_empty());
}

/// Each engine's own settings stay while another plays the instrument: a MIDI device chosen is there again when MIDI is
/// chosen again.
#[test]
fn an_engine_chosen_again_keeps_its_own_settings() {
    let outside_device = "a synthesizer";
    let mut app = engine_app(fish(&[
        engine_word(SoundEngineWords::MIDI),
        (InstrumentWords::DEVICE, Data::text(outside_device)),
    ]));
    for engine in [SoundEngine::Fluidsynth, SoundEngine::Synth, SoundEngine::Off, SoundEngine::Midi]
    {
        choose(&mut app, engine);
        assert_eq!(instrument_of(&app).get(&SOUND_ENGINE), engine);
    }
    let midi = instrument_of(&app);
    assert_eq!(midi.own(&DEVICE).as_deref(), Some(outside_device));
    assert_eq!(midi.played_device().as_deref(), Some(outside_device));
}

/// Bksp on the Engine changes nothing: an instrument always has an Engine of its choosing.
#[test]
fn backspace_on_the_engine_changes_nothing() {
    let mut app = engine_app(fish(&[engine_word(SoundEngineWords::FLUIDSYNTH)]));
    let before = instrument_of(&app);
    let engine = field_labeled(&app, synths::MSG_ENGINE_LABEL).expect("the Engine field");
    let _ = engine.handle(&mut app, Edit::Clear);
    assert_eq!(instrument_of(&app), before);
}

#[test]
fn choosing_fluidsynth_starts_a_melodic_instrument_on_the_piano_and_a_drum_on_nothing() {
    let gm_sound_of = |app: &App| instrument_of(app).own(&GM_SOUND);
    let mut melodic = engine_app(fish(&[]));
    choose(&mut melodic, SoundEngine::Fluidsynth);
    assert_eq!(gm_sound_of(&melodic), Some(STARTING_GM_SOUND));
    let chosen_sound = 34;
    let mut chosen =
        engine_app(fish(&[(InstrumentWords::GM_SOUND, Data::Whole(chosen_sound.into()))]));
    choose(&mut chosen, SoundEngine::Fluidsynth);
    assert_eq!(gm_sound_of(&chosen), Some(chosen_sound), "a chosen sound stays");
    let mut drums = track_app(fish(&[]), &track_type(TrackTypeWords::DRUM));
    choose(&mut drums, SoundEngine::Fluidsynth);
    assert_eq!(gm_sound_of(&drums), None);
}

/// Choosing Synth for an instrument with no sound of its own starts it on the first oscillators its track takes: Basic
/// on a normal track, MechaDrum's single voice as a kick on a drum track, MechaDrum's kit on a kit track.
#[test]
fn choosing_synth_with_no_sound_starts_on_what_the_track_takes() {
    let tracks = [
        (TrackTypeWords::NORMAL, spec::BASIC),
        (TrackTypeWords::DRUM, spec::DRUM),
        (TrackTypeWords::KIT, spec::KIT),
    ];
    for (kind, oscillators) in tracks {
        let mut app = track_app(fish(&[]), &track_type(kind));
        choose(&mut app, SoundEngine::Synth);
        let sound = Sound::of(&instrument_of(&app)).synth().clone();
        assert_eq!(sound.part_type(spec::OSCILLATORS), oscillators, "{kind}");
        let played = sound.played();
        let machine = played.get(spec::OSCILLATORS).and_then(|part| part.get(spec::MACHINE));
        assert!(machine.is_none(), "the drum plays its Machine's default");
    }
    assert_eq!(drum_voice::MACHINE.default_value(), spec::KICK);
}
