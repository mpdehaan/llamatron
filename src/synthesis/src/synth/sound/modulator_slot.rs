// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A Modulators slot of a sound as an object: the type of modulator it holds, offered by name, an LFO where it names
//! none; and the settings of its modulator, held as its data writes them for the modulator's own object to read.

use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::block::TabBlock;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::{labels, synths};

use super::list_item::SoundListItem;
use super::part_types::{named_choices, sorted_by_name};
use super::SynthSound;
use crate::constants::spec;
use crate::synth::modulators::{self, lfo};

/// The type of modulator the slot holds, by its word; an LFO where it names none.
pub static MODULATOR: Setting<TypedTextKind> =
    Setting::new(spec::TYPE, synths::MSG_LFO_TYPE_LABEL, TypedTextKind)
        .short(labels::MSG_LFO_TYPE_SHOWN_LABEL)
        .defaulting_to(lfo::LFO.name);

/// One Modulators slot: its type, and its modulator's settings, in the order its data wrote them.
#[derive(Clone, Debug, PartialEq)]
pub struct ModulatorSlot {
    settings: Settings,
}

impl ModulatorSlot {
    /// The slot as a tab shows it: headed by its number, its type at its head, the chosen modulator's columns.
    pub fn block() -> TabBlock {
        TabBlock::new(vec![MODULATOR.id()], Vec::new()).headed(synths::MSG_LFO_LABEL)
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
        ObjectLayout::filed(vec![ObjectSetting::of(&MODULATOR).offering(modulators_offered)])
    }
}
