// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The order a pattern's steps play in, for each of a step sequencer's directions, and the order a clip's patterns play in,
//! and the random streams their choices are drawn from.

use std::collections::HashMap;

use llamatron_math::mersenne_twister::{MersenneTwister, Seed};
use llamatron_model::file::constants::file_format::PatternOrderWords;
use llamatron_model::objects::choices::step_direction::StepDirection;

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

/// Where a clip is in each list of steps, carried across its passes.
pub(crate) struct StepOrder {
    choices: SeededRandom,
    places: HashMap<(String, StepDirection), i64>,
}

impl StepOrder {
    pub(crate) fn new(choices: SeededRandom) -> StepOrder {
        StepOrder { choices, places: HashMap::new() }
    }

    /// The next count steps to play from a list of count steps, one pass, for the list a key names.
    pub(crate) fn next_steps(
        &mut self,
        key: &str,
        count: usize,
        direction: StepDirection,
    ) -> Vec<usize> {
        let place_key = (key.to_string(), direction);
        match walk_order(count, direction) {
            Some(order) => {
                let taken = *self.places.get(&place_key).unwrap_or(&0) as usize;
                self.places.insert(place_key, (taken + count) as i64);
                (taken..taken + count).map(|place| order[place % order.len()]).collect()
            }
            None => (0..count).map(|_| self.chosen_step(&place_key, count, direction)).collect(),
        }
    }

    fn chosen_step(
        &mut self,
        key: &(String, StepDirection),
        count: usize,
        direction: StepDirection,
    ) -> usize {
        if direction == StepDirection::Random {
            return self.choices.source().randrange_to(count as i128) as usize;
        }
        let Some(place) = self.places.get(key).copied() else {
            self.places.insert(key.clone(), 0);
            return 0;
        };
        let moved =
            (place + chosen_move(direction, self.choices.source())).rem_euclid(count as i64);
        self.places.insert(key.clone(), moved);
        moved as usize
    }
}

/// The share of a choosing direction's moves that go on, and, for brownian, that go on or back; and a pass there and
/// back, two of its plays.
const ONWARD_SHARE: f64 = 0.5;
const ONWARD_OR_BACK_SHARE: f64 = 0.75;
const THERE_AND_BACK: i64 = 2;

/// Which way a direction that chooses as it goes moves this time: brownian on half the time, back a quarter and staying put
/// the rest; eitherway on or back, half the time each.
pub(crate) fn chosen_move(direction: StepDirection, choices: &mut MersenneTwister) -> i64 {
    let chance = choices.random();
    if chance < ONWARD_SHARE {
        return 1;
    }
    if direction == StepDirection::Brownian {
        if chance < ONWARD_OR_BACK_SHARE {
            return -1;
        }
        return 0;
    }
    -1
}

/// The steps of a direction that repeats exactly, or None for one chosen as it goes.
pub fn walk_order(count: usize, direction: StepDirection) -> Option<Vec<usize>> {
    let forward: Vec<usize> = (0..count).collect();
    let backward: Vec<usize> = forward.iter().rev().copied().collect();
    Some(match direction {
        StepDirection::Forward => forward,
        StepDirection::ReverseA => {
            [&forward[..1.min(count)], &backward[..count.saturating_sub(1)]].concat()
        }
        StepDirection::ReverseB => backward,
        StepDirection::Alternate => [forward, backward].concat(),
        StepDirection::Pendulum => {
            let inner = if count > 1 { &backward[1..count - 1] } else { &[][..] };
            [&forward[..], inner].concat()
        }
        StepDirection::Random | StepDirection::Brownian | StepDirection::Eitherway => return None,
    })
}

/// Whether a walk's order plays the step at a place backward: arrived at from a higher step, or, where it is first or
/// repeats the step before it, left for a lower one.
pub fn is_walked_backward(order: &[usize], place: usize) -> bool {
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
