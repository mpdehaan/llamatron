// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Values as the program shows them, where one template is filled the same way in several places: each is filled
//! here once, by a function that takes the value by its type.

use llamatron_names::fill;

use crate::fill::named;
use crate::spoken::as_words;
use crate::texts::{labels, marks, messages, synths};

/// A percentage, such as a velocity's or a share's: "80%".
pub fn percent(percent: i64) -> String {
    named(marks::MSG_PERCENT_SHOWN, &[(fill::PERCENT, percent.into())])
}

/// A whole number with its sign, a plus above zero: "+3".
pub fn signed(number: i64) -> String {
    named(
        marks::MSG_SIGNED_NUMBER_SHOWN,
        &[(fill::NUMBER, number.into())],
    )
}

/// A whole number of hertz: "440 Hz".
pub fn hertz(hertz: i64) -> String {
    named(synths::MSG_HERTZ_SHOWN, &[(fill::NUMBER, hertz.into())])
}

/// The mark of how many times a clip or a scene repeats: "×4".
pub fn repeat_mark(repeat: i64) -> String {
    named(marks::MSG_REPEAT_MARK, &[(fill::REPEAT, repeat.into())])
}

/// A scene named by its number, counted from one: "scene 3".
pub fn scene_by_number(number: usize) -> String {
    named(messages::MSG_SCENE_NUMBER, &[(fill::NUMBER, number.into())])
}

/// A flyout's row holding the choice made inside it: "[ Common ▸ Major ]".
pub fn flyout_chosen(name: &str, chosen: &str) -> String {
    named(
        marks::MSG_FLYOUT_CHOSEN,
        &[(fill::NAME, name.into()), (fill::CHOSEN, chosen.into())],
    )
}

/// A flyout's row with no choice made inside it: "[ Common ]".
pub fn flyout_closed(name: &str) -> String {
    named(marks::MSG_FLYOUT_CLOSED, &[(fill::NAME, name.into())])
}

/// The pattern editor's heading for the scale its rows are drawn in, or for what stands in its place: "Scale C major".
pub fn scale_heading(scale: &str) -> String {
    named(labels::MSG_SCALE_HEADER, &[(fill::SCALE, scale.into())])
}

/// A scale's notes said as its root and its kind in words: "C harmonic minor".
pub fn scale_root_and_kind(root: &str, kind: &str) -> String {
    named(
        marks::MSG_SCALE_NOTES_TEXT,
        &[
            (fill::ROOT, root.into()),
            (fill::KIND, as_words(kind).as_str().into()),
        ],
    )
}
