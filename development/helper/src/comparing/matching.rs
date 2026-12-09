// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Whether llamatron's answer for a step is the one held, compared as the step's answers are: as text, as JSON in
//! order, or as the data of a set, with Python's own equality of numbers, so that the frozen answers mean what they
//! meant to the program that made them.

use llamatron_model::file::constants::file_format::TrackSetting;
use llamatron_model::file::data::loading::load;
use llamatron_model::file::data::Data;
use llamatron_strings::named;
use llamatron_strings::text::fill;

use super::constants::INSTRUMENTS;
use super::stored::Held;
use super::FAILED;
use crate::constants::commands;
use crate::digests::sha512_hex;
use crate::text::{MSG_DIFFERS_FROM_CHECKSUM, MSG_FIRST_DIFFERENCE, MSG_LENGTHS_DIFFER};

/// How many characters of each answer a difference shows from where they part, and how many before it.
const SHOWN_AFTER: usize = 120;
const SHOWN_BEFORE: usize = 20;
/// Where an import writes its tracks' instruments: the retired program in the set, by name, and llamatron in each track.
const INSTRUMENT_KEYS: [&str; 2] = [TrackSetting::INSTRUMENT, INSTRUMENTS];

/// Whether a mapping's members must stand in the same order to be the same.
#[derive(Clone, Copy)]
enum MapOrder {
    Counted,
    Ignored,
}

/// Whether llamatron's answer for a step is the one held: the checksum's where that alone is stored, otherwise compared
/// as the step's answers are.
pub(super) fn is_same(step: &str, held: &Held, answer: &str) -> bool {
    let text = match held {
        Held::Checksum(digest) => return sha512_hex(answer.as_bytes()) == *digest,
        Held::Text(text) => text,
    };
    match step {
        commands::SAVE => is_same_set(text, answer),
        commands::IMPORT => is_same_import(text, answer),
        commands::EDITS | commands::PATTERN_EDITS => is_same_in_order(text, answer),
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
        (Ok(first), Ok(second)) => is_equal(&first, &second, MapOrder::Ignored),
        _ => false,
    }
}

/// Two imports holding the same songs, patterns and scales; the tests hold the tracks' instruments.
fn is_same_import(held: &str, answer: &str) -> bool {
    if answer.starts_with(FAILED) {
        return false;
    }
    match (load(held), load(answer)) {
        (Ok(first), Ok(second)) => is_equal(
            &without_instruments(&first),
            &without_instruments(&second),
            MapOrder::Ignored,
        ),
        _ => false,
    }
}

/// Two JSON texts holding the same data with every mapping's order counted, as a set's order of items is.
fn is_same_in_order(held: &str, answer: &str) -> bool {
    if answer.starts_with(FAILED) {
        return false;
    }
    match (load(held), load(answer)) {
        (Ok(first), Ok(second)) => is_equal(&first, &second, MapOrder::Counted),
        _ => false,
    }
}

/// Data with what its tracks play through left out, at every depth.
fn without_instruments(data: &Data) -> Data {
    match data {
        Data::Map(pairs) => Data::Map(
            pairs
                .iter()
                .filter(|(key, _)| !matches!(key, Data::Text(text) if INSTRUMENT_KEYS.contains(&text.as_str())))
                .map(|(key, value)| (key.clone(), without_instruments(value)))
                .collect(),
        ),
        Data::List(items) => Data::List(items.iter().map(without_instruments).collect()),
        other => other.clone(),
    }
}

/// A number as Python compares it, a flag counting as 0 or 1; none for anything else.
fn as_number(data: &Data) -> Option<f64> {
    match data {
        Data::Bool(flag) => Some(f64::from(u8::from(*flag))),
        Data::Whole(whole) => Some(*whole as f64),
        Data::Float(float) => Some(*float),
        _ => None,
    }
}

/// Two pieces of data equal as Python's == finds them.
fn is_equal(first: &Data, second: &Data, order: MapOrder) -> bool {
    if let (Some(one), Some(other)) = (as_number(first), as_number(second)) {
        return one == other;
    }
    match (first, second) {
        (Data::Null, Data::Null) => true,
        (Data::Text(one), Data::Text(other)) => one == other,
        (Data::List(one), Data::List(other)) => {
            one.len() == other.len() && one.iter().zip(other).all(|(a, b)| is_equal(a, b, order))
        }
        (Data::Map(one), Data::Map(other)) => is_equal_map(one, other, order),
        _ => false,
    }
}

fn is_equal_map(first: &[(Data, Data)], second: &[(Data, Data)], order: MapOrder) -> bool {
    if first.len() != second.len() {
        return false;
    }
    match order {
        MapOrder::Counted => first
            .iter()
            .zip(second)
            .all(|((key, value), (other_key, other))| {
                is_equal(key, other_key, order) && is_equal(value, other, order)
            }),
        MapOrder::Ignored => first.iter().all(|(key, value)| {
            second
                .iter()
                .find(|(other_key, _)| is_equal(key, other_key, order))
                .is_some_and(|(_, other)| is_equal(value, other, order))
        }),
    }
}

/// What to show of an answer that differs from the one held.
pub(super) fn difference(held: &Held, answer: &str) -> String {
    match held {
        Held::Checksum(_) => MSG_DIFFERS_FROM_CHECKSUM.to_string(),
        Held::Text(text) => first_difference(text, answer),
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
