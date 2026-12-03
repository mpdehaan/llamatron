// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Finds which sources and destinations the Mod Matrix offers, and their names in its pickers.

use llamatron_backend::parts::effects::{self, EFFECT_BLOCKS};
use llamatron_backend::parts::synth::{envelopes, modulators, oscillators};
use llamatron_model::schema::tables::limits::LFO_COUNT;
use llamatron_names::{fill, spec};
use llamatron_strings::{labels, named, synths};

use crate::document::settings::named_in;
use crate::pages::set::instrument::values::text;
use crate::playback::instrument_sound::{Sound, ENVELOPE_PARTS};

/// The names that every type of a part gives the Mod Matrix, and those that the instrument's current types give.
#[derive(Default)]
pub(in crate::pages::set::instrument) struct PartNames {
    of_all_types: Vec<String>,
    of_current_types: Vec<String>,
}

impl PartNames {
    pub(in crate::pages::set::instrument) fn allows(&self, name: &str) -> bool {
        let named = |names: &[String]| names.iter().any(|given| given == name);
        !named(&self.of_all_types) || named(&self.of_current_types)
    }
}

pub(in crate::pages::set::instrument) struct MatrixChoices {
    pub(in crate::pages::set::instrument) oscillators: PartNames,
    pub(in crate::pages::set::instrument) slots: PartNames,
    slot_types: Vec<String>,
    envelope_types: Vec<(&'static str, Option<&'static str>)>,
}

impl MatrixChoices {
    pub(in crate::pages::set::instrument) fn of(sound: &Sound) -> MatrixChoices {
        let mut given = MatrixChoices {
            oscillators: PartNames::default(),
            slots: PartNames::default(),
            slot_types: slot_types(sound),
            envelope_types: envelope_types(sound),
        };
        let held_oscillators = sound.part_type(spec::OSCILLATORS);
        for entry in oscillators::REGISTRY {
            let names = every_name(entry.part.offers);
            if entry.name == held_oscillators {
                given.oscillators.of_current_types.extend(names.clone());
            }
            given.oscillators.of_all_types.extend(names);
        }
        for number in 1..=LFO_COUNT as usize {
            let held = text(&sound.lfo_setting(number, spec::TYPE));
            for part in modulators::REGISTRY {
                let names = modulators::in_slot(&every_static(part.offers), number);
                if part.name == held {
                    given.slots.of_current_types.extend(names.clone());
                }
                given.slots.of_all_types.extend(names);
            }
        }
        for number in 1..=EFFECT_BLOCKS as usize {
            let held = text(&sound.effect_setting(number, spec::EFFECT));
            for entry in effects::REGISTRY {
                let names = effects::in_block(&every_static(entry.part.offers), number);
                if entry.part.name == held {
                    given.slots.of_current_types.extend(names.clone());
                }
                given.slots.of_all_types.extend(names);
            }
        }
        given
    }

    fn type_read(&self, name: &str) -> Option<SlotType<'_>> {
        if let Some(number) = modulators::slot_read(name) {
            let held = self.slot_types.get(number.checked_sub(1)?)?;
            let slot = named(synths::MSG_LFO_LABEL, &[(fill::NUMBER, number.into())]);
            return Some(SlotType {
                slot,
                kind: held.as_str(),
            });
        }
        let (part, held) = self.envelope_types.iter().find(|(part, _)| *part == name)?;
        Some(SlotType {
            slot: named_in(labels::MSG_MATRIX_SOURCE_NAMES, part),
            kind: (*held)?,
        })
    }

    pub(super) fn picker_names(&self, choices: &[&str], shown: &[String]) -> Vec<String> {
        choices
            .iter()
            .zip(shown)
            .map(|(choice, name)| self.picker_name(choice, name))
            .collect()
    }

    fn picker_name(&self, choice: &str, shown: &str) -> String {
        let Some(read) = self.type_read(choice) else {
            return shown.to_string();
        };
        let Some(rest) = shown.strip_prefix(&read.slot) else {
            return shown.to_string();
        };
        let mut name = named(
            synths::MSG_MATRIX_CHOICE_WITH_TYPE,
            &[
                (fill::NAME, read.slot.as_str().into()),
                (fill::KIND, read.kind.into()),
            ],
        );
        name.push_str(rest);
        name
    }
}

struct SlotType<'a> {
    slot: String,
    kind: &'a str,
}

fn slot_types(sound: &Sound) -> Vec<String> {
    (1..=LFO_COUNT as usize)
        .map(|number| slot_type(sound, number))
        .collect()
}

fn slot_type(sound: &Sound, number: usize) -> String {
    let held = text(&sound.lfo_setting(number, spec::TYPE));
    let part = modulators::REGISTRY.iter().find(|part| part.name == held);
    part.map_or(held.clone(), |part| part.shown_name.to_string())
}

fn envelope_types(sound: &Sound) -> Vec<(&'static str, Option<&'static str>)> {
    ENVELOPE_PARTS
        .iter()
        .map(|part| (*part, envelope_type(sound, part)))
        .collect()
}

fn envelope_type(sound: &Sound, part: &str) -> Option<&'static str> {
    let held = sound.part_type(part);
    let entry = envelopes::REGISTRY
        .iter()
        .find(|entry| entry.name == held)?;
    entry.part.map(|part| part.shown_name)
}

fn every_static(offers: llamatron_backend::parts::Offers) -> Vec<&'static str> {
    offers
        .sources
        .iter()
        .chain(offers.destinations)
        .copied()
        .collect()
}

fn every_name(offers: llamatron_backend::parts::Offers) -> Vec<String> {
    every_static(offers)
        .into_iter()
        .map(str::to_string)
        .collect()
}
