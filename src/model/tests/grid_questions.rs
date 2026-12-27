// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The pickers and the boxes that ENTER opens on the rows of the Grid, answered OK: with nothing changed in them, the
//! set stays as it was, whether the step has a value there or not, and also where the pattern has never used the row.

use llamatron_core::data::Data;
use llamatron_model::commands::dialog::{Answer, DialogInput};
use llamatron_model::file::constants::file_format::{
    ChordSymbol, Operator, PatternRowWords, StatementPart, DRAW_NAMES, STATEMENT_ROWS,
};
use llamatron_model::objects::pattern::notes::value;
use llamatron_model::objects::pattern::step_rows::StepRows;
use llamatron_model::objects::setlist::Setlist;
use llamatron_model::pages::pattern_rows::edits::{RowAct, RowQuestion};
use llamatron_model::pages::pattern_rows::RowName;

use crate::grid_steps::{act, from_rows, write, STEP};
use crate::list_operations::add_pattern;
use crate::operations::{one_song_set, RIFF};

const START: &str = "the test's pattern";
const WRITTEN: &str = "the step is written";
/// The acts that ask something of a row: a picker, and a box.
const ASKING: [RowAct; 2] = [RowAct::Choose, RowAct::Ask];
/// The number a note's velocity has, and the one that each statement compares with.
const OWN_NUMBER: i64 = 64;

/// A number typed over the one that a row's box shows on a plain note, and the number the step then has.
const TYPED: &[(&str, i64, i64)] = &[
    (PatternRowWords::DEGREE, 3, 3),
    (PatternRowWords::VELOCITY, 64, 64),
    (PatternRowWords::VELOCITY, 500, 127),
];

/// A set with a pattern no row of which is used.
fn blank_pattern() -> Option<Setlist> {
    let mut set = one_song_set()?;
    add_pattern(&mut set, RIFF)?;
    Some(set)
}

/// The same with a note on the first step, which has no more than its degree.
fn plain_note() -> Option<Setlist> {
    let mut set = blank_pattern()?;
    write(&mut set, StepRows::write(PatternRowWords::DEGREE, Some(Data::whole(1)))).ok()?;
    Some(set)
}

/// The same with a velocity of the note's own, a chord and each kind of statement that the first step takes; none where
/// it takes no statement.
fn full_note() -> Option<Setlist> {
    let mut set = plain_note()?;
    let rows = [
        (PatternRowWords::VELOCITY, Data::whole(OWN_NUMBER)),
        (PatternRowWords::CHORD, Data::text(ChordSymbol::MAJOR)),
    ];
    for (row, value) in rows {
        write(&mut set, StepRows::write(row, Some(value))).ok()?;
    }
    let statement = Data::map_of(vec![
        (StatementPart::REGISTER, Data::text(DRAW_NAMES[1])),
        (StatementPart::OPERATOR, Data::text(Operator::LESS)),
        (StatementPart::VALUE, Data::whole(OWN_NUMBER)),
    ]);
    let mut written = 0;
    for (kind, _) in STATEMENT_ROWS {
        let statement = Some((*kind, Some(statement.clone())));
        let rows = StepRows { statement, ..StepRows::default() };
        written += usize::from(write(&mut set, rows).is_ok());
    }
    (written > 0).then_some(set)
}

/// Everything asked of the first step by ENTER on each row.
fn questions(set: &Setlist) -> Vec<(&'static str, RowQuestion)> {
    let rows = from_rows(set, |rows| rows.every_row()).unwrap_or_default();
    let names = rows.into_iter().filter_map(|row| match row {
        RowName::Row(name) => Some(name),
        RowName::Section(_) => None,
    });
    let acts = names.flat_map(|name| ASKING.map(|asked| (name, asked)));
    acts.filter_map(|(name, asked)| Some((name, act(set, name, asked, None)?.question?))).collect()
}

/// The answer that OK gives a question's dialog as it opens: the row its cursor is on, or the text in its box; none for
/// the Chord dialog.
fn opening_answer(question: &RowQuestion) -> Option<Answer> {
    match question.prompt()?.input()? {
        DialogInput::Choice(choice) => Some(choice.rows[choice.current].answer.clone()),
        DialogInput::TextInput(text) => Some(Answer::Text(text.first_text.clone())),
        DialogInput::Field { .. } => None,
    }
}

#[test]
fn ok_with_nothing_changed_leaves_the_set_as_it_was_on_every_row() {
    for (start, before) in [
        ("no row used", blank_pattern()),
        ("a plain note", plain_note()),
        ("a full note", full_note()),
    ] {
        let before = before.expect(START);
        let (mut has_picker, mut has_box) = (false, false);
        for (row, question) in questions(&before) {
            let Some(answer) = opening_answer(&question) else { continue };
            has_picker |= matches!(answer, Answer::Number(_));
            has_box |= matches!(answer, Answer::Text(_));
            let edit = question.answered(&answer);
            let edit = edit.unwrap_or_else(|_| panic!("{start}: OK is refused on {row}"));
            let mut set = before.clone();
            write(&mut set, edit.rows).expect(WRITTEN);
            assert!(set == before, "{start}: {row} has changed the set");
        }
        assert!(has_picker && has_box, "{start}: a picker and a box are asked");
    }
}

#[test]
fn a_number_typed_over_the_one_a_box_shows_is_written() {
    for (row, typed, expected) in TYPED {
        let mut set = plain_note().expect(START);
        let question = act(&set, row, RowAct::Ask, None).and_then(|edit| edit.question);
        let answer = Answer::Text(typed.to_string());
        let edit = question.expect("a box").answered(&answer).expect("a number");
        write(&mut set, edit.rows).expect(WRITTEN);
        let stored = set.pattern(RIFF).and_then(|pattern| value(pattern, row, STEP));
        assert_eq!(stored, Some(&Data::whole(*expected)), "{typed} on {row}");
    }
}
