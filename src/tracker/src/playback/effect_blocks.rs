// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of effect blocks, as an instrument and each mixer hold them: one block's setting, its own or its effect's
//! default, and the whole list as the backend compiles it.

use llamatron_backend::dsp::PERCENT;
use llamatron_backend::parts::{effects, Read};
use llamatron_model::file::data::Data;
use llamatron_names::spec;

use crate::playback::instrument_sound::PresetData;

/// A setting of the block of a number, counted from 1: its own, or its effect's default, or nothing.
pub fn block_setting(blocks: Option<&[Data]>, number: usize, name: &str) -> Data {
    let block = blocks.and_then(|items| items.get(number - 1));
    if let Some(stored) = block.and_then(|item| item.get(name)) {
        return stored.clone();
    }
    effects::default_of(block_effect(block), name).map_or(Data::Null, |preset| preset.to_data())
}

/// One setting of a mixer's effect block, by its number from 1: its own, else where a mixer starts it, else as
/// `block_setting` gives it.
pub fn mixer_block_setting(blocks: Option<&[Data]>, number: usize, name: &str) -> Data {
    let block = blocks.and_then(|items| items.get(number - 1));
    if block.and_then(|item| item.get(name)).is_some() {
        return block_setting(blocks, number, name);
    }
    let limits = effects::mixer_limits(block_effect(block));
    let starts = limits.starts_on.iter().find(|(key, _)| *key == name);
    starts.map_or_else(
        || block_setting(blocks, number, name),
        |(_, preset)| preset.to_data(),
    )
}

/// The effect a block holds, or none.
fn block_effect(block: Option<&Data>) -> &str {
    block
        .and_then(|item| item.get(spec::EFFECT))
        .and_then(Data::as_str)
        .unwrap_or(spec::NONE)
}

/// The first blocks of a list, up to a count, as the backend compiles them: each block's every setting, its shares as
/// fractions, and its place; an empty block, and a bypassed one, whose sound flows on untouched, left out.
pub fn blocks_spec(blocks: Option<&[Data]>, most: usize) -> Data {
    let count = blocks.map_or(0, <[Data]>::len).min(most);
    let settings = effects::every_setting();
    let mut specs = Vec::new();
    for number in 1..=count {
        if block_setting(blocks, number, spec::BYPASS).is_true() {
            continue;
        }
        let mut pairs: Vec<(&str, Data)> = settings
            .iter()
            .map(|setting| (setting.key, block_setting(blocks, number, setting.key)))
            .collect();
        pairs.push((spec::BLOCK, Data::whole(number as i64 - 1)));
        let mut effect = Data::map_of(pairs);
        if effect.get(spec::EFFECT).and_then(Data::as_str) == Some(spec::NONE) {
            continue;
        }
        let fractions = settings
            .iter()
            .filter(|setting| setting.read == Read::Fraction)
            .map(|setting| setting.key);
        for name in fractions {
            let share = effect.get(name).and_then(Data::as_f64).unwrap_or(0.0) / PERCENT;
            effect.set(name, Data::Float(share));
        }
        specs.push(effect);
    }
    Data::List(specs)
}
