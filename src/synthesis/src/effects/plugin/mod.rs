// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Plugin (VST3): a VST3 plugin as an effect block, its sound shaped outside this crate by whatever plays the chain,
//! which the backend makes from the folder of the block the plugin's spans cross through; its block's Mix starts at
//! 100%, since most plugins blend their own sound.

mod dry_delay;
mod settings;
mod sound;

use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_core::editing::edited::SavedObjectAccess;
use llamatron_core::editing::kinds::text::TypedTextKind;
use llamatron_core::editing::kinds::whole::WholeKind;
use llamatron_core::editing::setting::Setting;
use llamatron_strings::labels;

pub use self::settings::PluginEffectSettings;
pub(crate) use self::sound::PluginEffect;
use crate::constants::spec;
use crate::effects::{mix, CompiledEffect, EffectEntry, EFFECT_BLOCKS};
use crate::pictures::PicturePlan;
use crate::{MatrixOffers, FULL_PERCENT};

/// The lowest id of a plugin effect.
const FIRST_ID: i64 = 1;

pub(crate) static MIX: Setting<WholeKind> = mix(FULL_PERCENT);
/// The id of the plugin effect, which no other effect block of its sound has and which moves with it to another slot,
/// so that its plugin's process is found by it wherever it is.
pub static PLUGIN_ID: Setting<WholeKind> = Setting::optional(
    spec::PLUGIN_ID,
    labels::MSG_PLUGIN_LABEL,
    WholeKind::between(FIRST_ID, EFFECT_BLOCKS as i64),
);
/// The folder of the block the plugin's spans cross through, which playback gives the sound it sends the backend for a
/// plugin that has loaded; none in the set.
pub static PLUGIN_BLOCK: Setting<TypedTextKind> =
    Setting::optional(spec::PLUGIN_BLOCK, labels::MSG_PLUGIN_LABEL, TypedTextKind);

pub(crate) const ENTRY: EffectEntry = EffectEntry {
    name: spec::PLUGIN_EFFECT,
    shown_name: labels::MSG_PLUGIN_ENGINE,
    offers: MatrixOffers::NOTHING,
    mix: Some(&MIX),
    editor: SavedObjectAccess::of::<PluginEffectSettings>(),
    compiled,
    pictures: PicturePlan::Values(labels::MSG_PLUGIN_ENGINE_AS_VALUES),
    gain_decibels: 0.0,
    made_for: None,
};

/// What shapes a span of sound outside this crate, in place, both sides at once: a plugin effect's process.
pub trait OutsideEffect: Send {
    fn shape(&mut self, left: &mut [f32], right: &mut [f32]);

    /// How many samples later than it is given a sound it gives it back shaped, as it is now.
    fn delay(&self) -> usize;

    /// Give each span back so many spans later than it is given, live, from now on.
    fn set_reserve(&mut self, spans: usize);

    /// The song's tempo now, in quarter notes a minute, which the plugin is told with each span.
    fn set_tempo(&mut self, tempo: f64);
}

/// What makes the outside effect of a block's folder at a sample rate; none where the folder cannot be opened.
pub type OutsideEffectMaker = fn(&str, f64) -> Option<Box<dyn OutsideEffect>>;

/// The maker given; the first given is used.
static MAKER: OnceLock<OutsideEffectMaker> = OnceLock::new();

/// Make each plugin effect's outside effect with this maker from now on, as the backend asks as it starts.
pub fn shape_plugin_effects_with(maker: OutsideEffectMaker) {
    let _ = MAKER.set(maker);
}

/// The plugin effect a block's data names, its outside effect made from its block's folder; with none it passes the
/// sound as it came.
fn compiled(data: &Data, rate: f64) -> CompiledEffect {
    let maker = MAKER.get();
    let block = PLUGIN_BLOCK.held_in(data);
    let outside = maker.zip(block).and_then(|(maker, block)| maker(&block, rate));
    CompiledEffect::Plugin(Box::new(PluginEffect::new(outside)))
}
