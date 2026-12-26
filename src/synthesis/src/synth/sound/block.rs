// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An effect block of a sound or a mixer as an object: the effect it holds, offered by name, and whether it is
//! bypassed, each declared once; and the settings of its effect, held as its data writes them for the effect's own
//! object to read.

use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_core::editing::allowed::LabeledChoice;
use llamatron_core::editing::block::TabBlock;
use llamatron_core::editing::described::{HasLayout, HasSettings, ObjectLayout, ObjectSetting};
use llamatron_core::editing::kinds::flag::FlagKind;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::setting::{Setting, SettingId};
use llamatron_core::editing::settings::Settings;
use llamatron_core::editing::value_error::ValueError;
use llamatron_strings::synths;

use super::list_item::SoundListItem;
use super::part_types::{named_choices, sorted_by_name};
use super::SynthSound;
use crate::constants::spec;
use crate::effects::{self, text::MSG_EFFECT_BLOCK_LABEL, EMPTY, REGISTRY};

/// The effect the block holds, by its word; the empty block's where it names none.
pub static EFFECT: Setting<TypedTextKind> =
    Setting::new(spec::EFFECT, MSG_EFFECT_BLOCK_LABEL, TypedTextKind)
        .short(synths::MSG_PART_TYPE_LABEL)
        .defaulting_to(EMPTY);
/// Whether the block is passed by, its effect silent.
pub static BYPASS: Setting<FlagKind> =
    Setting::new(spec::BYPASS, synths::MSG_BYPASS_LABEL, FlagKind);

/// One effect block: its Effect and Bypass, and its effect's settings, in the order its data wrote them.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectBlock {
    settings: Settings,
}

impl EffectBlock {
    /// The words a block's data may hold: its own settings', then every effect's settings', listed once, since a page
    /// reads its blocks for every field it draws.
    fn words() -> &'static [&'static str] {
        static WORDS: OnceLock<Vec<&'static str>> = OnceLock::new();
        WORDS.get_or_init(|| {
            let mut words = <EffectBlock as HasLayout>::names();
            words.extend(REGISTRY.iter().flat_map(|entry| (entry.editor.names)()));
            words
        })
    }

    /// The block as a tab shows it: headed by its number, its effect's Type at its head, the chosen effect's columns,
    /// its Bypass at its foot.
    pub fn block() -> TabBlock {
        TabBlock::new(MSG_EFFECT_BLOCK_LABEL, vec![EFFECT.id()], vec![BYPASS.id()])
    }

    /// The block with its effect's settings replaced by those of an effect's data: its own Effect and Bypass first, as
    /// it holds them, then every setting of the data but its type.
    pub fn with_effect_settings(&self, effect: &Data) -> EffectBlock {
        let mut block = EffectBlock::of_item(&Data::Null);
        block.put(&EFFECT, self.own(&EFFECT));
        block.put(&BYPASS, self.own(&BYPASS));
        let effects = Settings::read(effect, EffectBlock::words().iter().copied());
        EffectBlock { settings: block.settings.followed_by(effects) }
    }

    /// Choose the block's effect: a newly chosen one starts at the Mix it declares (4342 A), and the effect chosen
    /// again plays on at the Mix it had; every other setting of the block stays.
    fn set_effect(&mut self, effect: Option<String>) -> Result<(), ValueError> {
        let is_new = effect.as_deref().unwrap_or(EMPTY) != self.get(&EFFECT);
        self.set(&EFFECT, effect)?;
        let mix = effects::entry(&self.get(&EFFECT)).and_then(|entry| entry.mix);
        if let Some(mix) = mix.filter(|_| is_new) {
            self.unset(mix);
        }
        Ok(())
    }
}

impl SoundListItem for EffectBlock {
    type Context = ();

    const LIST: &'static str = spec::EFFECTS;

    /// The block an item holds, with every setting of any effect it holds.
    fn of_item(item: &Data) -> EffectBlock {
        EffectBlock { settings: Settings::read(item, EffectBlock::words().iter().copied()) }
    }

    fn row(setting: SettingId) -> Option<ObjectSetting<EffectBlock, ()>> {
        <EffectBlock as HasLayout>::layout().into_setting(setting)
    }

    fn context(_sound: &SynthSound) {}
}

/// The effects a block offers, by name, the empty block first.
fn effects_offered(_block: &EffectBlock, _around: &()) -> Vec<LabeledChoice> {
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
            ObjectSetting::through(&EFFECT, EffectBlock::set_effect).offering(effects_offered),
            ObjectSetting::of(&BYPASS),
        ])
    }
}
