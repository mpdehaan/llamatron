// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Values of the set as its pages and messages show them: an octave's number, a note's name, a number, a choice's name
//! and a list of names; and the notes the set's drum octave gives a drum voice.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_math::rational::Rational;
use llamatron_music_theory::constants::units::HALF_STEPS_PER_OCTAVE;
use llamatron_strings::template::shortest_float;
use llamatron_strings::text::fill;
use llamatron_strings::utils::pairs::lookup;
use llamatron_strings::{errors, named};

use crate::objects::naming::name_order;
use crate::objects::setlist::{self, Setlist};
use crate::values::note::{spelled_octave, NoteError, Spelling};

/// How much higher the number a set stores an octave as is than the number a person reads: a set counts octaves from 0,
/// and middle C, in the octave it stores as 5, is C3.
const STORED_ABOVE_SHOWN: i64 = 2;

/// An octave a set stores, by the number every page and message shows it as.
pub fn shown_octave(octave: i64) -> i64 {
    octave - STORED_ABOVE_SHOWN
}

/// A note's name as every page and message shows it, such as C#1: its letter with its sign, and its octave's number.
pub fn shown_note_name(spelling: Spelling<'_>) -> String {
    format!("{}{}", spelling.name, shown_octave(spelling.octave))
}

/// The note a MIDI number sounds as every page and message shows it, by a name that spells it, such as Bb2.
pub fn shown_key_name(name: &str, key: i64) -> String {
    shown_note_name(Spelling { name, octave: spelled_octave(name, key) })
}

/// Why no note can be made, as a person reads it, a note outside the MIDI range by the name the pages show it by.
pub fn note_error_text(error: NoteError) -> String {
    match error {
        NoteError::Value(refused) => refused.into_message(),
        NoteError::OutsideMidi { spelling, number } => named(
            errors::ERR_OUTSIDE_MIDI,
            &[(fill::NAME, shown_note_name(spelling).into()), (fill::NUMBER, number.into())],
        ),
    }
}

pub fn named_in(names: &[(&str, &str)], value: &str) -> String {
    lookup(names, &value).copied().unwrap_or(value).to_string()
}

/// An exact number as a page shows it: a whole number plainly, else its shortest decimal.
pub fn exact_text(value: Rational) -> String {
    if value.is_whole() {
        return value.numerator().to_string();
    }
    shortest_float(value.to_float())
}

pub fn sorted_names(names: &[String]) -> Vec<String> {
    let mut sorted = names.to_vec();
    sorted.sort_by_cached_key(|name| name_order(name));
    sorted
}

pub fn drums_from(setlist: &Setlist) -> i64 {
    setlist.get(&setlist::DEFAULT_DRUM_OCTAVE) * HALF_STEPS_PER_OCTAVE
}

/// The note a key of a MIDI keyboard plays a drum voice at, whatever the key's octave: its letter in the set's drum
/// octave, the drum's own, so that any C plays the drum as its pattern's C does (3931 A).
pub fn drum_key(setlist: &Setlist, key: i64) -> i64 {
    drums_from(setlist) + key.rem_euclid(HALF_STEPS_PER_OCTAVE)
}
