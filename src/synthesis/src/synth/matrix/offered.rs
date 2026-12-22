// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the parts offer the Mod Matrix to read and to move, each offer declared once beside its part, and the one table
//! of them, walked once from the registries: each source and destination by its word, its name and what it is.

use std::sync::OnceLock;

use llamatron_core::data::Data;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{fill, named, synths};

use super::text::{MSG_NONE, MSG_SLOT_OFFER};
use super::{Destination, Source, NOTE_OFFERS};
use crate::constants::spec;
use crate::effects::text::MSG_BLOCK_KNOB;
use crate::registry::Registered;
use crate::synth::sound::offers::places;
use crate::synth::sound::{components, ENVELOPE_PARTS};
use crate::synth::text::MSG_PART_NAMES;

/// A source a part offers: its word, its name, and what it reads. An envelope's and a Modulators slot's word and name
/// follow its place's, and what it reads stands in place 0 until its place is known.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SourceOffer {
    word: &'static str,
    name: &'static str,
    reads: Source,
}

impl SourceOffer {
    pub(crate) const fn new(word: &'static str, name: &'static str, reads: Source) -> SourceOffer {
        SourceOffer { word, name, reads }
    }

    /// The part itself to read, as an envelope or an LFO is, named by its place alone.
    pub(crate) const fn of_part(reads: Source) -> SourceOffer {
        SourceOffer::new("", "", reads)
    }
}

/// A destination a part offers: its word, its name, and what it moves, as a source offer is; and, where the part offers
/// it only as its settings stand, such as a gauge of one Mode, whether its spec offers it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct DestinationOffer {
    word: &'static str,
    name: &'static str,
    moves: Destination,
    offered_by: Option<fn(&Data) -> bool>,
}

impl DestinationOffer {
    pub(crate) const fn new(
        word: &'static str,
        name: &'static str,
        moves: Destination,
    ) -> DestinationOffer {
        DestinationOffer { word, name, moves, offered_by: None }
    }

    /// The offer, made only where the part's spec says so.
    pub(crate) const fn offered_when(self, offered_by: fn(&Data) -> bool) -> DestinationOffer {
        DestinationOffer { offered_by: Some(offered_by), ..self }
    }

    /// The offer, played by a route that names it, as one made under another type does, and left out of the pickers,
    /// where the type lists another offer of its name.
    pub(crate) const fn unlisted(self) -> DestinationOffer {
        self.offered_when(|_| false)
    }

    fn is_offered_by(&self, part: &Data) -> bool {
        self.offered_by.is_none_or(|offered_by| offered_by(part))
    }
}

/// What a part gives the Mod Matrix to read and to move.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MatrixOffers {
    pub(crate) sources: &'static [SourceOffer],
    pub(crate) destinations: &'static [DestinationOffer],
}

impl MatrixOffers {
    /// Nothing, as an empty filter slot gives.
    pub(crate) const NOTHING: MatrixOffers = MatrixOffers { sources: &[], destinations: &[] };
}

/// How a kind of part spells what it offers in its place, by its number from 1: whole, as an oscillator type does;
/// after an envelope's word; after a Modulators slot's word and name; or after an effect block's.
#[derive(Clone, Copy)]
pub(crate) enum OfferPlace {
    Whole,
    Envelope(usize),
    Slot(usize),
    Block(usize),
}

impl OfferPlace {
    /// An offer's word in its place, such as `lfo1_rate` for `_rate` in Mod 1.
    pub(crate) fn word(self, word: &str) -> String {
        match self {
            OfferPlace::Whole => word.to_string(),
            OfferPlace::Envelope(number) => format!("{}{word}", ENVELOPE_PARTS[number - 1]),
            OfferPlace::Slot(number) => format!("{}{number}{word}", spec::LFO),
            OfferPlace::Block(number) => format!("{}{number}{word}", spec::FX),
        }
    }

    /// An offer's name in its place, such as Mod 1 / Rate; an envelope's and a slot's own offer are named by the place.
    fn name(self, name: &str) -> String {
        let filled = |template: &str, number: usize| {
            named(template, &[(fill::NUMBER, number.into()), (fill::NAME, name.into())])
        };
        match self {
            OfferPlace::Whole => name.to_string(),
            OfferPlace::Envelope(number) => {
                let shown = lookup(MSG_PART_NAMES, &ENVELOPE_PARTS[number - 1]);
                shown.copied().unwrap_or(name).to_string()
            }
            OfferPlace::Slot(number) if name.is_empty() => filled(synths::MSG_LFO_LABEL, number),
            OfferPlace::Slot(number) => filled(MSG_SLOT_OFFER, number),
            OfferPlace::Block(number) => filled(MSG_BLOCK_KNOB, number),
        }
    }

    /// A word of one block's offers spelled as the other block's, and the other's as the one's, as when the two blocks
    /// swap places, by their numbers from 1; any other word as it is.
    pub(crate) fn block_word_swapped(word: &str, one: usize, other: usize) -> String {
        for (from, to) in [(one, other), (other, one)] {
            let block = OfferPlace::Block(from).word("");
            let offer =
                word.strip_prefix(&block).filter(|offer| !offer.starts_with(char::is_numeric));
            if let Some(offer) = offer.filter(|offer| !offer.is_empty()) {
                return OfferPlace::Block(to).word(offer);
            }
        }
        word.to_string()
    }

    /// The place an envelope's, a slot's or a block's offer reads or moves, from 0.
    fn index(self) -> usize {
        match self {
            OfferPlace::Whole => 0,
            OfferPlace::Envelope(number) | OfferPlace::Slot(number) | OfferPlace::Block(number) => {
                number - 1
            }
        }
    }
}

/// One offer in its place, as a route names it.
pub struct Offered<What> {
    pub word: String,
    pub name: String,
    pub what: What,
}

/// Every source and destination the parts offer, in every place, each word once.
pub struct OfferTable {
    pub sources: Vec<Offered<Source>>,
    pub destinations: Vec<Offered<Destination>>,
}

impl OfferTable {
    /// A part's offers in a place, spelled as its kind spells them.
    pub(crate) fn spelled(offers: &MatrixOffers, at: OfferPlace) -> OfferTable {
        let place = at.index();
        let offer = |word: &str, name: &str| (at.word(word), at.name(name));
        let sources = offers.sources.iter().map(|each| {
            let (word, name) = offer(each.word, each.name);
            Offered { word, name, what: each.reads.in_slot(place) }
        });
        let destinations = offers.destinations.iter().map(|each| {
            let (word, name) = offer(each.word, each.name);
            Offered { word, name, what: each.moves.in_slot(place) }
        });
        OfferTable { sources: sources.collect(), destinations: destinations.collect() }
    }

    /// A part's offers in a place as its spec stands: its destinations that the spec does not offer left out.
    pub(crate) fn spelled_for(offers: &MatrixOffers, at: OfferPlace, part: &Data) -> OfferTable {
        let mut table = OfferTable::spelled(offers, at);
        let kept = offers.destinations.iter().map(|each| each.is_offered_by(part));
        let destinations = table.destinations.into_iter().zip(kept);
        table.destinations =
            destinations.filter(|(_, is_kept)| *is_kept).map(|(offer, _)| offer).collect();
        table
    }

    /// One table of several, what more than one offers, such as every oscillator type's Pitch, standing in it once.
    pub(crate) fn joined(tables: impl Iterator<Item = OfferTable>) -> OfferTable {
        let mut joined = OfferTable { sources: Vec::new(), destinations: Vec::new() };
        for table in tables {
            add_new(&mut joined.sources, table.sources);
            add_new(&mut joined.destinations, table.destinations);
        }
        joined
    }

    /// What a source of a word reads, where it holds one.
    pub(crate) fn source(&self, word: &str) -> Option<Source> {
        self.sources.iter().find(|offer| offer.word == word).map(|offer| offer.what)
    }

    /// What a destination of a word moves, where it holds one.
    pub(crate) fn destination(&self, word: &str) -> Option<Destination> {
        self.destinations.iter().find(|offer| offer.word == word).map(|offer| offer.what)
    }

    /// Whether a word names a source it holds.
    pub(crate) fn has_source(&self, word: &str) -> bool {
        self.source(word).is_some()
    }

    /// Whether a word names a destination it holds.
    pub(crate) fn has_destination(&self, word: &str) -> bool {
        self.destination(word).is_some()
    }
}

fn add_new<What>(table: &mut Vec<Offered<What>>, others: Vec<Offered<What>>) {
    for other in others {
        if !table.iter().any(|each| each.word == other.word) {
            table.push(other);
        }
    }
}

/// What a note offers and what every component of every registry does, each in every place of a sound it may stand in.
pub(crate) fn offers_in_place() -> Vec<(MatrixOffers, OfferPlace)> {
    let of_place = |(slot, at)| {
        let offers = components(slot).flat_map(Registered::offers);
        offers.map(move |each| (each, at))
    };
    let placed = places().into_iter().flat_map(of_place);
    [(NOTE_OFFERS, OfferPlace::Whole)].into_iter().chain(placed).collect()
}

/// The table, walked once: a word that two types of oscillators offer for different things, as Osc 1's pitch is one
/// type's whole pitch and another's one oscillator's, stands for the first type's, so that a voice's routes are compiled
/// from its own sound's offers.
pub fn offered() -> &'static OfferTable {
    static OFFERED: OnceLock<OfferTable> = OnceLock::new();
    OFFERED.get_or_init(|| {
        let placed = offers_in_place();
        OfferTable::joined(placed.iter().map(|(offers, at)| OfferTable::spelled(offers, *at)))
    })
}

/// Every source a route may name, by its word, with its name, none first.
pub fn source_names() -> &'static [(&'static str, &'static str)] {
    static NAMES: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    NAMES.get_or_init(|| names_of(&offered().sources))
}

/// Every destination a route may name, by its word, with its name, none first.
pub fn destination_names() -> &'static [(&'static str, &'static str)] {
    static NAMES: OnceLock<Vec<(&'static str, &'static str)>> = OnceLock::new();
    NAMES.get_or_init(|| names_of(&offered().destinations))
}

fn names_of<What>(table: &'static [Offered<What>]) -> Vec<(&'static str, &'static str)> {
    let offers = table.iter().map(|offer| (offer.word.as_str(), offer.name.as_str()));
    [(spec::NONE, MSG_NONE)].into_iter().chain(offers).collect()
}

/// What a source of a word reads, where a part offers it, for the sources every sound reads alike.
pub(crate) fn source_named(word: &str) -> Option<Source> {
    offered().source(word)
}

/// What a destination of a word moves, where a part offers it, for the destinations every sound moves alike.
pub(crate) fn destination_named(word: &str) -> Option<Destination> {
    offered().destination(word)
}
