// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole sound as the engine plays it: each part of a voice whole, its own settings over its part config's; the
//! Modulators slots something hears; the effect blocks that play; and each Mod Matrix route as its object reads it.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::edited::SavedObject;

use super::settings::{DISCONNECT_AMP, DISCONNECT_FILTER};
use super::{setting_names, SynthSound, ENVELOPE_PARTS};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::effects::{self, EFFECT_BLOCKS};
use crate::synth::matrix::settings::MatrixRoute;
use crate::synth::matrix::{SOURCE, VIA};
use crate::synth::modulators::{self, LFO_COUNT};

impl SynthSound {
    /// The sound as the engine plays it: its own settings as it holds them, its two connections as they stand, each
    /// part of a voice whole, the Modulators slots something hears, the effect blocks that play and each Mod Matrix
    /// route as its object reads it.
    pub fn played(&self) -> Data {
        let mut played = self.to_data();
        for connection in [&DISCONNECT_FILTER, &DISCONNECT_AMP] {
            played.set(connection.name(), Data::Bool(self.connection_off(connection.name())));
        }
        for part in [spec::OSCILLATORS, SoundWords::FILTER, spec::AMP] {
            played.set(part, self.played_part(part));
        }
        let envelopes = ENVELOPE_PARTS.iter().map(|part| self.played_part(part));
        played.set(spec::ENVELOPES, Data::List(envelopes.collect()));
        let routes: Vec<MatrixRoute> =
            self.items(spec::MATRIX).iter().map(MatrixRoute::from_data).collect();
        played.set(spec::LFOS, self.heard_modulators(&routes));
        let blocks = effects::playing_blocks(&self.items(spec::EFFECTS), EFFECT_BLOCKS as usize);
        played.set(spec::EFFECTS, blocks);
        played.set(spec::MATRIX, Data::List(routes.iter().map(MatrixRoute::to_data).collect()));
        played
    }

    /// A part of a voice as it plays: its type, then each of its type's settings, its own else its part config's, those
    /// both leave out left for its type's object to play at their defaults.
    fn played_part(&self, part: &str) -> Data {
        let kind = self.part_type(part);
        typed_settings(&kind, &setting_names(part, &kind), |name| self.part_value(part, name))
    }

    /// Each Modulators slot in its place as it plays: its type, an LFO where it names none, then each of its type's
    /// settings it holds; nothing in a slot of a type no registry holds, that is off, or that no Mod Matrix route reads,
    /// so that the engine works out only what something hears.
    fn heard_modulators(&self, routes: &[MatrixRoute]) -> Data {
        let ends = routes.iter().flat_map(|route| [route.get(&SOURCE), route.get(&VIA)]);
        let read: Vec<usize> = ends.filter_map(|end| modulators::slot_read(&end)).collect();
        let slot = |number: usize| {
            let held = self.item(spec::LFOS, number);
            let kind =
                held.get(spec::TYPE).map_or(spec::LFO, |kind| kind.as_str().unwrap_or_default());
            let names = modulators::names(kind)?;
            let slot =
                typed_settings(kind, &names, |name| held.get(name).cloned().unwrap_or(Data::Null));
            (read.contains(&number) && modulators::is_on(&slot)).then_some(slot)
        };
        Data::List((1..=LFO_COUNT).map(|number| slot(number).unwrap_or(Data::Null)).collect())
    }
}

/// A part or slot of a type with each of the type's settings that has a value: its type first, then each in its type's
/// file order.
fn typed_settings(kind: &str, names: &[&'static str], value_of: impl Fn(&str) -> Data) -> Data {
    let mut pairs = vec![(spec::TYPE, Data::text(kind))];
    let valued = names.iter().map(|name| (*name, value_of(name)));
    pairs.extend(valued.filter(|(_, value)| !value.is_null()));
    Data::map_of(pairs)
}
