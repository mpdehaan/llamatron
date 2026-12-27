// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The whole sound's tests: what it plays where it leaves a setting or a part out, and what a part's type and a value
//! set over its part config leave behind.

use llamatron_core::editing::described::HasLayout as _;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;

use super::block::{EffectBlock, BYPASS};
use super::modulator_slot::ModulatorSlot;
use super::settings::{GLIDE, GLIDES, GLIDE_SHAPE, VOLUME};
use super::*;
use crate::effects::plugin::PLUGIN_ID;
use crate::synth::matrix::offered::OfferPlace;

/// A sound of a type of oscillators and nothing else.
fn sound_of(oscillators: &str) -> SynthSound {
    let part = Data::map_of(vec![(spec::TYPE, Data::text(oscillators))]);
    SynthSound::from_data(&Data::map_of(vec![(spec::OSCILLATORS, part)]))
}

/// What the starting config of a type holds under a word.
fn in_part_config(kind: &str, word: &str) -> Data {
    let entry = oscillators::REGISTRY.iter().find(|entry| entry.name == kind);
    let config = entry.map_or(Data::Null, oscillators::starting_config);
    config.get(word).cloned().unwrap_or(Data::Null)
}

/// A sound that sets nothing but its oscillators' type plays its type's starting config: the part config of the first type
/// of their family, a drum's MechaDrum's, a kit's the kit's and any other Basic's, with what the type starts on over it;
/// its filter and Amp, and its own settings the config gives; a setting no config gives plays its default.
#[test]
fn a_sound_of_only_its_oscillators_plays_its_familys_part_config() {
    for entry in oscillators::REGISTRY {
        let sound = sound_of(entry.name);
        for part in [SoundWords::FILTER, spec::AMP] {
            assert_eq!(sound.part(part), in_part_config(entry.name, part), "{} {part}", entry.name);
        }
        assert_eq!(sound.get(&VOLUME), VOLUME.default_value());
        let written = Data::map_of(vec![(spec::TYPE, Data::text(entry.name))]);
        assert_eq!(sound.to_data(), Data::map_of(vec![(spec::OSCILLATORS, written)]));
    }
}

/// The number of the modulator that the trials choose as a route's Via.
const READ_MODULATOR: usize = 2;

/// A part or a slot of a type alone.
fn typed(kind: &str) -> Data {
    Data::map_of(vec![(spec::TYPE, Data::text(kind))])
}

/// What a person does to a sound in a trial of what uses its envelopes and modulators.
#[derive(Debug)]
enum SoundEdit {
    /// Chooses the type of a part, by the part's word.
    Choose(&'static str, &'static str),
    /// Turns Disconnect Amp on.
    DisconnectAmp,
    /// Turns Disconnect Amp off.
    ConnectAmp,
    /// Turns Disconnect Filter on.
    DisconnectFilter,
    /// Chooses an envelope as a route's Source and Mod 2 as its Via.
    RouteFrom(&'static str),
    /// Clears the route.
    ClearRoute,
    /// Sets the Attack of an envelope, by its part's word.
    SetAttack(&'static str),
    /// Sets the Rate of Mod 2.
    SetRate,
}

impl SoundEdit {
    fn change(&self, sound: &mut SynthSound) {
        let (attack, rate) = (5, 70);
        match self {
            SoundEdit::DisconnectAmp => {
                assert_eq!(sound.set(&DISCONNECT_AMP, Some(true)), Ok(()));
            }
            SoundEdit::ConnectAmp => {
                assert_eq!(sound.set(&DISCONNECT_AMP, Some(false)), Ok(()));
            }
            SoundEdit::DisconnectFilter => {
                assert_eq!(sound.set(&DISCONNECT_FILTER, Some(true)), Ok(()));
            }
            SoundEdit::Choose(part, kind) => sound.set_part_type(part, kind),
            SoundEdit::RouteFrom(source) => {
                let via = OfferPlace::Slot(READ_MODULATOR).word("");
                let route = Data::map_of(vec![
                    (spec::SOURCE, Data::text(source)),
                    (spec::VIA, Data::text(&via)),
                ]);
                sound.set_items(spec::MATRIX, vec![route]);
            }
            SoundEdit::ClearRoute => sound.set_items(spec::MATRIX, Vec::new()),
            SoundEdit::SetAttack(part) => {
                let mut envelope = sound.part(part);
                envelope.set(spec::ATTACK, Data::whole(attack));
                sound.set_part(part, envelope);
            }
            SoundEdit::SetRate => {
                let mut slots = vec![Data::Map(Vec::new()); READ_MODULATOR];
                slots[READ_MODULATOR - 1] = sound.item(LFOS, READ_MODULATOR);
                slots[READ_MODULATOR - 1].set(spec::RATE_PERCENT, Data::whole(rate));
                sound.set_items(LFOS, slots);
            }
        }
    }
}

/// An envelope and a modulator of a sound are of a type where something uses them or their settings were set by hand,
/// and none everywhere else: Env 1 is used by the Amp it opens, Env 2 by the filter it moves, and any envelope or
/// modulator by a Mod Matrix route that reads it. An envelope whose connection is switched off by hand stays as it is.
#[test]
fn an_envelope_or_a_modulator_that_nothing_uses_is_none() {
    use spec::{ADSR, AR, BASIC, ENV1, ENV2, ENV3, GLITCH_DRUM, LADDER, LFO, NONE};
    use SoundEdit::{
        Choose, ClearRoute, ConnectAmp, DisconnectAmp, DisconnectFilter, RouteFrom, SetAttack,
        SetRate,
    };
    let (guitar, organ) =
        (oscillators::guitar::constants::NAME, oscillators::organ::constants::NAME);
    let (stringy, drone) =
        (oscillators::stringy::constants::NAME, oscillators::drone::constants::NAME);
    let filter = SoundWords::FILTER;
    let trials: Vec<(&str, Vec<SoundEdit>, [&str; ENVELOPE_PARTS.len()], &str)> = vec![
        (guitar, vec![], [NONE, NONE, NONE], NONE),
        (organ, vec![], [NONE, NONE, NONE], NONE),
        (stringy, vec![], [NONE, NONE, NONE], NONE),
        (GLITCH_DRUM, vec![], [NONE, NONE, NONE], NONE),
        (BASIC, vec![], [ADSR, ADSR, NONE], NONE),
        (drone, vec![], [ADSR, NONE, NONE], NONE),
        (BASIC, vec![Choose(filter, NONE)], [ADSR, NONE, NONE], NONE),
        (guitar, vec![Choose(filter, LADDER)], [NONE, ADSR, NONE], NONE),
        (BASIC, vec![DisconnectFilter], [ADSR, ADSR, NONE], NONE),
        (BASIC, vec![DisconnectFilter, Choose(filter, NONE)], [ADSR, NONE, NONE], NONE),
        (BASIC, vec![DisconnectAmp], [ADSR, ADSR, NONE], NONE),
        (BASIC, vec![DisconnectAmp, ConnectAmp], [ADSR, ADSR, NONE], NONE),
        (guitar, vec![ConnectAmp], [ADSR, NONE, NONE], NONE),
        (guitar, vec![ConnectAmp, DisconnectAmp], [ADSR, NONE, NONE], NONE),
        (BASIC, vec![RouteFrom(ENV3)], [ADSR, ADSR, ADSR], LFO),
        (drone, vec![RouteFrom(ENV2)], [ADSR, ADSR, NONE], LFO),
        (guitar, vec![RouteFrom(ENV1)], [ADSR, NONE, NONE], LFO),
        (BASIC, vec![RouteFrom(ENV3), ClearRoute], [ADSR, ADSR, NONE], NONE),
        (BASIC, vec![RouteFrom(ENV3), SetAttack(ENV3), ClearRoute], [ADSR, ADSR, ADSR], NONE),
        (BASIC, vec![RouteFrom(ENV3), SetRate, ClearRoute], [ADSR, ADSR, NONE], LFO),
        (BASIC, vec![Choose(ENV3, AR)], [ADSR, ADSR, AR], NONE),
    ];
    for (oscillators, edits, envelopes, modulator) in trials {
        let mut sound = sound_of(oscillators);
        for edit in &edits {
            edit.change(&mut sound);
        }
        let mut modulators = [NONE; modulators::LFO_COUNT];
        modulators[READ_MODULATOR - 1] = modulator;
        let read = SynthSound::from_data(&sound.to_data());
        for sound in [&sound, &read] {
            let types = ENVELOPE_PARTS.map(|part| sound.part_type(part));
            assert_eq!(types, envelopes, "the envelopes of {oscillators} after {edits:?}");
            let types: [String; modulators::LFO_COUNT] =
                std::array::from_fn(|place| sound.list_item::<ModulatorSlot>(place + 1).kind());
            assert_eq!(types, modulators, "the modulators of {oscillators} after {edits:?}");
        }
    }
}

/// An envelope that a route begins to read has the settings its part config starts it at.
#[test]
fn an_envelope_that_a_route_reads_starts_as_its_part_config_does() {
    for part in ENVELOPE_PARTS {
        let mut sound = sound_of(spec::BASIC);
        SoundEdit::RouteFrom(part).change(&mut sound);
        assert_eq!(sound.part(part), in_part_config(spec::BASIC, part), "{part}");
        assert_eq!(sound.item(LFOS, READ_MODULATOR), typed(spec::LFO));
    }
}

/// A part's value set equal to its own default, where its part config gives another, is kept and played as set, as Env 2's
/// Decay set to the ADSR's own default plays that and not Basic's part config's.
#[test]
fn a_value_equal_to_its_default_over_a_part_config_that_differs_stays_written() {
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
    let part_config_decay = decay(&starts).facts.effective;
    assert_ne!(own_default, part_config_decay);
    let stored = (editor.store)(&part, &starts, decay(&starts).key, &own_default)
        .expect("the ADSR takes its own default");
    sound.set_part(envelope, stored);
    // Env 2 plays second of the envelopes.
    let decay = |sound: &SynthSound| {
        let envelopes =
            sound.played().get(spec::ENVELOPES).and_then(Data::as_list).map(<[Data]>::to_vec);
        envelopes.unwrap_or_default()[1].get(spec::DECAY).cloned()
    };
    let played = decay(&sound);
    assert_eq!(PlainValue::of(played.as_ref()), own_default);
    assert_eq!(decay(&SynthSound::from_data(&sound.to_data())), played);
}

/// Changing a part's type starts that part again, its part config's where the part config is of the type, and leaves every
/// other part as it was.
#[test]
fn changing_a_parts_type_starts_the_part_again_and_leaves_the_others() {
    let mut sound = sound_of(spec::OH3);
    let envelope = spec::ENV2;
    sound.set_part(envelope, Data::map_of(vec![(spec::TYPE, Data::text(spec::ADSR))]));
    let oscillators = sound.part(spec::OSCILLATORS);
    sound.set_part_type(envelope, spec::AD);
    assert_eq!(sound.part(envelope), Data::map_of(vec![(spec::TYPE, Data::text(spec::AD))]));
    sound.set_part_type(envelope, spec::ADSR);
    assert_eq!(sound.part(envelope), in_part_config(spec::BASIC, envelope));
    assert_eq!(sound.part(spec::OSCILLATORS), oscillators);
}

/// Every family's part config, as the engine is sent it, plays each part of a voice whole, each envelope read by a
/// route: the part config's type, and every value the part config gives a setting of that type.
#[test]
fn every_part_config_is_played_with_each_part_whole() {
    let is_first = |entry: &&OscillatorEntry| entry.name == oscillators::first_taken(entry.range);
    let kinds = oscillators::REGISTRY.iter().filter(is_first);
    let route = |part: &'static str| Data::map_of(vec![(spec::SOURCE, Data::text(part))]);
    for kind in kinds.map(|entry| entry.name) {
        let mut sound = sound_of(kind);
        sound.set_items(spec::MATRIX, ENVELOPE_PARTS.map(route).to_vec());
        let played = SynthSound::from_data(&sound.played());
        for part in VOICE_PARTS {
            let part_config = in_part_config(kind, part);
            let whole = played.part(part);
            let part_type = part_config.get(spec::TYPE).and_then(Data::as_str).unwrap_or_default();
            assert_eq!(played.part_type(part), part_type, "{kind} {part}");
            for name in editor(part, part_type).map(|editor| (editor.names)()).unwrap_or_default() {
                let given = part_config.get(name).filter(|value| !value.is_null());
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
        pairs.extend((entry.editor.names)().into_iter().map(|name| (name, settings_value.clone())));
        let data = Data::map_of(pairs);
        let mut block = EffectBlock::of_item(&data);
        assert_eq!(block.item_data(), data, "{}", entry.name);
        let effect = EffectBlock::row(EFFECT.id()).expect("the Effect's row");
        let other = PlainValue::Text(effects::EMPTY.to_string());
        assert_eq!(effect.value().store(&mut block, &other), Ok(()));
        let keys = |data: &Data| {
            data.as_map().unwrap_or_default().iter().map(|(key, _)| key.clone()).collect::<Vec<_>>()
        };
        assert_eq!(keys(&block.item_data()), keys(&data), "{}", entry.name);
        assert_eq!(effect.value().store(&mut block, &PlainValue::Nothing), Ok(()));
        assert_eq!(block.get(&EFFECT), effects::EMPTY, "{}", entry.name);
    }
}

/// Every effect with a Mix, chosen in a block where another effect had a Mix other than the one this effect starts at,
/// starts at its own Mix, the block's other settings staying; chosen again, it plays on at the Mix it was set to
/// (4342 A).
#[test]
fn every_effect_chosen_in_a_block_starts_at_its_own_mix() {
    let effect = EffectBlock::row(EFFECT.id()).expect("the Effect's row");
    for entry in effects::REGISTRY {
        let Some(mix) = entry.mix else {
            continue;
        };
        let other = effects::REGISTRY.iter().find(|other| other.name != entry.name);
        let other = other.expect("a second effect").name;
        let set_mix = mix.default_value() / 2;
        let data = Data::map_of(vec![
            (spec::BYPASS, Data::Bool(true)),
            (spec::EFFECT, Data::text(other)),
            (spec::MIX, Data::whole(set_mix)),
        ]);
        let mut block = EffectBlock::of_item(&data);
        let chosen = PlainValue::Text(entry.name.to_string());
        assert_eq!(effect.value().store(&mut block, &chosen), Ok(()), "{}", entry.name);
        assert_eq!(block.get(mix), mix.default_value(), "{} after {other}", entry.name);
        assert!(block.get(&BYPASS), "{}: Bypass stays", entry.name);
        assert_eq!(block.set(mix, Some(set_mix)), Ok(()));
        assert_eq!(effect.value().store(&mut block, &chosen), Ok(()), "{}", entry.name);
        assert_eq!(block.get(mix), set_mix, "{} chosen again", entry.name);
    }
}

/// FX 1's rotary speaker, its speed moved by Mod 1, swapped onto an empty FX 3: FX 3 holds it with its settings, FX 1
/// is empty, the route moves FX 3's speed, and the empty blocks after the last are left out; swapped back, all is as
/// it was.
#[test]
fn two_effect_blocks_swapped_take_their_effects_and_routes_with_them() {
    let (first, third) = (1, 3);
    let speed = |number: usize| OfferPlace::Block(number).word(spec::BLOCK_SPEED);
    let lfo = OfferPlace::Slot(first).word("");
    let rotary = Data::map_of(vec![
        (spec::EFFECT, Data::text(spec::ROTARY)),
        (spec::BYPASS, Data::Bool(true)),
    ]);
    let route = Data::map_of(vec![
        (spec::SOURCE, Data::text(&lfo)),
        (spec::DESTINATION, Data::text(&speed(first))),
    ]);
    let data = Data::map_of(vec![
        (spec::EFFECTS, Data::List(vec![rotary.clone()])),
        (spec::MATRIX, Data::List(vec![route])),
    ]);
    let mut sound = SynthSound::from_data(&data);
    sound.swap_effect_blocks(first, third);
    let empty = Data::Map(Vec::new());
    assert_eq!(sound.items(spec::EFFECTS), [empty.clone(), empty, rotary]);
    let moved = sound.list_item::<MatrixRoute>(first);
    assert_eq!(moved.get(&crate::synth::matrix::DESTINATION), speed(third));
    sound.swap_effect_blocks(third, first);
    assert_eq!(sound.to_data(), SynthSound::from_data(&data).to_data(), "swapped back");
}

/// An effect block of an effect, with an id saved in it where one is given.
fn block_with_id(effect: &str, id: Option<i64>) -> Data {
    let id = id.map(|id| (spec::PLUGIN_ID, Data::Whole(id.into())));
    let pairs = [(spec::EFFECT, Data::text(effect))].into_iter().chain(id);
    Data::map_of(pairs.collect())
}

/// Each plugin effect of a sound has an id of its own however its blocks were saved: with none, with one, with one that
/// another plugin effect before it has, or beside another effect's block where an id was left; an id that is its own
/// stays as it is, and no other effect is given one.
#[test]
fn each_plugin_effect_of_a_sound_has_an_id_of_its_own() {
    let plugin = |id| block_with_id(spec::PLUGIN_EFFECT, id);
    let rotary = |id| block_with_id(spec::ROTARY, id);
    let every_id: Vec<Option<i64>> = (1..=effects::EFFECT_BLOCKS as i64).map(Some).collect();
    let (first, second, last) = (every_id[0], every_id[1], every_id[every_id.len() - 1]);
    let cases = [
        (vec![plugin(None), plugin(None)], vec![first, second]),
        (vec![plugin(second), plugin(None)], vec![second, first]),
        (vec![plugin(second), plugin(second)], vec![second, first]),
        (vec![plugin(None), rotary(first)], vec![second, None]),
        (vec![rotary(None), plugin(last)], vec![None, last]),
    ];
    for (blocks, expected) in cases {
        let sound = SynthSound::from_data(&Data::map_of(vec![(spec::EFFECTS, Data::List(blocks))]));
        let blocks = sound.items(spec::EFFECTS);
        let effects = blocks.iter().map(PluginEffectSettings::of_block);
        let ids: Vec<Option<i64>> = effects.map(|effect| effect?.own(&PLUGIN_ID)).collect();
        assert_eq!(ids, expected, "{blocks:?}");
    }
}

/// A sound of each type of oscillators plays the Voices its starting config gives: its own, else its family's.
#[test]
fn a_sound_of_each_type_of_oscillators_plays_the_voices_its_entry_gives() {
    for entry in oscillators::REGISTRY {
        let given = in_part_config(entry.name, spec::VOICES).as_i64();
        let voices = given.unwrap_or_else(|| VOICES.default_value());
        assert_eq!(sound_of(entry.name).get(&VOICES), voices, "{}", entry.name);
    }
}

/// Speech shows its glide time a second time, as Pitch glide, and neither Voices nor Glide, which it does not play
/// (3472 A, 3473 A); a type that offers Glide, playing one voice, shows Voices, Glide and its time, and no Pitch glide.
#[test]
fn speech_shows_pitch_glide_and_neither_voices_nor_glide() {
    let layout = SynthSound::layout();
    let row = |id: SettingId| layout.setting(id).expect("the sound lays the setting out");
    let pitch_glide = row(GLIDE.id().again());
    let (speech, mut basic) = (sound_of(spec::SPEECH), sound_of(spec::BASIC));
    let one_voice = 1;
    basic.set(&VOICES, Some(one_voice)).expect("one voice, which glides");
    let any_track = SoundContext { track_takes: Suitability::Any };
    assert!(pitch_glide.is_visible(&speech, &any_track), "speech shows Pitch glide");
    assert!(!pitch_glide.is_visible(&basic, &any_track), "Basic shows no Pitch glide");
    for id in [VOICES.id(), GLIDES.id(), GLIDE.id(), GLIDE_SHAPE.id()] {
        let row = row(id);
        assert!(!row.is_visible(&speech, &any_track), "speech shows no {}", row.file_key());
        assert!(row.is_visible(&basic, &any_track), "Basic shows {}", row.file_key());
    }
}

/// A part whose type unhooks a connection switches it off, unless the sound switches it on by hand.
#[test]
fn a_part_that_unhooks_a_connection_switches_it_off_unless_set_by_hand() {
    for part in VOICE_PARTS {
        for (kind, _) in offered_types(part) {
            let Some(described) = component(part, kind).and_then(|component| component.part())
            else {
                continue;
            };
            for connection in [&DISCONNECT_FILTER, &DISCONNECT_AMP] {
                let mut sound = SynthSound::from_data(&Data::Null);
                sound.set_part(part, Data::map_of(vec![(spec::TYPE, Data::text(kind))]));
                let unhooks = described.unhooks.contains(&connection.id());
                assert_eq!(sound.connection_off(connection), unhooks, "{part} {kind}");
                assert_eq!(sound.set(connection, Some(false)), Ok(()));
                assert!(!sound.connection_off(connection), "{part} {kind} on by hand");
            }
        }
    }
}
