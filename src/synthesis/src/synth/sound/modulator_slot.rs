// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Modulators slot of a sound as an object: the type of its modulator, offered by name, none where the slot is empty
//! and an LFO where it has settings and names no type; and the settings of its modulator, stored as its data writes them
//! for the modulator's own object to read.

use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::block::TabBlock;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value::ValueAccess;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::{labels, synths};

use super::list_item::SoundListItem;
use super::part_types::{named_choices, sorted_by_name};
use super::{is_left_out, SynthSound};
use crate::constants::spec;
use crate::synth::modulators;

/// The type of modulator the slot has, by its word; none where the slot is empty.
pub static MODULATOR: Setting<TypedTextKind> =
    Setting::new(spec::TYPE, synths::MSG_LFO_TYPE_LABEL, TypedTextKind)
        .short(labels::MSG_LFO_TYPE_SHOWN_LABEL)
        .defaulting_to(modulators::OFF);

/// One Modulators slot: its type, and its modulator's settings, in the order its data wrote them.
#[derive(Clone, Debug, PartialEq)]
pub struct ModulatorSlot {
    settings: Settings,
}

impl ModulatorSlot {
    /// The slot as a tab shows it: headed by its number, its modulator chosen by its type, the chosen modulator's columns.
    pub fn block() -> TabBlock {
        TabBlock::new(synths::MSG_LFO_LABEL, MODULATOR.id(), Vec::new())
    }

    /// The type of its modulator, by its word.
    pub fn kind(&self) -> String {
        modulators::slot_type(&self.settings.to_data())
    }

    /// Whether it has no settings at all.
    fn is_empty(&self) -> bool {
        is_left_out(&self.settings.to_data())
    }

    /// The words a slot's data may hold: its type's, then every modulator's settings', listed once, since a page reads
    /// its slots for every field it draws.
    fn words() -> &'static [&'static str] {
        static WORDS: OnceLock<Vec<&'static str>> = OnceLock::new();
        WORDS.get_or_init(|| {
            let mut words = <ModulatorSlot as HasLayout>::names();
            let modulators = modulators::offered().into_iter().map(|(name, _)| name);
            let editors = modulators.filter_map(|name| super::editor(spec::LFOS, name));
            words.extend(editors.flat_map(|editor| (editor.names)()));
            words
        })
    }
}

/// The modulators a slot offers, by name.
fn modulators_offered(_slot: &ModulatorSlot, _around: &()) -> Vec<LabeledChoice> {
    named_choices(sorted_by_name(modulators::offered()))
}

/// The slot's type read from it, and chosen through it: given nothing, the slot is emptied, its modulator's settings
/// with it.
fn type_access() -> ValueAccess<ModulatorSlot> {
    let own = |slot: &ModulatorSlot| match slot.is_empty() {
        true => PlainValue::Nothing,
        false => PlainValue::Text(slot.kind()),
    };
    let store = |slot: &mut ModulatorSlot, plain: &PlainValue| match plain {
        PlainValue::Text(kind) => slot.set(&MODULATOR, Some(kind.clone())),
        PlainValue::Nothing => {
            slot.settings = Settings::default();
            Ok(())
        }
        _ => Err(ValueError::wrong_kind()),
    };
    ValueAccess::plain(own, store, |slot| PlainValue::Text(slot.kind()))
}

/// The type an empty slot has: none. A slot with a modulator gives no value, so that every type chosen for it is stored,
/// none too, by which a person takes it out of the Mod Matrix.
fn type_left_out(slot: &ModulatorSlot, _around: &()) -> PlainValue {
    match slot.is_empty() {
        true => PlainValue::Text(MODULATOR.default_value()),
        false => PlainValue::Nothing,
    }
}

impl SoundListItem for ModulatorSlot {
    type Context = ();

    const LIST: &'static str = spec::LFOS;

    fn of_item(item: &Data) -> ModulatorSlot {
        ModulatorSlot { settings: Settings::read(item, ModulatorSlot::words().iter().copied()) }
    }

    fn row(setting: SettingId) -> Option<ObjectSetting<ModulatorSlot, ()>> {
        <ModulatorSlot as HasLayout>::layout().into_setting(setting)
    }

    fn context(_sound: &SynthSound) {}
}

impl HasSettings for ModulatorSlot {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for ModulatorSlot {
    fn of(settings: Settings) -> ModulatorSlot {
        ModulatorSlot { settings }
    }

    fn layout() -> ObjectLayout<ModulatorSlot> {
        ObjectLayout::filed(vec![ObjectSetting::with_access(&MODULATOR, type_access)
            .offering(modulators_offered)
            .defaulting_by(type_left_out)])
    }
}
