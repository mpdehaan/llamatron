// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The whole sound's tests: what it plays where it leaves a setting or a part out, and what a part's type and a value
//! set over its preset leave behind.

use llamatron_core::editing::plain::PlainValue;

use super::block::EffectBlock;
use super::settings::VOLUME;
use super::*;

/// A sound of a type of oscillators and nothing else.
fn sound_of(oscillators: &str) -> SynthSound {
    let part = Data::map_of(vec![(spec::TYPE, Data::text(oscillators))]);
    SynthSound::from_data(&Data::map_of(vec![(spec::OSCILLATORS, part)]))
}

/// What the preset of a type holds under a word.
fn in_preset(kind: &str, word: &str) -> Data {
    oscillators::preset(kind)
        .map(|preset| preset.to_data())
        .and_then(|preset| preset.get(word).cloned())
        .unwrap_or(Data::Null)
}

/// A sound that sets nothing but its oscillators' type plays the preset of the first type of their family, a drum's
/// MechaDrum's, a kit's the kit's and any other Basic's: its other parts, and its own settings the preset gives; a
/// setting no preset gives plays its default.
#[test]
fn a_sound_of_only_its_oscillators_plays_its_familys_preset() {
    for entry in oscillators::REGISTRY {
        let sound = sound_of(entry.name);
        let first = oscillators::first_taken(entry.range);
        for part in VOICE_PARTS.into_iter().filter(|part| *part != spec::OSCILLATORS) {
            assert_eq!(sound.part(part), in_preset(first, part), "{} {part}", entry.name);
        }
        assert_eq!(sound.get(&VOLUME), VOLUME.default_value());
        let written = Data::map_of(vec![(spec::TYPE, Data::text(entry.name))]);
        assert_eq!(sound.to_data(), Data::map_of(vec![(spec::OSCILLATORS, written)]));
    }
}

/// A part's value set equal to its own default, where its preset gives another, is kept and played as set, as Env 2's
/// Decay set to the ADSR's own default plays that and not Basic's preset's.
#[test]
fn a_value_equal_to_its_default_over_a_preset_that_differs_stays_written() {
    let mut sound = SynthSound::from_data(&Data::Null);
    let envelope = spec::ENV2;
    let part = sound.part(envelope);
    let starts = sound.part_starts(envelope);
    let editor = editor(envelope, spec::ADSR).expect("the ADSR is an object");
    let decay = |starts: &Data| {
        let rows = (editor.columns)(&part, starts).into_iter().flat_map(|column| column.rows);
        rows.into_iter().find(|row| row.facts.setting == Some(spec::DECAY)).expect("a Decay")
    };
    let own_default = decay(&Data::Null).facts.default.expect("a default");
    let preset_decay = decay(&starts).facts.played;
    assert_ne!(own_default, preset_decay);
    let stored = (editor.store)(&part, &starts, decay(&starts).key, &own_default)
        .expect("the ADSR takes its own default");
    sound.set_part(envelope, stored);
    let played = sound.part_value(envelope, spec::DECAY);
    assert_eq!(PlainValue::of(Some(&played)), own_default);
    let written = SynthSound::from_data(&sound.to_data()).part_value(envelope, spec::DECAY);
    assert_eq!(written, played);
}

/// Changing a part's type starts that part again, its preset's where the preset is of the type, and leaves every
/// other part as it was.
#[test]
fn changing_a_parts_type_starts_the_part_again_and_leaves_the_others() {
    let mut sound = sound_of(spec::OH3);
    let envelope = spec::ENV2;
    sound.set_part(envelope, Data::map_of(vec![(spec::TYPE, Data::text(spec::ADSR))]));
    let oscillators = sound.part(spec::OSCILLATORS);
    sound.set_part_type(envelope, spec::AR);
    assert_eq!(sound.part(envelope), Data::map_of(vec![(spec::TYPE, Data::text(spec::AR))]));
    sound.set_part_type(envelope, spec::ADSR);
    assert_eq!(sound.part(envelope), in_preset(spec::BASIC, envelope));
    assert_eq!(sound.part(spec::OSCILLATORS), oscillators);
}

/// A drum whose Env 1 is set Off, given oscillators that never offer Env 1 Off, starts Env 1 again on what they start
/// it on, so that no part holds a type its picker does not offer; given another drum's, Env 1 stays Off.
#[test]
fn oscillators_that_take_env_1_off_its_picker_start_it_again() {
    let off = Data::map_of(vec![(spec::TYPE, Data::text(envelopes::OFF))]);
    let drums = oscillators::REGISTRY.iter().filter(|entry| entry.range.is_drum());
    for (drum, other) in
        drums.flat_map(|drum| oscillators::REGISTRY.iter().map(move |other| (drum, other)))
    {
        let mut sound = sound_of(drum.name);
        sound.set_part(spec::ENV1, off.clone());
        sound.set_part_type(spec::OSCILLATORS, other.name);
        let env_1 = sound.part_type(spec::ENV1);
        assert!(
            is_offered(&sound, spec::ENV1, &env_1),
            "{} after {}: {env_1}",
            other.name,
            drum.name
        );
        if other.range.is_drum() {
            assert_eq!(env_1, envelopes::OFF, "{} after {}", other.name, drum.name);
        }
    }
}

/// Every preset, as the engine is sent it, plays each part of a voice whole: the preset's type, and every value the
/// preset gives a setting of that type.
#[test]
fn every_preset_is_played_with_each_part_whole() {
    let kinds = oscillators::REGISTRY.iter().filter(|entry| entry.preset.is_some());
    for kind in kinds.map(|entry| entry.name) {
        let played = SynthSound::from_data(&sound_of(kind).played());
        for part in VOICE_PARTS {
            let preset = in_preset(kind, part);
            let whole = played.part(part);
            let part_type = preset.get(spec::TYPE).and_then(Data::as_str).unwrap_or_default();
            assert_eq!(played.part_type(part), part_type, "{kind} {part}");
            for name in setting_names(part, part_type) {
                let given = preset.get(name).filter(|value| !value.is_null());
                assert!(given.is_none_or(|value| whole.get(name) == Some(value)), "{kind} {name}");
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
        let mut block = EffectBlock::of_item(&data);
        assert_eq!(block.item_data(), data, "{}", entry.name);
        let effect = EffectBlock::row(block::EFFECT.id()).expect("the Effect's row");
        let other = PlainValue::Text(effects::EMPTY.to_string());
        assert_eq!(effect.value.store(&mut block, &other), Ok(()));
        let keys = |data: &Data| {
            data.as_map().unwrap_or_default().iter().map(|(key, _)| key.clone()).collect::<Vec<_>>()
        };
        assert_eq!(keys(&block.item_data()), keys(&data), "{}", entry.name);
        assert_eq!(effect.value.store(&mut block, &PlainValue::Nothing), Ok(()));
        assert_eq!(block.get(&block::EFFECT), effects::EMPTY, "{}", entry.name);
    }
}
