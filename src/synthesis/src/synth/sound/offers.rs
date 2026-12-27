// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the parts a sound holds offer its Mod Matrix, each in its place: the routes it plays by them, and those that
//! leave the matrix where the sound no longer holds what they name.

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;

use super::list_item::SoundListItem as _;
use super::settings::MATRIX;
use super::{component_in, SynthSound, ENVELOPE_PARTS};
use crate::constants::file_format::SoundWords;
use crate::constants::spec;
use crate::effects::EFFECT_BLOCKS;
use crate::registry::Registered;
use crate::synth::matrix::offered::{OfferPlace, OfferTable};
use crate::synth::matrix::renamed::with_moves_renamed;
use crate::synth::matrix::settings::MatrixRoute;
use crate::synth::matrix::{ModMatrix, NOTE_OFFERS};
use crate::synth::modulators::LFO_COUNT;
use crate::MatrixOffers;

/// Every place of a sound that holds a component offering the matrix something, by its slot's word: each envelope, the
/// filter, the Amp, the oscillators, each Modulators slot and each effect block.
pub(crate) fn places() -> Vec<(&'static str, OfferPlace)> {
    let whole = [SoundWords::FILTER, spec::AMP, spec::OSCILLATORS];
    let envelopes = ENVELOPE_PARTS.into_iter().zip(1..);
    envelopes
        .map(|(part, number)| (part, OfferPlace::Envelope(number)))
        .chain(whole.map(|part| (part, OfferPlace::Whole)))
        .chain((1..=LFO_COUNT).map(|number| (spec::LFOS, OfferPlace::Slot(number))))
        .chain((1..=EFFECT_BLOCKS).map(|number| (spec::EFFECTS, OfferPlace::Block(number))))
        .collect()
}

impl SynthSound {
    /// What is in a place of the sound as its data, an envelope or a modulator left out as it starts, which it is once a
    /// route reads it.
    fn placed(&self, slot: &str, at: OfferPlace) -> Data {
        match at {
            OfferPlace::Slot(number) | OfferPlace::Block(number) => {
                self.item_where_used(slot, number)
            }
            OfferPlace::Envelope(_) | OfferPlace::Whole => self.part_where_used(slot),
        }
    }

    /// The name of the type in a place of the sound, as a route is offered it; None for a place with no component.
    pub(crate) fn offered_type_name(&self, slot: &str, at: OfferPlace) -> Option<&'static str> {
        component_in(slot, &self.placed(slot, at))?.part().map(|part| part.shown_name)
    }

    /// Whether the sound has a place: every sound has each but an envelope's, which a kit has not.
    fn has_place(&self, at: OfferPlace) -> bool {
        !matches!(at, OfferPlace::Envelope(_)) || self.has_envelopes()
    }

    /// What a note and the parts the sound holds offer a route, each part's offers spelled from its data.
    fn offers(
        &self,
        spelled: impl Fn(&MatrixOffers, OfferPlace, &Data) -> OfferTable,
    ) -> OfferTable {
        let has_place = |(_, at): &(&str, OfferPlace)| self.has_place(*at);
        let held = places().into_iter().filter(has_place).flat_map(|(slot, at)| {
            let part = self.placed(slot, at);
            let offers = component_in(slot, &part).map(Registered::offers).unwrap_or_default();
            offers.iter().map(|each| spelled(each, at, &part)).collect::<Vec<_>>()
        });
        OfferTable::joined(
            [OfferTable::spelled(&NOTE_OFFERS, OfferPlace::Whole)].into_iter().chain(held),
        )
    }

    /// What the sound offers a route as its parts' settings stand, such as Speech's gauges of its Mode alone.
    pub(crate) fn offers_as_set(&self) -> OfferTable {
        self.offers(OfferTable::spelled_for)
    }

    /// What the sound offers a route to read and to move, whatever its parts' settings, so that a route its pickers no
    /// longer list, such as one to a gauge of Speech's other Mode, still plays.
    fn offers_played(&self) -> OfferTable {
        self.offers(|offers, at, _| OfferTable::spelled(offers, at))
    }

    /// The Mod Matrix's routes as the sound plays them.
    pub fn mod_matrix(&self) -> ModMatrix {
        ModMatrix::compiled(&self.items(spec::MATRIX), &self.offers_played())
    }

    /// Gives each route that names what it moves by an older set file's word the word stored for it now.
    pub(super) fn rename_moves(&mut self) {
        let Some(routes) = self.settings.written(&MATRIX) else {
            return;
        };
        let renamed = with_moves_renamed(routes);
        if renamed != *routes {
            self.put(&MATRIX, Some(renamed));
        }
    }

    /// Takes each route that names what no part of the sound offers, whatever that part's settings, out of its lane,
    /// the other routes staying in theirs.
    pub(super) fn drop_unoffered_routes(&mut self) {
        let mut routes = self.items(spec::MATRIX);
        if routes.is_empty() {
            return;
        }
        let offers = self.offers_played();
        let is_dropped = |route: &Data| !MatrixRoute::of_item(route).is_offered_by(&offers);
        if !routes.iter().any(is_dropped) {
            return;
        }
        for route in routes.iter_mut().filter(|route| is_dropped(route)) {
            *route = Data::Map(Vec::new());
        }
        self.set_items(spec::MATRIX, routes);
    }

    /// Whether the sound holds the Mod Matrix's routes otherwise than the data it was read from writes them: one left
    /// out, or one with the word stored now for an older one.
    pub(super) fn has_other_routes_than(&self, data: &Data) -> bool {
        let written = data.get(spec::MATRIX).filter(|routes| !routes.is_null());
        written != self.settings.written(&MATRIX)
    }
}
