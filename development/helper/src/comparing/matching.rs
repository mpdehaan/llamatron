// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether llamatron's answer for a step is the one held: by its checksum, as text, or for a saved set as the data both
//! read back as.

use llamatron_core::data::Data;
use llamatron_model::file::data::loading::load;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::stored::StoredAnswer;
use super::FAILED;
use crate::constants::commands;
use crate::digests::sha512_hex;
use crate::text::{MSG_DIFFERS_FROM_CHECKSUM, MSG_FIRST_DIFFERENCE, MSG_LENGTHS_DIFFER};

/// How many characters of each answer a difference shows from where they part, and how many before it.
const SHOWN_AFTER: usize = 120;
const SHOWN_BEFORE: usize = 20;
/// Whether llamatron's answer for a step is the one held: the checksum's where that alone is stored, otherwise compared
/// as the step's answers are.
pub(super) fn is_same(step: &str, held: &StoredAnswer, answer: &str) -> bool {
    let text = match held {
        StoredAnswer::Checksum(digest) => return sha512_hex(answer.as_bytes()) == *digest,
        StoredAnswer::Text(text) => text,
    };
    match step {
        commands::SAVE => is_same_set(text, answer),
        _ => text == answer,
    }
}

/// Two saved sets holding the same data: mappings in any order, lists in order.
fn is_same_set(held: &str, answer: &str) -> bool {
    if answer.starts_with(FAILED) {
        return false;
    }
    if held == answer {
        return true;
    }
    match (load(held), load(answer)) {
        (Ok(first), Ok(second)) => is_equal(&first, &second),
        _ => false,
    }
}

/// A number, a flag counting as 0 or 1; none for anything else.
fn as_number(data: &Data) -> Option<f64> {
    match data {
        Data::Bool(flag) => Some(f64::from(u8::from(*flag))),
        Data::Whole(whole) => Some(*whole as f64),
        Data::Float(float) => Some(*float),
        _ => None,
    }
}

/// Two pieces of data equal, a number as a number whether whole or not and a flag as 0 or 1, mappings in any order.
fn is_equal(first: &Data, second: &Data) -> bool {
    if let (Some(one), Some(other)) = (as_number(first), as_number(second)) {
        return one == other;
    }
    match (first, second) {
        (Data::Null, Data::Null) => true,
        (Data::Text(one), Data::Text(other)) => one == other,
        (Data::List(one), Data::List(other)) => {
            one.len() == other.len() && one.iter().zip(other).all(|(a, b)| is_equal(a, b))
        }
        (Data::Map(one), Data::Map(other)) => {
            one.len() == other.len()
                && one.iter().all(|(key, value)| {
                    other
                        .iter()
                        .find(|(other_key, _)| is_equal(key, other_key))
                        .is_some_and(|(_, found)| is_equal(value, found))
                })
        }
        _ => false,
    }
}

/// What to show of an answer that differs from the one held.
pub(super) fn difference(held: &StoredAnswer, answer: &str) -> String {
    match held {
        StoredAnswer::Checksum(_) => MSG_DIFFERS_FROM_CHECKSUM.to_string(),
        StoredAnswer::Text(text) => first_difference(text, answer),
    }
}

/// Where the held text and llamatron's first differ, with a little of each from there.
fn first_difference(held: &str, answer: &str) -> String {
    let (one, other): (Vec<char>, Vec<char>) = (held.chars().collect(), answer.chars().collect());
    let Some(place) = one.iter().zip(&other).position(|(a, b)| a != b) else {
        return named(
            MSG_LENGTHS_DIFFER,
            &[
                (fill::FIRST, one.len().into()),
                (fill::OTHER, other.len().into()),
            ],
        );
    };
    named(
        MSG_FIRST_DIFFERENCE,
        &[
            (fill::PLACE, place.into()),
            (fill::FIRST, shown_around(&one, place).into()),
            (fill::OTHER, shown_around(&other, place).into()),
        ],
    )
}

/// A little of a text around a place: a few characters before it and more after.
fn shown_around(text: &[char], place: usize) -> String {
    let start = place.saturating_sub(SHOWN_BEFORE);
    let end = (place + SHOWN_AFTER).min(text.len());
    text[start..end].iter().collect()
}
