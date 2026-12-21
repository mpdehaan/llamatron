// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Every destination of the Mod Matrix swept by a fast LFO while a note is held, as playback writes the sound and the
//! engine plays it: on every engine, in a Modulators slot and in an effect block, no destination moves in steps or
//! clicks where it is played in the engine's chunks, against the same sweep played one sample at a time.

use llamatron_core::data::Data;
use llamatron_synthesis::constants::spec::{self, EFFECT, EFFECTS, LFOS, OSCILLATORS};
use llamatron_synthesis::effects;
use llamatron_synthesis::synth::matrix::offered::offered;
use llamatron_synthesis::synth::matrix::{Destination, Source};
use llamatron_synthesis::synth::modulators;
use llamatron_synthesis::synth::oscillators::{self, Suitability};
use llamatron_tests::sounds::{list, source_word};

use crate::synths::testing::{
    differs, largest_difference, largest_jump, played_in_chunks, route, shares_source,
    sharpest_turn, sound, struck, text, typed, whole, CHUNK, CLICK_ABOVE, CLICK_MARGIN, ONE_SAMPLE,
    PITCH, RATE, SAME_WITHIN, UNDER_THE_LIMITER,
};

/// How long the note is held while it is swept, in seconds: five of the sweep's cycles.
const SWEPT_SECONDS: f64 = 0.25;
/// The sweep: an LFO at the top of its default Speed's Rate, twenty times a second, and its route's Amount, in percent.
const FASTEST_RATE: i128 = 100;
const SWEEP_AMOUNT: i128 = 30;
/// How far the second slot's sound is routed onto the cutoff, so that what its destination moves is heard.
const SLOT_ON_CUTOFF: i128 = 30;
/// An effect's Mix at its fullest.
const FULL_MIX: i128 = 100;
/// The sweeping LFO's slot, from 0, and the slot whose own destination it sweeps.
const SWEEPING_SLOT: usize = 0;
const SWEPT_SLOT: usize = 1;
/// The effect block an effect's knob is swept in, from 0.
const SWEPT_BLOCK: usize = 0;

/// A sound swept as it is tried: what it is, for a failure's message, and the sound with its route and without.
struct DestinationSweep {
    name: String,
    swept: Data,
    still: Data,
}

/// How a destination moves as it is swept in chunks against one sample at a time.
#[derive(Debug, PartialEq, Eq)]
enum SweptMove {
    /// The same, sample for sample.
    EverySample,
    /// Apart, but turning no sharper and jumping no further than one sample at a time.
    OnceAChunk,
}

impl DestinationSweep {
    /// A sound of an engine and its Modulators slots after the first, the first an LFO sweeping a destination fast,
    /// with its other routes; and the same with the sweep's Amount at none.
    fn of(name: String, engine: &str, destination: &str, slots: Vec<Data>) -> DestinationSweep {
        let sweeping =
            sound(&[(spec::ON, Data::Bool(true)), (spec::RATE_PERCENT, whole(FASTEST_RATE))]);
        let others = slot_routes(&slots);
        let slots: Vec<Data> = std::iter::once(sweeping).chain(slots).collect();
        let at = |amount: i128| {
            let sweep = route(source_word(Source::Lfo(SWEEPING_SLOT)), destination, amount);
            let routes = std::iter::once(sweep).chain(others.iter().cloned()).collect();
            sound(&[
                (OSCILLATORS, typed(engine)),
                (spec::VOLUME, whole(UNDER_THE_LIMITER)),
                (LFOS, list(slots.clone())),
                (spec::MATRIX, list(routes)),
            ])
        };
        DestinationSweep { name, swept: at(SWEEP_AMOUNT), still: at(0) }
    }

    /// The same sweep with an effect block in place.
    fn through(mut self, block: &Data) -> DestinationSweep {
        let with_block = |sound: &mut Data| sound.set(EFFECTS, list(vec![block.clone()]));
        with_block(&mut self.swept);
        with_block(&mut self.still);
        self
    }

    /// The sweep, played in the engine's chunks.
    fn chunked(&self, sound: &Data) -> Vec<f32> {
        let samples = (SWEPT_SECONDS * RATE) as usize / CHUNK * CHUNK;
        played_in_chunks(sound, vec![struck(PITCH)], CHUNK, samples)
    }

    /// How the destination moves, or what is wrong with it: None where the sweep is not heard.
    fn moved(&self) -> Option<Result<SweptMove, String>> {
        let chunked = self.chunked(&self.swept);
        if !differs(&chunked, &self.chunked(&self.still)) {
            return None;
        }
        let exact = played_in_chunks(&self.swept, vec![struck(PITCH)], ONE_SAMPLE, chunked.len());
        if largest_difference(&chunked, &exact) <= SAME_WITHIN {
            return Some(Ok(SweptMove::EverySample));
        }
        let (turn, exact_turn) = (sharpest_turn(&chunked), sharpest_turn(&exact));
        let (jump, exact_jump) = (largest_jump(&chunked), largest_jump(&exact));
        let name = &self.name;
        Some(if turn > CLICK_MARGIN * exact_turn {
            Err(format!("{name}: steps, turning {turn} where one sample at a time {exact_turn}"))
        } else if jump > exact_jump + CLICK_ABOVE {
            Err(format!("{name}: clicks, jumping {jump} where one sample at a time {exact_jump}"))
        } else {
            Ok(SweptMove::OnceAChunk)
        })
    }
}

/// The routes that make the second slot heard where it holds a type: its sound, an LFO's or a Snail's first output,
/// onto the cutoff.
fn slot_routes(slots: &[Data]) -> Vec<Data> {
    if slots.is_empty() {
        return Vec::new();
    }
    let sources = [Source::Lfo(SWEPT_SLOT), Source::Snail(SWEPT_SLOT, 0)];
    sources.map(|source| route(source_word(source), spec::CUTOFF, SLOT_ON_CUTOFF)).to_vec()
}

/// Every engine a track takes whose keys do not share one tone source, which plays in spans of its own whatever the
/// sweep does.
fn engines() -> Vec<&'static str> {
    let taken = |name: &&str| oscillators::is_taken(name, Suitability::Any) && !shares_source(name);
    oscillators::REGISTRY.iter().map(|entry| entry.name).filter(taken).collect()
}

/// Every sweep: each destination of the instrument and its engine on every engine, each of a slot's own on every
/// Modulators type in the second slot, its sound routed onto the cutoff, and each effect knob on every effect in the
/// first block, at full Mix, on Basic; the other slots and blocks move theirs by the same code.
fn sweeps() -> Vec<DestinationSweep> {
    offered().destinations.iter().flat_map(|offer| sweeps_of(&offer.word, offer.what)).collect()
}

/// The sweeps of one destination, by its word and what it moves.
fn sweeps_of(word: &str, moves: Destination) -> Vec<DestinationSweep> {
    match moves {
        Destination::Rate(slot) | Destination::Weight(slot, _) if slot == SWEPT_SLOT => {
            let kinds = modulators::REGISTRY.iter().map(|entry| entry.part.name);
            let in_slot = |kind| {
                let name = format!("{word} in a {kind} slot");
                DestinationSweep::of(name, spec::BASIC, word, vec![typed(kind)])
            };
            kinds.map(in_slot).collect()
        }
        Destination::Knob(block, _) if block == SWEPT_BLOCK => {
            let through = |effect| {
                let block = sound(&[(EFFECT, text(effect)), (spec::MIX, whole(FULL_MIX))]);
                let name = format!("{word} on {effect}");
                DestinationSweep::of(name, spec::BASIC, word, Vec::new()).through(&block)
            };
            effects::REGISTRY.iter().map(|entry| entry.name).map(through).collect()
        }
        Destination::Rate(_) | Destination::Weight(..) | Destination::Knob(..) => Vec::new(),
        _ => {
            let on = |engine| {
                DestinationSweep::of(format!("{word} on {engine}"), engine, word, Vec::new())
            };
            engines().into_iter().map(on).collect()
        }
    }
}

/// Every destination of the Mod Matrix, walked from what the parts offer, swept by a sine LFO twenty times a second
/// while a note is held, on every engine, Modulators type and effect that hears it, moves without a zipper's steps or
/// a click: played in the engine's chunks it turns no sharper than CLICK_MARGIN times, and jumps no further by
/// CLICK_ABOVE, than the same sweep played one sample at a time. The sweeps are played side by side, a share a thread.
#[test]
fn every_destination_swept_fast_moves_without_steps_or_clicks() {
    let sweeps = sweeps();
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let share = sweeps.len().div_ceil(threads).max(1);
    let moves: Vec<Option<Result<SweptMove, String>>> = std::thread::scope(|scope| {
        let running: Vec<_> = sweeps
            .chunks(share)
            .map(|part| {
                scope.spawn(move || part.iter().map(DestinationSweep::moved).collect::<Vec<_>>())
            })
            .collect();
        running.into_iter().flat_map(|thread| thread.join().expect("a sweep's thread")).collect()
    });
    let heard = moves.iter().flatten().count();
    let failures: Vec<&String> =
        moves.iter().flatten().filter_map(|moved| moved.as_ref().err()).collect();
    assert!(heard > 0, "no sweep is heard");
    assert!(failures.is_empty(), "{} of {heard} sweeps: {failures:#?}", failures.len());
}
