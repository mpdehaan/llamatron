// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every registered component as the tests of its pictures, and the command that times them, try it: at its starting
//! settings, and with any one of its settings at each of the values that it takes.

use llamatron_core::data::Data;
use llamatron_core::editing::control::ControlKind;
use llamatron_core::editing::edited::{RowIndex, SavedObject as _, SavedObjectAccess};
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::SettingId;

use super::block::EFFECT;
use super::drawn_part::DrawnPart;
use super::{components, SynthSound};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::registry::Registered;
use crate::synth::oscillators::kit::{Kit, KitVoiceSettings};

/// The slots that a component of each kind has a place in, one of the three envelopes standing for all.
const SLOTS: [&str; 6] =
    [spec::OSCILLATORS, SoundWords::FILTER, spec::ENV1, spec::AMP, spec::LFOS, spec::EFFECTS];

/// The list that a setting edited on a page of its own, such as an arpeggio, is tried at.
const TRIED_LIST: [i64; 3] = [0, 4, 7];

/// A registered component, or a voice of a kit, which is no component of its own.
pub struct TriedComponent {
    pub slot: &'static str,
    pub name: &'static str,
    editor: Option<SavedObjectAccess>,
    starting: Data,
}

/// A setting of a component, by its row, with the values that it is tried at.
pub struct TriedSetting {
    pub setting: SettingId,
    pub values: Vec<PlainValue>,
    row: RowIndex,
}

impl TriedComponent {
    /// Every component of every registry that a sound's slots choose from, and a voice of a kit.
    pub fn every() -> Vec<TriedComponent> {
        let of_slot = |slot: &'static str| {
            let is_drawn = |component: &&dyn Registered| component.picture_plan().is_some();
            components(slot).filter(is_drawn).map(move |component| TriedComponent {
                slot,
                name: component.name(),
                editor: component.editor(),
                starting: starting_part(slot, component.name()),
            })
        };
        let voices = Kit::of(&Data::Null).voices_data();
        let voice = voices.as_list().and_then(<[Data]>::first);
        let voice = voice.map(|voice| KitVoiceSettings::from_data(voice).to_data());
        let kit_voice = TriedComponent {
            slot: spec::KIT_VOICES,
            name: spec::KIT_VOICES,
            editor: Some(SavedObjectAccess::of::<KitVoiceSettings>()),
            starting: voice.unwrap_or(Data::Null),
        };
        SLOTS.into_iter().flat_map(of_slot).chain([kit_voice]).collect()
    }

    /// Its data at its starting settings.
    pub fn starting(&self) -> &Data {
        &self.starting
    }

    /// It with some data of its own, as it is drawn.
    pub fn drawn(&self, part: Data) -> Option<DrawnPart> {
        match self.slot {
            spec::KIT_VOICES => Some(DrawnPart::from_kit_voice(&part)),
            slot => DrawnPart::from_data(slot, part),
        }
    }

    /// Each setting of more than one value that its page shows for some data of its own, with both ends of its range
    /// and its middle, each of its choices, or both sides of its switch.
    pub fn settings(&self, part: &Data) -> Vec<TriedSetting> {
        let columns = self.editor.map(|editor| (editor.columns)(part, &Data::Null));
        let rows = columns.into_iter().flatten().flat_map(|column| column.rows);
        let tried = rows.map(|row| TriedSetting {
            setting: row.id,
            values: values_of(&row.facts),
            row: row.key,
        });
        tried.filter(|tried| tried.values.len() > 1).collect()
    }

    /// Some data of its own with a setting at a value; none for a value that the setting refuses.
    pub fn stored(&self, part: &Data, tried: &TriedSetting, value: &PlainValue) -> Option<Data> {
        let stored = (self.editor?.store)(part, &Data::Null, tried.row, value).ok()?;
        let mut typed = stored;
        if self.slot == spec::EFFECTS {
            // An effect's block names it under a word of the block's own, in place of the effect's.
            typed.remove(spec::TYPE);
        }
        if self.slot != spec::KIT_VOICES {
            typed.set(type_word(self.slot), Data::text(self.name));
        }
        Some(typed)
    }
}

/// The word that a slot's data names its component under.
fn type_word(slot: &str) -> &'static str {
    if slot == spec::EFFECTS {
        EFFECT.name()
    } else {
        spec::TYPE
    }
}

/// A slot's data that names a component, a type of oscillators as the sound of that type starts it.
fn starting_part(slot: &'static str, name: &'static str) -> Data {
    let named = Data::map_of(vec![(type_word(slot), Data::text(name))]);
    if slot != spec::OSCILLATORS {
        return named;
    }
    SynthSound::from_data(&Data::map_of(vec![(slot, named)])).starting_part(slot, name)
}

/// The values that a row's setting is tried at.
fn values_of(row: &ResolvedRow) -> Vec<PlainValue> {
    if row.control == ControlKind::OwnEditor {
        let chord = TRIED_LIST.map(|place| place.to_string()).to_vec();
        return vec![PlainValue::Nothing, PlainValue::Names(chord)];
    }
    if let Some(choices) = &row.choices {
        return choices.iter().map(|choice| choice.value.clone()).collect();
    }
    match (row.range, &row.effective) {
        (Some((low, high)), _) => [low, high, (low + high) / 2].map(PlainValue::Whole).to_vec(),
        (None, PlainValue::Flag(_)) => vec![PlainValue::Flag(false), PlainValue::Flag(true)],
        _ => Vec::new(),
    }
}
