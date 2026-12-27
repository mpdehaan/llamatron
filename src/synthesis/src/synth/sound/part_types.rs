// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The type of each part of a sound's voice, as its page chooses it: one row a part, offering the types its kind's
//! registry holds, by name, the oscillators only those its track takes.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::described::ObjectSetting;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::synths;

use super::{SoundContext, SynthSound, VOICE_PARTS};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::synth::oscillators::Suitability;
use crate::synth::{amp, envelopes, filters, oscillators};

/// The first letter of a choice that is not a name, such as (none), which stands before the names.
pub const NOT_A_NAME: char = '(';

/// A part's type, one row for each part of the voice.
static PART_TYPE: Setting<TypedTextKind> =
    Setting::new(spec::TYPE, synths::MSG_PART_TYPE_LABEL, TypedTextKind);

/// The type a kind of part, such as an envelope, names in its data, read through the part's Type: the type it plays
/// where it names none.
pub(crate) struct PartType {
    left_out: &'static str,
}

impl PartType {
    pub(crate) const fn playing(left_out: &'static str) -> PartType {
        PartType { left_out }
    }

    /// The type a part's data names, else the one the kind plays where it names none.
    pub(crate) fn value_in(&self, part: &Data) -> String {
        PART_TYPE.held_in(part).unwrap_or_else(|| self.left_out.to_string())
    }
}

/// The types a part of a voice offers behind oscillators of a range, each its name and its name on the picker, from its
/// kind's registry: Env 1, which opens a synth's Amp and so ends its notes, is off only behind a drum's, whose hits
/// sound their own envelope.
pub fn offered_types(part: &str, range: Suitability) -> Vec<(&'static str, &'static str)> {
    match part {
        spec::OSCILLATORS => oscillators::offered(),
        spec::AMP => amp::offered(),
        SoundWords::FILTER => filters::offered(),
        spec::ENV1 if !range.is_drum() => {
            envelopes::offered().into_iter().filter(|(name, _)| *name != envelopes::OFF).collect()
        }
        spec::ENV1 | spec::ENV2 | spec::ENV3 => envelopes::offered(),
        _ => Vec::new(),
    }
}

/// The types a part of a sound offers, behind its own oscillators, by name.
pub(super) fn offered_in(sound: &SynthSound, part: &str) -> Vec<(&'static str, String)> {
    let range = oscillators::range(&sound.part_type(spec::OSCILLATORS));
    sorted_by_name(offered_types(part, range))
}

/// Types in the order of their names, after any that is not a name, such as (none).
pub fn sorted_by_name(types: Vec<(&'static str, &str)>) -> Vec<(&'static str, String)> {
    let mut sorted: Vec<(&'static str, String)> =
        types.into_iter().map(|(kind, name)| (kind, name.to_string())).collect();
    sorted.sort_by_cached_key(|(_, name)| order_by_name(name));
    sorted
}

/// Where a name stands on a picker: after any that is not a name, such as (none), by its letters ignoring case.
pub(crate) fn order_by_name(name: &str) -> (bool, String) {
    (!name.starts_with(NOT_A_NAME), name.to_lowercase())
}

/// The types the part in a place of the voice offers where the sound stands, by name: the oscillators only those its
/// track takes, and the type it has.
fn types_offered<const PLACE: usize>(
    sound: &SynthSound,
    around: &SoundContext,
) -> Vec<LabeledChoice> {
    let part = VOICE_PARTS[PLACE];
    let current = sound.part_type(part);
    let mut types = offered_in(sound, part);
    if part == spec::OSCILLATORS {
        types.retain(|(kind, _)| *kind == current || around.takes(kind));
    }
    named_choices(types)
}

/// Types offered as choices, each by its word, shown by its name.
pub(super) fn named_choices(types: Vec<(&'static str, String)>) -> Vec<LabeledChoice> {
    types.into_iter().map(|(kind, shown)| LabeledChoice::word(kind, shown)).collect()
}

/// Whether a part's picker offers a type, such as a synth's Env 1 every envelope but off.
pub(super) fn is_offered(sound: &SynthSound, part: &str, kind: &str) -> bool {
    offered_in(sound, part).iter().any(|(each, _)| *each == kind)
}

/// A part's type, as a plain value: nothing where the part names none its picker offers.
fn type_of(sound: &SynthSound, part: &str) -> PlainValue {
    let kind = sound.part_type(part);
    if !is_offered(sound, part, &kind) {
        return PlainValue::Nothing;
    }
    PlainValue::Text(kind)
}

/// A part's type read from the sound, and chosen through it: the part starts again on a type, or, given nothing, on the
/// type its engine starts it on.
fn type_access(part: &'static str) -> ValueAccess<SynthSound> {
    let store = move |sound: &mut SynthSound, plain: &PlainValue| {
        match plain {
            PlainValue::Text(kind) => sound.set_part_type(part, kind),
            PlainValue::Nothing => sound.start_part_again(part),
            _ => return Err(ValueError::wrong_kind()),
        }
        Ok(())
    };
    ValueAccess::plain(
        move |sound| own_type_of(sound, part),
        store,
        move |sound| type_of(sound, part),
    )
}

/// A part's type as the sound's own: nothing where the part stands as it starts, which is what it plays left out.
fn own_type_of(sound: &SynthSound, part: &str) -> PlainValue {
    match sound.is_part_as_it_starts(part) {
        true => PlainValue::Nothing,
        false => type_of(sound, part),
    }
}

/// The setting of a part's type, by the part's word; None for a word that names no part of the voice.
pub fn part_type_setting(part: &str) -> Option<SettingId> {
    let place = VOICE_PARTS.iter().position(|each| *each == part)?;
    Some(PART_TYPE.id().at(place + 1))
}

/// The type the part in a place of the voice plays left out: the one its engine starts it on.
fn type_left_out<const PLACE: usize>(sound: &SynthSound, _: &SoundContext) -> PlainValue {
    PlainValue::Text(sound.starting_type(VOICE_PARTS[PLACE]))
}

/// The row of the type of the part in a place of the voice, numbered from 1 by the place.
fn type_entry<const PLACE: usize>() -> ObjectSetting<SynthSound, SoundContext> {
    ObjectSetting::with_access(&PART_TYPE, || type_access(VOICE_PARTS[PLACE]))
        .for_part(PLACE + 1)
        .offering(types_offered::<PLACE>)
        .defaulting_by(type_left_out::<PLACE>)
}

/// What makes the row of each part's type, in the order of the voice's parts.
type TypeEntry = fn() -> ObjectSetting<SynthSound, SoundContext>;
static TYPE_ENTRIES: [TypeEntry; VOICE_PARTS.len()] = [
    type_entry::<0>,
    type_entry::<1>,
    type_entry::<2>,
    type_entry::<3>,
    type_entry::<4>,
    type_entry::<5>,
];

/// The row of each part's type, in the order of the voice's parts.
pub(super) fn part_type_entries() -> Vec<ObjectSetting<SynthSound, SoundContext>> {
    TYPE_ENTRIES.iter().map(|entry| entry()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects;
    use crate::synth::modulators;

    /// Every picker that chooses a part (each part of the voice behind every range of oscillators, a Modulators slot's
    /// type and an effect block's effect) lists the one that is no part, such as an envelope that is off, first,
    /// written in parentheses, the others by name after it.
    #[test]
    fn every_part_picker_lists_the_part_that_is_none_first_in_parentheses() {
        let ranges = [
            Suitability::Any,
            Suitability::Bass,
            Suitability::Chords,
            Suitability::Drum,
            Suitability::Kit,
            Suitability::Speech,
        ];
        let parts =
            VOICE_PARTS.iter().flat_map(|part| ranges.map(|range| offered_types(part, range)));
        let lists = parts.chain([modulators::offered(), effects::offered()]);
        for types in lists.map(sorted_by_name) {
            let names: Vec<&str> = types.iter().map(|(_, name)| name.as_str()).collect();
            for (place, (kind, name)) in types.iter().enumerate() {
                let is_none = *kind == spec::NONE;
                let is_apart = name.starts_with(NOT_A_NAME);
                assert_eq!(is_none, is_apart, "{name} in {names:?}");
                assert!(!is_none || place == 0, "{name} stands first in {names:?}");
            }
        }
    }
}
