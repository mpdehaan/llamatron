// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An effect block of a sound or a mixer as an object: the effect it holds, offered by name, and whether it is
//! bypassed, each declared once; and the settings of its effect, held as its data writes them for the effect's own
//! object to read.

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::ShownChoice;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::row::SettingRow;
use llamatron_core::editing::setting_declaration::{SettingDeclaration, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_strings::synths;

use super::part_types::{named_choices, sorted_by_name};
use crate::constants::spec;
use crate::effects::{self, text::MSG_EFFECT_BLOCK_LABEL, EMPTY, REGISTRY};

/// The effect the block holds, by its word; the empty block's where it names none.
pub static EFFECT: SettingDeclaration<TypedTextKind> =
    SettingDeclaration::new(spec::EFFECT, MSG_EFFECT_BLOCK_LABEL, TypedTextKind)
        .defaulting_to(EMPTY);
/// Whether the block is passed by, its effect silent.
pub static BYPASS: SettingDeclaration<FlagKind> =
    SettingDeclaration::new(spec::BYPASS, synths::MSG_BYPASS_LABEL, FlagKind);

/// One effect block: its Effect and Bypass, and its effect's settings, in the order its data wrote them.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectBlock {
    settings: Settings,
}

impl EffectBlock {
    /// The block some data holds, with every setting of any effect it holds.
    pub fn from_data(data: &Data) -> EffectBlock {
        EffectBlock { settings: Settings::read(data, EffectBlock::words().into_iter()) }
    }

    /// The words a block's data may hold: its own settings', then every effect's settings'.
    fn words() -> Vec<&'static str> {
        let mut words = <EffectBlock as HasLayout>::names();
        words.extend(REGISTRY.iter().flat_map(|entry| (entry.names)()));
        words
    }

    /// The block as its data writes it, in the order it was written.
    pub fn to_data(&self) -> Data {
        self.settings.to_data()
    }

    /// The block with its effect's settings replaced by those of an effect's data: its own Effect and Bypass first, as
    /// it holds them, then every setting of the data but its type.
    pub fn with_effect_settings(&self, effect: &Data) -> EffectBlock {
        let held = |name: &'static str| Some((name, self.settings.held(name)?.clone()));
        let mut pairs: Vec<(&str, Data)> =
            [EFFECT.name(), BYPASS.name()].into_iter().filter_map(held).collect();
        let named = effect.as_map().unwrap_or_default().iter().filter_map(|(name, value)| {
            let name = name.as_str()?;
            (name != spec::TYPE).then(|| (name, value.clone()))
        });
        pairs.extend(named);
        EffectBlock::from_data(&Data::map_of(pairs))
    }

    /// The row of its Effect or its Bypass, for its page.
    pub fn row(setting: SettingId) -> Option<SettingRow<EffectBlock, ()>> {
        <EffectBlock as HasLayout>::layout().row(setting)
    }
}

/// The effects a block offers, by name, the empty block first.
fn effects_offered(_block: &EffectBlock, _around: &()) -> Vec<ShownChoice> {
    named_choices(sorted_by_name(effects::offered()))
}

impl HasSettings for EffectBlock {
    fn settings(&self) -> &Settings {
        &self.settings
    }

    fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }
}

impl HasLayout for EffectBlock {
    fn of(settings: Settings) -> EffectBlock {
        EffectBlock { settings }
    }

    fn layout() -> ObjectLayout<EffectBlock> {
        ObjectLayout::filed(vec![
            ObjectSetting::of(&EFFECT).offering(effects_offered),
            ObjectSetting::of(&BYPASS),
        ])
    }
}
