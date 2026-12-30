// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The order a pattern's steps play in, for each of a step sequencer's orders, and the order a clip's patterns play in,
//! and the random streams their choices are drawn from.

use std::collections::HashMap;

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::file::constants::file_format::PatternOrderWords;
use llamatron_model::objects::choices::step_order::StepOrder;

/// Random numbers drawn from a seed as Python's random.Random(seed) draws them, the generator seeded only at the first draw,
/// since a clip prepares a stream for each of its random choices and almost never draws from them; or from no seed, for a
/// new take each time.
pub(crate) struct SeededRandom {
    seed: Option<String>,
    random: Option<MersenneTwister>,
}

impl SeededRandom {
    pub(crate) fn new(seed: Option<String>) -> SeededRandom {
        SeededRandom { seed, random: None }
    }

    pub(crate) fn source(&mut self) -> &mut MersenneTwister {
        let seed = &self.seed;
        self.random.get_or_insert_with(|| match seed {
            Some(text) => MersenneTwister::new(Seed::Text(text)),
            None => MersenneTwister::unseeded(),
        })
    }

    pub(crate) fn random(&mut self) -> f64 {
        self.source().random()
    }
}

/// A step a pass plays, and whether it plays it backward: only where its order repeats exactly and walks down to it,
/// since an order that chooses its steps as it goes plays each forward, wherever it jumps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OrderedStep {
    pub(crate) step: usize,
    pub(crate) is_backward: bool,
}

/// Where a clip is in each list of steps, from one of its passes to the next.
pub(crate) struct StepPlaces {
    choices: SeededRandom,
    places: HashMap<(String, StepOrder), i64>,
}

impl StepPlaces {
    pub(crate) fn new(choices: SeededRandom) -> StepPlaces {
        StepPlaces { choices, places: HashMap::new() }
    }

    /// The next count steps to play from a list of count steps, one pass, for the list a key names, each with whether
    /// it plays backward.
    pub(crate) fn next_steps(
        &mut self,
        key: &str,
        count: usize,
        order: StepOrder,
    ) -> Vec<OrderedStep> {
        let place_key = (key.to_string(), order);
        match walk_order(count, order) {
            Some(walk) => {
                let taken = *self.places.get(&place_key).unwrap_or(&0) as usize;
                self.places.insert(place_key, (taken + count) as i64);
                let walked = |place: usize| {
                    let at = place % walk.len();
                    OrderedStep { step: walk[at], is_backward: is_walked_backward(&walk, at) }
                };
                (taken..taken + count).map(walked).collect()
            }
            None => (0..count)
                .map(|_| OrderedStep {
                    step: self.chosen_step(&place_key, count, order),
                    is_backward: false,
                })
                .collect(),
        }
    }

    fn chosen_step(&mut self, key: &(String, StepOrder), count: usize, order: StepOrder) -> usize {
        if order == StepOrder::Random {
            return self.choices.source().randrange_to(count as i128) as usize;
        }
        let Some(place) = self.places.get(key).copied() else {
            self.places.insert(key.clone(), 0);
            return 0;
        };
        let moved = (place + chosen_move(order, self.choices.source())).rem_euclid(count as i64);
        self.places.insert(key.clone(), moved);
        moved as usize
    }
}

/// The share of a choosing order's moves that go on, and, for brownian, that go on or back; and a pass there and
/// back, two of its plays.
const ONWARD_SHARE: f64 = 0.5;
const ONWARD_OR_BACK_SHARE: f64 = 0.75;
const THERE_AND_BACK: i64 = 2;

/// Which way an order that chooses as it goes moves this time: brownian on half the time, back a quarter and staying put
/// the rest; eitherway on or back, half the time each.
pub(crate) fn chosen_move(order: StepOrder, choices: &mut MersenneTwister) -> i64 {
    let chance = choices.random();
    if chance < ONWARD_SHARE {
        return 1;
    }
    if order == StepOrder::Brownian {
        if chance < ONWARD_OR_BACK_SHARE {
            return -1;
        }
        return 0;
    }
    -1
}

/// The steps of an order that repeats exactly, or None for one chosen as it goes.
pub fn walk_order(count: usize, order: StepOrder) -> Option<Vec<usize>> {
    let forward: Vec<usize> = (0..count).collect();
    let backward: Vec<usize> = forward.iter().rev().copied().collect();
    Some(match order {
        StepOrder::Forward => forward,
        StepOrder::ReverseA => {
            [&forward[..1.min(count)], &backward[..count.saturating_sub(1)]].concat()
        }
        StepOrder::ReverseB => backward,
        StepOrder::Alternate => [forward, backward].concat(),
        StepOrder::Pendulum => {
            let inner = if count > 1 { &backward[1..count - 1] } else { &[][..] };
            [&forward[..], inner].concat()
        }
        StepOrder::Random | StepOrder::Brownian | StepOrder::Eitherway => return None,
    })
}

/// Whether a walk's order plays the step at a place backward: arrived at from a higher step, or, where it is first or
/// repeats the step before it, left for a lower one.
fn is_walked_backward(order: &[usize], place: usize) -> bool {
    let step = order[place];
    let before =
        place.checked_sub(1).map(|earlier| order[earlier]).filter(|earlier| *earlier != step);
    match before {
        Some(earlier) => earlier > step,
        None => order.get(place + 1).is_some_and(|next| *next < step),
    }
}

/// A clip's patterns in the order one pass plays them: place is the pass, counted from 0.
pub(crate) fn ordered_patterns(
    names: &[String],
    order: Option<&str>,
    place: i64,
    rolls: &mut SeededRandom,
) -> Vec<String> {
    let mut names = names.to_vec();
    let backward: Vec<String> = names.iter().rev().cloned().collect();
    let returning = place % THERE_AND_BACK == 1;
    match order.unwrap_or(PatternOrderWords::FORWARD) {
        PatternOrderWords::REVERSE_A => {
            [&names[..1.min(names.len())], &backward[..names.len().saturating_sub(1)]].concat()
        }
        PatternOrderWords::REVERSE_B => backward,
        PatternOrderWords::ALTERNATE if returning => backward,
        PatternOrderWords::PENDULUM if returning => {
            [&backward[1.min(backward.len())..], &backward[..1.min(backward.len())]].concat()
        }
        PatternOrderWords::RANDOM => {
            rolls.source().shuffle(&mut names);
            names
        }
        PatternOrderWords::FIRST_THEN_RANDOM => {
            let mut rest = names.split_off(1.min(names.len()));
            rolls.source().shuffle(&mut rest);
            [names, rest].concat()
        }
        _ => names,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod test_names {
        pub(super) const KEY: &str = "verse";
    }
    use test_names::KEY;

    const STEPS: usize = 4;
    const SEED: u32 = 7;
    /// Two steps side by side in the order played.
    const PAIR: usize = 2;

    /// Two passes of four steps in an order, from its start.
    fn two_passes(order: StepOrder) -> Vec<OrderedStep> {
        let mut places = StepPlaces::new(SeededRandom::new(Some(SEED.to_string())));
        let mut steps = places.next_steps(KEY, STEPS, order);
        steps.extend(places.next_steps(KEY, STEPS, order));
        steps
    }

    /// An order that repeats exactly plays its walk across passes, each step backward only where the walk goes down to
    /// it: forward never, backward always, and there and back turning at its ends.
    #[test]
    fn a_steady_order_plays_its_walk_backward_where_it_goes_down() {
        let forward = two_passes(StepOrder::Forward);
        let walked: Vec<usize> = forward.iter().map(|ordered| ordered.step).collect();
        assert_eq!(walked, (0..STEPS).chain(0..STEPS).collect::<Vec<_>>());
        assert!(forward.iter().all(|ordered| !ordered.is_backward));
        assert!(two_passes(StepOrder::ReverseB).iter().all(|ordered| ordered.is_backward));
        let alternate = two_passes(StepOrder::Alternate);
        let (going, returning) = alternate.split_at(STEPS);
        assert!(going.iter().all(|ordered| !ordered.is_backward));
        assert!(returning.iter().all(|ordered| ordered.is_backward));
    }

    /// An order that chooses its steps as it goes plays each step forward, wherever it jumps, and a brownian walk moves
    /// at most one step at a time, round the ends.
    #[test]
    fn a_jumping_order_plays_every_step_forward() {
        for order in [StepOrder::Random, StepOrder::Brownian, StepOrder::Eitherway] {
            let steps = two_passes(order);
            assert!(steps.iter().all(|ordered| !ordered.is_backward && ordered.step < STEPS));
        }
        let brownian = two_passes(StepOrder::Brownian);
        for pair in brownian.windows(PAIR) {
            let moved = (pair[1].step + STEPS - pair[0].step) % STEPS;
            assert!([0, 1, STEPS - 1].contains(&moved), "{brownian:?}");
        }
    }
}
