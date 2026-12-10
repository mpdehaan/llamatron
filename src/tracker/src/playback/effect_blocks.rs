// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A list of effect blocks, as an instrument and each mixer hold them: one block's setting as it holds it, and the
//! whole list as the backend compiles it, each block's effect supplying what the block leaves out.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec;
use llamatron_synthesis::constants::spec::EFFECT;

use crate::constants::spec::BYPASS;

/// A setting of the block of a number, counted from 1, as the block holds it: the empty block's effect where it names
/// none, and nothing for any other setting it leaves out.
pub fn block_setting(blocks: Option<&[Data]>, number: usize, name: &str) -> Data {
    let block = blocks.and_then(|items| items.get(number - 1));
    match block.and_then(|item| item.get(name)) {
        Some(stored) => stored.clone(),
        None if name == EFFECT => Data::text(spec::NONE),
        None => Data::Null,
    }
}

/// The blocks the backend compiles, up to the most there may be: each block that holds an effect and is not bypassed,
/// as it holds it, with its place among the blocks.
pub fn blocks_spec(blocks: Option<&[Data]>, most: usize) -> Data {
    let count = blocks.map_or(0, <[Data]>::len).min(most);
    let mut specs = Vec::new();
    for number in 1..=count {
        let held = |name: &str| block_setting(blocks, number, name);
        if held(BYPASS).is_true() || held(EFFECT).as_str() == Some(spec::NONE) {
            continue;
        }
        let mut effect =
            blocks.and_then(|items| items.get(number - 1)).cloned().unwrap_or(Data::Null);
        effect.set(spec::BLOCK, Data::whole(number as i64 - 1));
        specs.push(effect);
    }
    Data::List(specs)
}
