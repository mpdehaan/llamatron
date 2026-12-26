// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Gate row of the Grid: a gate stepped with `[` and `]` or typed in its box is stored as its number, a whole
//! note as a whole number and a shorter one as its fraction.

use llamatron_core::data::Data;
use llamatron_math::Rational;
use llamatron_model::commands::dialog::Answer;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::step_rows::StepRows;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::pattern_rows::edits::RowAct;

use crate::grid_steps::{act, write, STEP};
use crate::list_operations::add_pattern;
use crate::operations::{one_song_set, RIFF};

const GATE: &str = PatternRowWords::GATE;
const ROWS: &str = "the pattern's rows";
const WRITTEN: &str = "the step is written";
/// A half note, which `]` steps up from to a whole note.
const HALF: Rational = Rational::from_lowest_terms(1, 2);
const WHOLE_NOTE: i64 = 1;
/// The gates typed: two whole notes, and an eighth.
const TWO_WHOLE_NOTES: i64 = 2;
const EIGHTH: Rational = Rational::from_lowest_terms(1, 8);

/// A set whose pattern's first step plays a note with a half-note gate.
fn half_note() -> Option<Setlist> {
    let mut set = one_song_set()?;
    add_pattern(&mut set, RIFF)?;
    write(&mut set, StepRows::write(PatternRowWords::DEGREE, Some(Data::whole(1)))).ok()?;
    write(&mut set, StepRows::write(GATE, Some(Data::fraction(HALF)))).ok()?;
    Some(set)
}

/// The gate the step stores.
fn gate(set: &Setlist) -> Option<Data> {
    value(set.pattern(RIFF)?, GATE, STEP).cloned()
}

/// A length typed in the box ENTER opens on the gate, and written.
fn type_gate(set: &mut Setlist, typed: &str) -> Option<()> {
    let question = act(set, GATE, RowAct::Ask, None)?.question?;
    let edit = question.answered(&Answer::Text(typed.to_string())).ok()?;
    write(set, edit.rows).ok()
}

#[test]
fn a_gate_stepped_up_to_a_whole_note_is_stored_as_the_whole_number() {
    let mut set = half_note().expect("a half note");
    let stepped = act(&set, GATE, RowAct::More, None).expect(ROWS);
    write(&mut set, stepped.rows).expect(WRITTEN);
    assert_eq!(gate(&set), Some(Data::whole(WHOLE_NOTE)));
}

#[test]
fn a_gate_typed_is_stored_as_a_whole_number_or_as_its_fraction() {
    let typed = [Rational::whole(TWO_WHOLE_NOTES.into()), EIGHTH];
    let stored = [Data::whole(TWO_WHOLE_NOTES), Data::fraction(EIGHTH)];
    for (length, stored) in typed.into_iter().zip(stored) {
        let mut set = half_note().expect("a half note");
        type_gate(&mut set, &length.to_string()).expect("the gate typed is written");
        assert_eq!(gate(&set), Some(stored), "{length} typed");
    }
}
