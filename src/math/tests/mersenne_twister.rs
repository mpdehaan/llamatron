// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rust port of CPython's random numbers, held to CPython case for case: tests/data/python_random_cases.txt, written once
//! from CPython itself.

use llamatron_math::constants::characters;
use llamatron_math::{MersenneTwister, Rational, Seed};

/// Where a call's step stands among its arguments.
/// What marks a text as a float already: a point, an exponent, or the n and i of nan and inf.
const FLOAT_MARKS: [char; 4] = [characters::DECIMAL_POINT, characters::EXPONENT_MARK, 'n', 'i'];
const STEP_PLACE: usize = 2;
/// What separates a case's fields in the reference's file of cases.
const FIELD_SEPARATOR: char = '\t';

const CASES: &str = include_str!("data/python_random_cases.txt");
const WEIGHTS: [f64; 4] = [1.0, 2.0, 3.0, 0.5];
/// Each case draws three times in a row, and the table holds more than a hundred cases.
const DRAWS_A_CASE: usize = 3;
const FEWEST_CASES: usize = 100;

fn joined<T: ToString>(items: impl IntoIterator<Item = T>) -> String {
    items.into_iter().map(|item| item.to_string()).collect::<Vec<_>>().join(",")
}

/// A float as Python's repr writes it: the shortest text that reads back exactly, with a point.
fn shortest_float(value: f64) -> String {
    let text = format!("{value:?}");
    if text.contains(FLOAT_MARKS) {
        text
    } else {
        format!("{text}.0")
    }
}

fn drawn(generator: &mut MersenneTwister, call: &str, arguments: &[f64]) -> String {
    let whole = |place: usize| arguments[place] as i128;
    match call {
        test_names::RANDOM => shortest_float(generator.random()),
        test_names::GETRANDBITS => generator.getrandbits(whole(0) as u32).to_string(),
        test_names::RANDRANGE if arguments.len() == 1 => {
            generator.randrange_to(whole(0)).to_string()
        }
        test_names::RANDRANGE => {
            generator.randrange(whole(0), whole(1), whole(STEP_PLACE)).to_string()
        }
        test_names::RANDINT => generator.randint(whole(0), whole(1)).to_string(),
        test_names::CHOICE => generator.choice_place(whole(0) as usize).to_string(),
        test_names::SHUFFLE => {
            let mut items: Vec<usize> = (0..whole(0) as usize).collect();
            generator.shuffle(&mut items);
            joined(items)
        }
        test_names::UNIFORM => shortest_float(generator.uniform(arguments[0], arguments[1])),
        test_names::CHOICES => {
            joined(generator.choices_places(whole(0) as usize, None, whole(1) as usize))
        }
        test_names::WEIGHTED => {
            joined(generator.choices_places(WEIGHTS.len(), Some(&WEIGHTS), whole(0) as usize))
        }
        #[expect(clippy::panic, reason = "a case the test cannot draw is the test's own failure")]
        other => panic!("a call the cases name that the test does not know: {other}"),
    }
}

#[test]
fn every_call_draws_what_the_reference_drew() {
    let mut checked = 0;
    for line in CASES.lines() {
        let fields: Vec<&str> = line.split(FIELD_SEPARATOR).collect();
        let [kind, seed, call, arguments, expected] = fields[..] else {
            panic!("a case of the wrong shape: {line}")
        };
        let arguments: Vec<f64> = arguments
            .split(',')
            .filter(|part| !part.is_empty())
            .map(|part| Rational::parse(part).expect("a number").to_float())
            .collect();
        let mut generator = match kind {
            // A reference seed may be past the largest number the parser reads, such as 2 to the 100th, so it is
            // read as the i128 it is.
            test_names::WHOLE => {
                MersenneTwister::new(Seed::Whole(seed.parse().expect("a whole seed")))
            }
            _ => MersenneTwister::new(Seed::Text(seed)),
        };
        let results: Vec<String> =
            (0..DRAWS_A_CASE).map(|_| drawn(&mut generator, call, &arguments)).collect();
        assert_eq!(results.join(";"), expected, "{kind} seed {seed:?}, {call}({arguments:?})");
        checked += 1;
    }
    assert!(checked > FEWEST_CASES);
}

/// The made-up names this file's tests give what they make.
mod test_names {
    pub(crate) const CHOICE: &str = "choice";
    pub(crate) const CHOICES: &str = "choices";
    pub(crate) const GETRANDBITS: &str = "getrandbits";
    pub(crate) const RANDINT: &str = "randint";
    pub(crate) const RANDOM: &str = "random";
    pub(crate) const RANDRANGE: &str = "randrange";
    pub(crate) const SHUFFLE: &str = "shuffle";
    pub(crate) const UNIFORM: &str = "uniform";
    pub(crate) const WEIGHTED: &str = "weighted";
    pub(crate) const WHOLE: &str = "whole";
}
