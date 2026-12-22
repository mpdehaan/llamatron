// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Where a Mod Matrix route stands: what the parts of the sound holding it offer the matrix, and the types its
//! Modulators slots and envelopes hold, which its pickers name; and so the sources and destinations a route offers, each
//! by name, a slot's or an envelope's after its type on the picker.

use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{fill, named, synths};

use super::offered::{destination_names, source_names, OfferTable};
use super::settings::MatrixRoute;
use super::{control_named, control_word, DEFAULT_CONTROL, DESTINATION, SOURCE, SOURCES_ONLY, VIA};
use crate::constants::spec;
use crate::registry;
use crate::synth::sound::modulator_slot::{ModulatorSlot, MODULATOR};
use crate::synth::sound::{order_by_name, SynthSound, ENVELOPE_PARTS};
use crate::synth::{envelopes, modulators};

/// Where a route stands in its sound.
pub struct RouteContext {
    /// What the sound's parts offer a route, as their settings stand.
    offers: OfferTable,
    /// Each Modulators slot's type, by its name.
    slot_types: Vec<String>,
    /// Each envelope's type, by its name, where it has one.
    envelope_types: Vec<(&'static str, Option<&'static str>)>,
}

/// A slot or an envelope a matrix name reads, and the name of the type it holds.
struct SlotType<'a> {
    slot: String,
    kind: &'a str,
}

impl RouteContext {
    /// Where a route of a sound stands.
    pub(crate) fn of(sound: &SynthSound) -> RouteContext {
        let slot_type = |number| {
            let held = sound.list_item::<ModulatorSlot>(number).get(&MODULATOR);
            let shown = registry::part(modulators::REGISTRY, &held).map(|part| part.shown_name);
            shown.map_or(held, str::to_string)
        };
        let envelope_type = |part: &'static str| (part, envelope_type(sound, part));
        RouteContext {
            offers: sound.offers_as_set(),
            slot_types: (1..=modulators::LFO_COUNT).map(slot_type).collect(),
            envelope_types: ENVELOPE_PARTS.into_iter().map(envelope_type).collect(),
        }
    }

    /// The sources a route offers where it holds one (none, the one it holds and those the sound's parts offer), but
    /// those it may not read there, and a MIDI CC (the one it reads, else the CC it starts on), by name.
    fn sources(&self, current: &str, unread: &[&str]) -> Vec<LabeledChoice> {
        let offered = |(word, _): &&(&str, &str)| {
            let is_offered = [spec::NONE, current].contains(word) || self.offers.has_source(word);
            is_offered && !unread.contains(word)
        };
        let listed = source_names().iter().filter(offered);
        let mut choices: Vec<LabeledChoice> =
            listed.map(|(word, name)| self.choice(word, name)).collect();
        let control = match control_named(current) {
            Some(_) => current.to_string(),
            None => control_word(DEFAULT_CONTROL),
        };
        choices.push(LabeledChoice::word(&control, synths::MSG_MIDI_CC_CHOICE.to_string()));
        by_name(choices)
    }

    /// A choice by its name, its picker naming the type of the slot or envelope it reads.
    fn choice(&self, word: &str, name: &str) -> LabeledChoice {
        LabeledChoice::word(word, self.picker_name(word, name)).with_short(name.to_string())
    }

    /// The slot or envelope a matrix name reads, and its type's name, where it reads one that holds a type.
    fn type_read(&self, name: &str) -> Option<SlotType<'_>> {
        if let Some(number) = modulators::slot_read(name) {
            let held = self.slot_types.get(number.checked_sub(1)?)?;
            let slot = named(synths::MSG_LFO_LABEL, &[(fill::NUMBER, number.into())]);
            return Some(SlotType { slot, kind: held.as_str() });
        }
        let (part, held) = self.envelope_types.iter().find(|(part, _)| *part == name)?;
        let slot = lookup(source_names(), part)?.to_string();
        Some(SlotType { slot, kind: (*held)? })
    }

    /// A name as the picker shows it: after its slot's or envelope's name, the type that holds.
    fn picker_name(&self, word: &str, shown: &str) -> String {
        let Some(read) = self.type_read(word) else {
            return shown.to_string();
        };
        let Some(rest) = shown.strip_prefix(&read.slot) else {
            return shown.to_string();
        };
        let fills = [(fill::NAME, read.slot.as_str().into()), (fill::KIND, read.kind.into())];
        named(synths::MSG_MATRIX_CHOICE_WITH_TYPE, &fills) + rest
    }
}

/// The sources a route's Source offers.
pub(super) fn sources(route: &MatrixRoute, around: &RouteContext) -> Vec<LabeledChoice> {
    around.sources(&route.get(&SOURCE), &[])
}

/// The sources a route's Via offers: every source but those only a Source reads.
pub(super) fn vias(route: &MatrixRoute, around: &RouteContext) -> Vec<LabeledChoice> {
    around.sources(&route.get(&VIA), &SOURCES_ONLY)
}

/// The destinations a route offers, by name: none, the one it holds and those the sound's parts offer, but any
/// named as the one it holds is, so that no name stands twice.
pub(super) fn destinations(route: &MatrixRoute, around: &RouteContext) -> Vec<LabeledChoice> {
    let current = route.get(&DESTINATION);
    let held = lookup(destination_names(), &current);
    let offered = |(word, name): &&(&str, &str)| {
        let is_listed = around.offers.has_destination(word) && Some(name) != held;
        [spec::NONE, current].contains(word) || is_listed
    };
    let listed = destination_names().iter().filter(offered);
    by_name(listed.map(|(word, name)| around.choice(word, name)).collect())
}

/// Choices in the order of the names a picker shows.
fn by_name(mut choices: Vec<LabeledChoice>) -> Vec<LabeledChoice> {
    choices.sort_by_key(|choice| order_by_name(&choice.label));
    choices
}

/// The name of the type of an envelope a sound holds, where it holds one that has a name.
fn envelope_type(sound: &SynthSound, part: &str) -> Option<&'static str> {
    let held = sound.part_type(part);
    let entry = envelopes::REGISTRY.iter().find(|entry| entry.name == held)?;
    entry.part.map(|part| part.shown_name)
}

#[cfg(test)]
mod tests {
    use llamatron_core::data::Data;

    use super::*;

    /// A sound whose oscillators are Speech in a Mode.
    fn speech_in(mode: &str) -> SynthSound {
        let part = Data::map_of(vec![
            (spec::TYPE, Data::text(spec::SPEECH)),
            (spec::MODE, Data::text(mode)),
        ]);
        SynthSound::from_data(&Data::map_of(vec![(spec::OSCILLATORS, part)]))
    }

    /// A route offers Speech's Buzz and Clock to move only with Toy chosen, and its Width only with the Computer,
    /// each Mode's own gauges; Size, offered by both, stands in both.
    #[test]
    fn speech_offers_each_modes_own_gauges_only_in_that_mode() {
        let offered_in = |mode| RouteContext::of(&speech_in(mode)).offers;
        let (toy, computer) = (offered_in(spec::TOY), offered_in(spec::COMPUTER));
        for toys_own in [spec::BUZZ, spec::CLOCK] {
            assert!(toy.has_destination(toys_own), "Toy offers {toys_own}");
            assert!(!computer.has_destination(toys_own), "the Computer offers no {toys_own}");
        }
        assert!(computer.has_destination(spec::WIDTH), "the Computer offers Width");
        assert!(!toy.has_destination(spec::WIDTH), "Toy offers no Width");
        assert!(toy.has_destination(spec::SIZE) && computer.has_destination(spec::SIZE));
    }
}
