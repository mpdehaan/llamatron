// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the Oscillators tab.
use llamatron_core::data::Data;
use llamatron_core::editing::allowed::KindValues;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::kind::ValueKind;
use llamatron_model::file::constants::file_format::{TrackTypeWords, TrackWords};
use llamatron_session::playback::instrument_sound::Sound;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::OSCILLATORS;
use llamatron_synthesis::synth::oscillators;
use llamatron_synthesis::synth::sound::settings::{MAX_VOICES, VOICES};

use super::tests::{
    built_in_fish, engine_app, engine_tabs, fish_key, instrument_of, labels_of, sound_of,
    tab_named, track_app, with_part_type,
};
use super::*;
use crate::prelude::*;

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

fn voices_field_of(app: &App) -> Option<Field> {
    let tab = tab_named(app, synths::MSG_OSCILLATORS_TAB);
    tab.top.into_iter().find(|field| field.label == synths::MSG_VOICES_LABEL)
}

#[test]
fn voices_stand_with_the_oscillators_and_play_as_their_type_does() {
    let one = 1.to_string();
    for kind in [spec::SID, spec::POCKET, spec::ASHEVILLE, spec::OH3] {
        let shown = voices_field_of(&engine_app(built_in_fish(sound_of(kind, &[]))));
        let plays_only_one = [spec::ASHEVILLE, spec::OH3].contains(&kind);
        if plays_only_one {
            assert!(shown.is_none(), "{kind} offers no Voices");
        } else {
            let shown = shown.expect("Voices over the oscillators");
            assert_eq!(shown.value(), one, "{kind} starts on one voice");
        }
        let played = Sound::of(&instrument_of(&built_in_fish(sound_of(kind, &[]))));
        assert_eq!(played.synth().get(&VOICES), 1, "{kind} is sent as one voice");
    }
    let basic = voices_field_of(&engine_app(built_in_fish(sound_of(spec::BASIC, &[]))))
        .expect("Voices over Basic's oscillators");
    assert_ne!(basic.value(), one, "Basic plays several voices");
    let drum_track = [(TrackWords::TRACK_TYPE, Data::text(TrackTypeWords::DRUM))];
    let drum = track_app(built_in_fish(sound_of(spec::DRUM, &[])), &drum_track);
    assert!(voices_field_of(&drum).is_none(), "a drum shows no Voices");
}

#[test]
fn a_new_type_of_oscillators_plays_its_own_voices() {
    let raised = Data::Whole(MAX_VOICES.into());
    let sound = Sound::of(&instrument_of(&built_in_fish(sound_of(
        spec::BASIC,
        &[(spec::VOICES, raised.clone())],
    ))));
    let asheville = with_part_type(&sound, OSCILLATORS, spec::ASHEVILLE);
    let mono = Sound::of(&instrument_of(&built_in_fish(asheville)));
    assert_eq!(mono.synth().get(&VOICES), 1);
    let raised_again =
        Sound::of(&instrument_of(&built_in_fish(mono.with_value(spec::VOICES, raised.clone()))));
    assert_eq!(Data::whole(raised_again.synth().get(&VOICES)), raised);
}

#[test]
fn a_new_type_of_oscillators_keeps_every_envelope_and_the_filter() {
    let own_attack = 7;
    let attack = Data::Whole(own_attack);
    let chosen = Sound::of(&instrument_of(&built_in_fish(sound_of(spec::BASIC, &[]))));
    let mut sound = with_part_type(&chosen, SoundWords::FILTER, spec::LADDER);
    for envelope in [spec::ENV1, spec::ENV2, spec::ENV3] {
        let typed =
            with_part_type(&Sound::of(&instrument_of(&built_in_fish(sound))), envelope, spec::ADSR);
        sound = Sound::of(&instrument_of(&built_in_fish(typed))).with_part_value(
            envelope,
            spec::ATTACK,
            attack.clone(),
        );
    }
    let before = Sound::of(&instrument_of(&built_in_fish(sound)));
    for (kind, _) in oscillators::offered() {
        let after =
            Sound::of(&instrument_of(&built_in_fish(with_part_type(&before, OSCILLATORS, kind))));
        for part in [SoundWords::FILTER, spec::ENV1, spec::ENV2, spec::ENV3] {
            assert_eq!(after.part(part), before.part(part), "choosing {kind} keeps {part}");
        }
    }
}

#[test]
fn basics_tab_shows_its_one_oscillator_alone() {
    let app = engine_app(built_in_fish(sound_of(spec::BASIC, &[])));
    let editor = InstrumentEditor { name: fish_key() };
    let nodes = editor.built(&app);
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
    let first =
        named(oscillators::basic::text::MSG_OSCILLATOR_HEADING, &[(fill::NUMBER, 1.into())]);
    assert_eq!(headings, [Some(first)]);
}

#[test]
fn the_drum_machines_are_listed_by_name() {
    let KindValues::Listed(choices) = oscillators::drum_voice::MACHINE.kind().offered() else {
        panic!("Machine is a choice");
    };
    let names: Vec<&str> = choices.iter().map(|choice| choice.label.as_str()).collect();
    assert!(names.is_sorted(), "{names:?}");
}
