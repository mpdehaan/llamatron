// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Degree and Octave rows of the Grid on a note whose stored degree lies past its scale's top, as a set file may
//! write it: the cells show a degree of the scale and the octave it is heard in, and every edit starts from what they
//! show.

use std::collections::BTreeSet;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::scope::ReadScope;
use llamatron_model::commands::dialog::{Answer, DialogInput};
use llamatron_model::commands::operation::Target;
use llamatron_model::file::constants::file_format::{PatternRowWords, SetSectionWords};
use llamatron_model::objects::pattern::step_rows::{StepRows, StepWrite, WRITE_STEP};
use llamatron_model::objects::scale::new_scale::ADD_SCALE;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::objects::song;
use llamatron_model::pages::pattern_rows::edits::{RowAct, RowCell, RowEdit, RowInput};
use llamatron_model::pages::pattern_rows::PatternRows;

use crate::list_operations::add_pattern;
use crate::operations::{apply, one_song_set, GLOBAL, RIFF, SONG};

const STEP: usize = 0;
/// What each part of a test does, where it does not.
const NOTE_PUT: &str = "a note past the scale's top";
const ROWS: &str = "the pattern's rows";
const WRITTEN: &str = "the step is written";
/// A degree past the top of a scale of seven notes and the octave stored with it, and the degree and octave they are:
/// the scale's second note, an octave up, its octave as the cells number it, by the set's Octave labels, which number the
/// one stored 3.
const PAST_THE_TOP: i64 = 9;
const STORED_OCTAVE: i64 = 5;
const HEARD_DEGREE: i64 = 2;
const HEARD_OCTAVE: i64 = 4;

/// A set whose song plays in C major, with a pattern whose first step holds a note past the scale's top.
fn note_past_the_top() -> Option<Setlist> {
    let mut set = one_song_set()?;
    apply(&mut set, &ADD_SCALE, Target::Song, Vec::new()).ok()?;
    let scale = set.items(SetSectionWords::SCALES).last().map(|(name, _)| name.clone());
    let held = set.song_mut(SONG)?;
    held.set(&song::SCALE, scale).ok()?;
    add_pattern(&mut set, RIFF)?;
    write(&mut set, StepRows::write(PatternRowWords::DEGREE, Some(Data::whole(PAST_THE_TOP))))
        .ok()?;
    write(&mut set, StepRows::write(PatternRowWords::OCTAVE, Some(Data::whole(STORED_OCTAVE))))
        .ok()?;
    Some(set)
}

/// The step's rows written as a key on the Grid writes them.
fn write(set: &mut Setlist, rows: StepRows) -> Result<(), Refused> {
    let target = Target::Step(StepWrite { name: RIFF.to_string(), step: STEP, rows });
    apply(set, &WRITE_STEP, target, Vec::new()).map(drop)
}

/// Something read from the pattern's rows, no section open; none where the set has no such pattern.
fn from_rows<T>(set: &Setlist, read: impl FnOnce(&PatternRows<'_>) -> T) -> Option<T> {
    let open = BTreeSet::new();
    let scope = ReadScope::new(set, &GLOBAL, SONG)?;
    PatternRows::new(scope, (RIFF, None), &open).as_ref().map(read)
}

/// The texts of the step's Degree and Octave cells.
fn cells(set: &Setlist) -> Option<(String, String)> {
    from_rows(set, |rows| {
        let cell = |row| rows.shown_value(row, STEP);
        (cell(PatternRowWords::DEGREE), cell(PatternRowWords::OCTAVE))
    })
}

/// A degree and an octave as the two cells show them.
fn shown(degree: i64, octave: i64) -> Option<(String, String)> {
    Some((degree.to_string(), octave.to_string()))
}

/// What an act on a row's cell does, with the character of its key.
fn act(set: &Setlist, row: &str, act: RowAct, character: Option<char>) -> Option<RowEdit> {
    let press = RowInput { act, character, typed: "" };
    from_rows(set, |rows| rows.edit(RowCell { row, step: STEP }, &press))
}

/// A number typed in the box ENTER opens on a row's cell, and the number the box held first.
fn answer_box(set: &mut Setlist, row: &str, number: i64) -> Option<String> {
    let question = act(set, row, RowAct::Ask, None)?.question?;
    let first = question.prompt().and_then(|prompt| match prompt.input() {
        Some(DialogInput::TextInput(text)) => Some(text.first_text.clone()),
        _ => None,
    });
    let edit = question.answered(&Answer::Text(number.to_string())).ok()?;
    write(set, edit.rows).ok()?;
    first
}

/// The digit a number under ten is typed by.
fn digit(number: i64) -> Option<char> {
    number.to_string().chars().next()
}

#[test]
fn the_cells_of_a_note_past_the_scales_top_show_the_note_heard() {
    assert_eq!(cells(&note_past_the_top().expect(NOTE_PUT)), shown(HEARD_DEGREE, HEARD_OCTAVE));
}

#[test]
fn the_box_of_a_cell_opens_on_the_number_the_cell_shows_and_the_number_typed_is_shown() {
    let mut set = note_past_the_top().expect(NOTE_PUT);
    let octave = answer_box(&mut set, PatternRowWords::OCTAVE, HEARD_OCTAVE);
    assert_eq!(octave, Some(HEARD_OCTAVE.to_string()));
    assert_eq!(cells(&set), shown(HEARD_DEGREE, HEARD_OCTAVE), "the octave shown typed again");
    let mut set = note_past_the_top().expect(NOTE_PUT);
    let degree = answer_box(&mut set, PatternRowWords::DEGREE, HEARD_DEGREE);
    assert_eq!(degree, Some(HEARD_DEGREE.to_string()));
    assert_eq!(cells(&set), shown(HEARD_DEGREE, HEARD_OCTAVE), "the degree shown typed again");
}

#[test]
fn a_digit_and_a_click_on_the_gauge_put_the_note_at_what_they_say_in_the_octave_shown() {
    let another = 3;
    for number in [HEARD_DEGREE, another] {
        let mut set = note_past_the_top().expect(NOTE_PUT);
        let typed = act(&set, PatternRowWords::DEGREE, RowAct::Digit, digit(number)).expect(ROWS);
        write(&mut set, typed.rows).expect(WRITTEN);
        assert_eq!(cells(&set), shown(number, HEARD_OCTAVE), "the degree typed");
        let mut set = note_past_the_top().expect(NOTE_PUT);
        let place = RowCell { row: PatternRowWords::DEGREE, step: STEP };
        let clicked = from_rows(&set, |rows| rows.gauge_degree(place, number)).expect(ROWS);
        write(&mut set, clicked.expect("the gauge puts a note").rows).expect(WRITTEN);
        assert_eq!(cells(&set), shown(number, HEARD_OCTAVE), "the degree clicked");
        let mut set = note_past_the_top().expect(NOTE_PUT);
        let typed = act(&set, PatternRowWords::OCTAVE, RowAct::Digit, digit(number)).expect(ROWS);
        write(&mut set, typed.rows).expect(WRITTEN);
        assert_eq!(cells(&set), shown(HEARD_DEGREE, number), "the octave typed");
    }
}

#[test]
fn a_step_up_or_down_moves_each_cell_by_one_from_what_it_shows() {
    for (key, offset) in [(RowAct::Less, -1), (RowAct::More, 1)] {
        let mut set = note_past_the_top().expect(NOTE_PUT);
        let stepped = act(&set, PatternRowWords::DEGREE, key, None).expect(ROWS);
        write(&mut set, stepped.rows).expect(WRITTEN);
        assert_eq!(cells(&set), shown(HEARD_DEGREE + offset, HEARD_OCTAVE), "{key:?} on Degree");
        let mut set = note_past_the_top().expect(NOTE_PUT);
        let stepped = act(&set, PatternRowWords::OCTAVE, key, None).expect(ROWS);
        write(&mut set, stepped.rows).expect(WRITTEN);
        assert_eq!(cells(&set), shown(HEARD_DEGREE, HEARD_OCTAVE + offset), "{key:?} on Octave");
    }
}

/// Bksp on the Octave gives the note the pattern's default octave, which the cell then shows.
#[test]
fn an_octave_cleared_leaves_the_note_shown_in_the_patterns_default_octave() {
    let mut set = note_past_the_top().expect(NOTE_PUT);
    let mut plain = note_past_the_top().expect(NOTE_PUT);
    write(&mut plain, StepRows::write(PatternRowWords::DEGREE, Some(Data::whole(HEARD_DEGREE))))
        .expect(WRITTEN);
    write(&mut plain, StepRows::write(PatternRowWords::OCTAVE, None)).expect(WRITTEN);
    let cleared = act(&set, PatternRowWords::OCTAVE, RowAct::Clear, None).expect(ROWS);
    write(&mut set, cleared.rows).expect(WRITTEN);
    assert_eq!(cells(&set), cells(&plain), "as a note of that degree with no octave of its own");
}
