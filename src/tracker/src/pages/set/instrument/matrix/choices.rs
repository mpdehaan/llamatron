// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What an instrument's parts offer its Mod Matrix: the sources and destinations the types it holds give.

use llamatron_backend::parts::synth::{envelopes, modulators, oscillators};
use llamatron_model::schema::tables::limits::LFO_COUNT;
use llamatron_names::{fill, spec};
use llamatron_strings::{labels, named, synths};

use crate::document::settings::named_in;
use crate::pages::set::instrument::values::text;
use crate::playback::instrument_sound::{Sound, ENVELOPE_PARTS};

/// What one kind of part gives the Mod Matrix: every name some type of it gives, and of those the ones the types the
/// instrument holds give.
#[derive(Default)]
pub(in crate::pages::set::instrument) struct PartNames {
    by_any: Vec<String>,
    by_held: Vec<String>,
}

impl PartNames {
    /// Whether the matrix offers a name: one no type gives always, one a type gives where a type the instrument holds
    /// gives it.
    pub(in crate::pages::set::instrument) fn allows(&self, name: &str) -> bool {
        let named = |names: &[String]| names.iter().any(|given| given == name);
        !named(&self.by_any) || named(&self.by_held)
    }
}

/// What the Mod Matrix offers by what the instrument's parts hold: the oscillators' and the Modulators slots' names,
/// each kind apart; and the shown name of the type each Modulators slot holds, by its number from 1, and each
/// envelope, by its part, none for an envelope that is off.
pub(in crate::pages::set::instrument) struct MatrixChoices {
    pub(in crate::pages::set::instrument) oscillators: PartNames,
    pub(in crate::pages::set::instrument) slots: PartNames,
    slot_types: Vec<String>,
    envelope_types: Vec<(&'static str, Option<&'static str>)>,
}

impl MatrixChoices {
    /// What an instrument's sound gives the matrix: its oscillators' type's names, and each slot's type's after the
    /// slot's own name.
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
                given.oscillators.by_held.extend(names.clone());
            }
            given.oscillators.by_any.extend(names);
        }
        for number in 1..=LFO_COUNT as usize {
            let held = text(&sound.lfo_setting(number, spec::TYPE));
            for part in modulators::REGISTRY {
                let names = modulators::in_slot(&every_static(part.offers), number);
                if part.name == held {
                    given.slots.by_held.extend(names.clone());
                }
                given.slots.by_any.extend(names);
            }
        }
        given
    }

    /// The shown name of the type the part a Mod Matrix name reads holds, a Modulators slot or an envelope: "Snail" for
    /// `lfo1` where slot 1 holds a Snail; None for a name of no such part or an envelope that is off.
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

    /// A picker's names for some Mod Matrix choices: each as the cell shows it, the Modulators slot or envelope it
    /// reads named with the type it holds, "Mod 1 (Snail) / Slow X", so that the list tells the slots apart.
    pub(super) fn picker_names(&self, choices: &[&str], shown: &[String]) -> Vec<String> {
        choices
            .iter()
            .zip(shown)
            .map(|(choice, name)| self.picker_name(choice, name))
            .collect()
    }

    /// One choice's name in a picker: as the cell shows it, its first part, the slot it reads, followed by the type the
    /// slot holds, and the rest after: "Mod 1 (Snail) / Slow X".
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

/// The part a Mod Matrix name reads, by the name the matrix gives it, "Mod 1" or "Env 1", and the shown name of the
/// type it holds.
struct SlotType<'a> {
    slot: String,
    kind: &'a str,
}

/// The shown name of the type each Modulators slot holds, slot 1 first.
fn slot_types(sound: &Sound) -> Vec<String> {
    (1..=LFO_COUNT as usize)
        .map(|number| slot_type(sound, number))
        .collect()
}

/// The shown name of the type a Modulators slot holds, by its number from 1.
fn slot_type(sound: &Sound, number: usize) -> String {
    let held = text(&sound.lfo_setting(number, spec::TYPE));
    let part = modulators::REGISTRY.iter().find(|part| part.name == held);
    part.map_or(held.clone(), |part| part.shown_name.to_string())
}

/// The shown name of the type each envelope holds, by its part; None for one that is off, which holds no part.
fn envelope_types(sound: &Sound) -> Vec<(&'static str, Option<&'static str>)> {
    ENVELOPE_PARTS
        .iter()
        .map(|part| (*part, envelope_type(sound, part)))
        .collect()
}

/// The shown name of the type an envelope holds, by its part; None where it is off.
fn envelope_type(sound: &Sound, part: &str) -> Option<&'static str> {
    let held = sound.part_type(part);
    let entry = envelopes::REGISTRY
        .iter()
        .find(|entry| entry.name == held)?;
    entry.part.map(|part| part.shown_name)
}

/// Every name a type's offers hold, its sources' and its destinations'.
fn every_static(offers: llamatron_backend::parts::Offers) -> Vec<&'static str> {
    offers
        .sources
        .iter()
        .chain(offers.destinations)
        .copied()
        .collect()
}

/// Every name a type's offers hold, as names.
fn every_name(offers: llamatron_backend::parts::Offers) -> Vec<String> {
    every_static(offers)
        .into_iter()
        .map(str::to_string)
        .collect()
}
