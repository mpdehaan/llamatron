// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The tracker's choices and the backend's registries agree both ways: every type, effect, shape, source and
//! destination the Instrument page offers is written into a sound's spec as a name its registry holds, so that nothing
//! the page offers falls through to something else, and every registered name is one the page can write, so that
//! nothing registered is unreachable. Each list is walked, never typed out here.

use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_synthesis::constants::file_format::SoundWords;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::{EFFECT, EFFECTS, ENVELOPES, OSCILLATORS};
use llamatron_synthesis::drums::machines::MACHINES;
use llamatron_synthesis::effects;
use llamatron_synthesis::effects::knobs::KNOB_DESTINATIONS;
use llamatron_synthesis::synth::matrix::text::{
    MSG_MATRIX_DESTINATION_NAMES, MSG_MATRIX_SOURCE_NAMES,
};
use llamatron_synthesis::synth::sound::VOICE_PARTS;
use llamatron_synthesis::synth::{
    amp, envelopes, filters, matrix, modulators as lfos, oscillators,
};
use llamatron_tests::sounds::{built_in, list, settings, DRUMS_FROM};
use llamatron_tests::test_names;
use llamatron_tracker::playback::instrument_sound::Sound;
use llamatron_tracker::playback::sound_spec::synth_spec;
use llamatron_tracker::tables::sounds::offered_types;

/// The spec the tracker writes for a built-in instrument playing a sound.
fn spec_of(sound: Data) -> Data {
    synth_spec(&Sound::of(&built_in(sound)), DRUMS_FROM)
}

/// How many envelope slots a sound has.
const ENVELOPE_SLOTS: usize = 3;

/// A spec's part's type, as the backend reads it.
fn written_type(spec: &Data, part: &str) -> String {
    let found = if let Some(slot) = part.strip_prefix(test_names::ENV) {
        let place: usize = slot.parse::<usize>().expect("an envelope slot's number") - 1;
        spec.get(ENVELOPES)
            .and_then(Data::as_list)
            .and_then(|envelopes| envelopes.get(place))
            .and_then(|envelope| envelope.get(spec::TYPE))
            .cloned()
    } else {
        spec.get(part).and_then(|written| written.get(spec::TYPE)).cloned()
    };
    found
        .and_then(|name| name.as_str().map(str::to_string))
        .unwrap_or_else(|| spec::NONE.to_string())
}

/// The names a backend registry holds for a part of a voice.
fn registered(part: &str) -> BTreeSet<&'static str> {
    match part {
        OSCILLATORS => oscillators::REGISTRY.iter().map(|entry| entry.name).collect(),
        SoundWords::FILTER => filters::REGISTRY.iter().map(|entry| entry.name).collect(),
        spec::AMP => amp::REGISTRY.iter().map(|entry| entry.name).collect(),
        envelope if envelope.starts_with(test_names::ENV) => {
            envelopes::REGISTRY.iter().map(|entry| entry.name).collect()
        }
        other => panic!("the part {other} has no registry these tests know of"),
    }
}

/// The sound of the basic engine with a part set to a type, the other envelope slots ADSRs.
fn sound_with(part: &str, kind: &str) -> Data {
    let typed = |name: &str| settings(&[(spec::TYPE, Data::text(name))]);
    let engine = (SoundWords::ENGINE, Data::text(spec::BASIC));
    if let Some(slot) = part.strip_prefix(test_names::ENV) {
        let place: usize = slot.parse::<usize>().expect("an envelope slot's number") - 1;
        let slots = (0..ENVELOPE_SLOTS)
            .map(|number| typed(if number == place { kind } else { spec::ADSR }))
            .collect();
        return settings(&[engine, (ENVELOPES, list(slots))]);
    }
    settings(&[engine, (part, typed(kind))])
}

/// Which registry a part's types are held in: the three envelope slots share one.
fn registry_of(part: &str) -> &str {
    if part.starts_with(test_names::ENV) {
        ENVELOPES
    } else {
        part
    }
}

/// Every type the page offers for each part is written as a type that part's registry holds, and every registered
/// type is written for some choice the page offers in a part that registry serves.
#[test]
fn every_part_type_offered_is_registered_and_every_registered_type_is_offered() {
    let mut written: std::collections::BTreeMap<&str, BTreeSet<String>> =
        std::collections::BTreeMap::new();
    for part in VOICE_PARTS {
        let registry = registered(part);
        for (kind, _) in offered_types(part) {
            let name = written_type(&spec_of(sound_with(part, kind)), part);
            assert!(
                registry.contains(name.as_str()),
                "{part} offers {kind}, written as {name}, which no registry holds"
            );
            written.entry(registry_of(part)).or_default().insert(name);
        }
    }
    for part in VOICE_PARTS {
        let written = &written[registry_of(part)];
        for name in registered(part) {
            assert!(
                written.contains(name),
                "{part}'s registry holds {name}, which the page never writes"
            );
        }
    }
}

/// The effect picker offers the empty block and every registered effect, each once, and each effect is written into
/// the spec as itself.
#[test]
fn every_registered_effect_is_offered_once_and_written_as_itself() {
    let offered: Vec<&str> = effects::offered().into_iter().map(|(name, _)| name).collect();
    let once: BTreeSet<&str> = offered.iter().copied().collect();
    assert_eq!(once.len(), offered.len(), "no effect is offered twice");
    assert_eq!(offered.first(), Some(&spec::NONE), "the empty block comes first");
    assert_eq!(offered.len(), effects::REGISTRY.len() + 1, "every registered effect is offered");
    for name in offered.iter().filter(|name| **name != spec::NONE) {
        let effect = settings(&[(EFFECT, Data::text(name))]);
        let written_spec = spec_of(settings(&[
            (SoundWords::ENGINE, Data::text(spec::BASIC)),
            (EFFECTS, list(vec![effect])),
        ]));
        let written = written_spec
            .get(EFFECTS)
            .and_then(Data::as_list)
            .and_then(|blocks| blocks.first())
            .and_then(|block| block.get(EFFECT))
            .and_then(Data::as_str);
        assert_eq!(written, Some(*name), "the effect {name} is written as itself");
    }
}

/// Every LFO shape its Shape setting offers is registered, and every registered shape is one it offers.
#[test]
fn every_lfo_shape_offered_is_registered_and_every_registered_shape_is_offered() {
    let offered: BTreeSet<&str> =
        lfos::text::MSG_SHAPE_NAMES.iter().map(|(word, _)| *word).collect();
    let registered: BTreeSet<&str> = lfos::SHAPES.iter().map(|choice| choice.name).collect();
    assert_eq!(offered, registered);
}

/// Every Mod Matrix source and destination the matrix's tables name is registered, and every registered one is one the
/// tables name.
#[test]
fn every_matrix_source_and_destination_offered_is_registered_and_every_registered_one_is_offered() {
    let sources: BTreeSet<&str> = MSG_MATRIX_SOURCE_NAMES
        .iter()
        .map(|(word, _)| *word)
        .filter(|word| *word != spec::NONE)
        .collect();
    let registered_sources: BTreeSet<&str> =
        matrix::SOURCES.iter().map(|choice| choice.name).collect();
    assert_eq!(sources, registered_sources);
    let destinations: BTreeSet<&str> = MSG_MATRIX_DESTINATION_NAMES
        .iter()
        .map(|(word, _)| *word)
        .filter(|word| *word != spec::NONE)
        .collect();
    let registered_destinations: BTreeSet<&str> = matrix::DESTINATIONS
        .iter()
        .map(|choice| choice.name)
        .chain(matrix::RATE_DESTINATIONS.iter().copied())
        .chain(matrix::WEIGHT_DESTINATIONS.iter().flatten().copied())
        .chain(KNOB_DESTINATIONS.iter().flatten().copied())
        .collect();
    assert_eq!(destinations, registered_destinations);
}

/// The words a row of MechaDrum's page offers, with a machine chosen.
fn offered_by_mechadrum(machine: &str, key: &str) -> Vec<String> {
    let editor = oscillators::editor(spec::DRUM).expect("MechaDrum's editor");
    let drum =
        settings(&[(spec::TYPE, Data::text(spec::DRUM)), (spec::MACHINE, Data::text(machine))]);
    let rows = (editor.columns)(&drum, &Data::Null).into_iter().flat_map(|column| column.rows);
    let row = rows.into_iter().find(|row| row.facts.setting == Some(key));
    let choices = row.and_then(|row| row.facts.choices).unwrap_or_default();
    choices
        .into_iter()
        .filter_map(|choice| choice.value.into_data()?.as_str().map(str::to_string))
        .collect()
}

/// MechaDrum offers every machine there is, and each machine's models in the order they are in.
#[test]
fn mechadrum_offers_every_machine_and_every_model() {
    let machines: BTreeSet<String> =
        MACHINES.iter().map(|machine| machine.name.to_string()).collect();
    let offered: BTreeSet<String> =
        offered_by_mechadrum(spec::KICK, spec::MACHINE).into_iter().collect();
    assert_eq!(offered, machines);
    for machine in MACHINES {
        let models: Vec<&str> = machine.models.iter().map(|model| model.name).collect();
        let offered = machine.model_key.map(|key| offered_by_mechadrum(machine.name, key));
        match offered {
            Some(offered) => assert_eq!(offered, models, "{}", machine.name),
            None => assert_eq!(models.len(), 1, "{}", machine.name),
        }
    }
}
