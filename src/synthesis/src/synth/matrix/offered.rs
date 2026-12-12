// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the parts offer the Mod Matrix to move, walked once from their registries: each destination by its word, its
//! name and what it moves; and every destination a route may name, with its name.

use std::sync::OnceLock;

use llamatron_strings::{fill, named};

use super::text::MSG_MATRIX_DESTINATION_NAMES;
use super::Destination;
use crate::effects::knobs::BLOCK_COUNT;
use crate::effects::{self, text as effect_text};

/// A destination a part offers the Mod Matrix, in its place: its word in the file, its name on the Moves picker, and
/// what it moves.
pub struct OfferedDestination {
    pub word: String,
    pub name: String,
    pub moves: Destination,
}

/// Every destination the parts offer, in every effect block.
pub fn offered() -> &'static [OfferedDestination] {
    static OFFERED: OnceLock<Vec<OfferedDestination>> = OnceLock::new();
    OFFERED.get_or_init(knobs_offered)
}

/// Every destination a route may name, by its word, with its name: those listed by hand, then those the parts offer.
pub fn destination_names() -> &'static [(&'static str, &'static str)] {
    static NAMES: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let walked = offered().iter().map(|offer| (offer.word.as_str(), offer.name.as_str()));
        MSG_MATRIX_DESTINATION_NAMES.iter().copied().chain(walked).collect()
    })
}

/// The knobs every effect offers, in each block with knobs to move.
fn knobs_offered() -> Vec<OfferedDestination> {
    let mut offered = Vec::new();
    for number in 1..=BLOCK_COUNT {
        for offer in effects::REGISTRY.iter().flat_map(|entry| entry.knobs) {
            let name = offer.setting.short_label().unwrap_or(offer.setting.label());
            offered.push(OfferedDestination {
                word: effects::in_block(offer.word, number),
                name: named(
                    effect_text::MSG_BLOCK_KNOB,
                    &[(fill::NUMBER, number.into()), (fill::NAME, name.into())],
                ),
                moves: Destination::Knob(number - 1, offer.knob),
            });
        }
    }
    offered
}
