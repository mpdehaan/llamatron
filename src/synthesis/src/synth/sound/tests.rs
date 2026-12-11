// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The whole sound's tests: what it plays where it leaves a setting or a part out, and what a part's type and a value
//! set over its preset leave behind.

use llamatron_core::editing::plain::PlainValue;

use super::settings::{GLIDE, VOLUME};
use super::*;

/// A sound of an engine and nothing else, as a new instrument's starts.
fn sound_of(engine: &str) -> SynthSound {
    SynthSound::from_data(&Data::map_of(vec![(SoundWords::ENGINE, Data::text(engine))]))
}

/// What an engine's preset holds under a word.
fn in_preset(engine: &str, word: &str) -> Data {
    oscillators::preset(engine)
        .map(|preset| preset.to_data())
        .and_then(|preset| preset.get(word).cloned())
        .unwrap_or(Data::Null)
}

/// A sound that sets nothing plays its engine's preset: its parts, and its own settings the preset gives; a setting no
/// preset gives plays its default.
#[test]
fn a_sound_with_no_settings_plays_its_engines_preset() {
    let sound = sound_of(spec::OH3);
    assert_eq!(sound.part(SoundWords::FILTER), in_preset(spec::OH3, SoundWords::FILTER));
    assert_eq!(Data::whole(sound.get(&GLIDE)), in_preset(spec::OH3, spec::GLIDE));
    assert_eq!(sound.get(&VOLUME), VOLUME.default_value());
    assert_eq!(sound.to_data(), Data::map_of(vec![(SoundWords::ENGINE, Data::text(spec::OH3))]));
}

/// A part's value set equal to its own default, where its engine's preset gives another, is kept and played as set,
/// as Oh3's Cutoff set to the diode's own default plays that and not the preset's.
#[test]
fn a_value_equal_to_its_default_over_a_preset_that_differs_stays_written() {
    let mut sound = sound_of(spec::OH3);
    let filter = SoundWords::FILTER;
    let part = sound.part(filter);
    let starts = sound.part_starts(filter);
    let editor = editor(filter, spec::DIODE).expect("the diode is an object");
    let cutoff = |starts: &Data| {
        let rows = (editor.columns)(&part, starts).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.facts.setting == Some(spec::CUTOFF)).expect("a Cutoff")
    };
    let own_default = cutoff(&Data::Null).facts.default.expect("a default");
    let preset_cutoff = cutoff(&starts).facts.played;
    assert_ne!(own_default, preset_cutoff);
    let stored = (editor.store)(&part, &starts, cutoff(&starts).key, &own_default)
        .expect("the diode takes its own default");
    sound.set_part(filter, stored);
    let played = sound.part_value(filter, spec::CUTOFF);
    assert_eq!(PlainValue::of(Some(&played)), own_default);
    let written = SynthSound::from_data(&sound.to_data()).part_value(filter, spec::CUTOFF);
    assert_eq!(written, played);
}

/// Changing a part's type starts that part again, its preset's where the preset is of the type, and leaves every
/// other part as it was.
#[test]
fn changing_a_parts_type_starts_the_part_again_and_leaves_the_others() {
    let mut sound = sound_of(spec::OH3);
    let filter = SoundWords::FILTER;
    sound.set_part(filter, Data::map_of(vec![(spec::TYPE, Data::text(spec::DIODE))]));
    let oscillators = sound.part(spec::OSCILLATORS);
    sound.set_part_type(filter, spec::LADDER);
    assert_eq!(sound.part(filter), Data::map_of(vec![(spec::TYPE, Data::text(spec::LADDER))]));
    sound.set_part_type(filter, spec::DIODE);
    assert_eq!(sound.part(filter), in_preset(spec::OH3, filter));
    assert_eq!(sound.part(spec::OSCILLATORS), oscillators);
}

/// Every engine's preset, as the engine is sent it, plays each part of a voice whole: the preset's type, and every
/// value the preset gives a setting of that type.
#[test]
fn every_engines_preset_is_played_with_each_part_whole() {
    let engines = oscillators::REGISTRY.iter().filter(|entry| entry.preset.is_some());
    for engine in engines.map(|entry| entry.name) {
        let played = SynthSound::from_data(&sound_of(engine).played());
        for part in VOICE_PARTS {
            let preset = in_preset(engine, part);
            let whole = played.part(part);
            let kind = preset.get(spec::TYPE).and_then(Data::as_str).unwrap_or_default();
            assert_eq!(played.part_type(part), kind, "{engine} {part}");
            for name in setting_names(part, kind) {
                let given = preset.get(name).filter(|value| !value.is_null());
                assert!(
                    given.is_none_or(|value| whole.get(name) == Some(value)),
                    "{engine} {name}"
                );
            }
        }
    }
}

/// An effect block of every effect is written as it was read, its effect's settings in their order included; its
/// Effect, chosen again, stays in its place, and taken out leaves the empty block's playing.
#[test]
fn an_effect_block_keeps_its_effects_settings_and_its_effect_stays_in_place() {
    let settings_value = Data::whole(1);
    for entry in effects::REGISTRY {
        let mut pairs =
            vec![(spec::BYPASS, Data::Bool(true)), (spec::EFFECT, Data::text(entry.name))];
        pairs.extend((entry.names)().into_iter().map(|name| (name, settings_value.clone())));
        let data = Data::map_of(pairs);
        let mut block = EffectBlock::from_data(&data);
        assert_eq!(block.to_data(), data, "{}", entry.name);
        let effect = EffectBlock::row(block::EFFECT.id()).expect("the Effect's row");
        let other = PlainValue::Text(effects::EMPTY.to_string());
        assert_eq!(effect.value.store(&mut block, &other), Ok(()));
        let keys = |data: &Data| {
            data.as_map().unwrap_or_default().iter().map(|(key, _)| key.clone()).collect::<Vec<_>>()
        };
        assert_eq!(keys(&block.to_data()), keys(&data), "{}", entry.name);
        assert_eq!(effect.value.store(&mut block, &PlainValue::Nothing), Ok(()));
        assert_eq!(block.get(&block::EFFECT), effects::EMPTY, "{}", entry.name);
    }
}
