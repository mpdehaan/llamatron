// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The steps' rows: what a draw's row shows, and what ENTER on a statement's part asks and writes.

use llamatron_core::data::Data;
use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names;
use llamatron_document::Document;
use llamatron_drawing::pattern::steps::StepsGrid;
use llamatron_model::commands::prompt::{Answer, Prompt};
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{PatternRowWords, DRAW_NAMES, DRAW_NOTE_ROWS};
use llamatron_model::pages::pattern_rows::RowName;
use llamatron_strings::text::marks;

use super::*;
use crate::pattern_page::rows::statements::StatementQuestion;
use crate::pattern_page::{PatternPage, PatternView};

/// A set's tune, as its page reads it.
fn tune_page<'a>(document: &'a Document, view: &'a PatternView) -> PatternPage<'a> {
    PatternPage { document, name: test_names::TUNE, opened_track: None, view }
}

#[test]
fn a_use_draws_row_shows_what_each_step_does() {
    let document = Document::new(read_set("pages/draw_uses.yml"), None);
    let view = PatternView::default();
    let rows = tune_page(&document, &view).rows();
    let row = DRAW_NOTE_ROWS[0].1;
    let visible_step_count = 4;
    let shown: Vec<String> = (0..visible_step_count)
        .map(|step| StepsGrid { rows: &rows }.cell_text(row, step))
        .collect();
    let expected = [
        marks::MSG_REGISTER_ADDS,
        marks::MSG_REGISTER_SUBTRACTS,
        marks::MSG_TOGGLE_OFF,
        marks::MSG_REGISTER_ADDS,
    ];
    assert_eq!(shown, expected);
}

fn mute_statements() -> Document {
    Document::new(read_set("pages/mute_statements.yml"), None)
}

fn asked_on(document: &Document, row: &str) -> StatementQuestion {
    let view = PatternView::default();
    let rows = tune_page(document, &view).rows();
    let pressed = RowInput { act: RowAct::Choose, key: Key::Enter, typed: "" };
    let first_step = 0;
    let edit = RowKeys { rows }.edit(RowCell { row, step: first_step }, &pressed);
    let Some(RowQuestion::Statement(question)) = edit.question else {
        panic!("ENTER on {row} asks nothing");
    };
    question
}

#[test]
fn enter_on_the_draw_tested_picks_among_the_draws() {
    let document = mute_statements();
    let question = asked_on(&document, PatternRowWords::MUTE_C1);
    let mut expected = vec![marks::MSG_NONE_SHOWN.to_string()];
    expected.extend(DRAW_NAMES.iter().map(|name| name.to_string()));
    assert_eq!(question.shown_choices(), expected);
    let held = DRAW_NAMES[1];
    assert_eq!(question.shown_choices()[question.current_place()], held);
    let chosen = DRAW_NAMES[0];
    let edit = question.change.with_value(Some(Data::text(chosen)));
    let Some((_, Some(statement))) = edit.rows.statement else {
        panic!("the choice gives no statement");
    };
    let part = |name: &str| statement.get(name).cloned();
    let below = "<";
    let number = 2;
    assert_eq!(part(file_format::StatementPart::REGISTER), Some(Data::text(chosen)));
    assert_eq!(part(file_format::StatementPart::OPERATOR), Some(Data::text(below)));
    assert_eq!(part(file_format::StatementPart::VALUE), Some(Data::whole(number)));
}

#[test]
fn enter_on_a_number_part_asks_for_the_number() {
    let document = mute_statements();
    let question = asked_on(&document, PatternRowWords::MUTE_C3);
    let held = 2;
    assert!(question.choices.is_none());
    assert_eq!(question.current_text(), held.to_string());
    let typed = 5;
    let edit = question.change.with_value(Some(Data::whole(typed)));
    let Some((_, Some(statement))) = edit.rows.statement else {
        panic!("the number gives no statement");
    };
    let value = statement.get(file_format::StatementPart::VALUE).cloned();
    assert_eq!(value, Some(Data::whole(typed)));
}

/// A statement's part with choices is asked as a choice on its own, choosing a row writing it; a part typed is asked in
/// a box holding it, a text that is no number refused.
#[test]
fn a_statements_part_is_asked_as_a_choice_or_in_a_box_and_answered_back() {
    let document = mute_statements();
    let chosen = RowQuestion::Statement(asked_on(&document, PatternRowWords::MUTE_C1));
    let Some(Prompt::Choose(choice)) = chosen.prompt() else { panic!("the draw is chosen") };
    let RowQuestion::Statement(statement) = &chosen else { panic!("a statement's question") };
    assert_eq!(choice.current, statement.current_place());
    let first = choice.rows[0].answer.clone();
    assert_eq!(
        chosen.answered(&first).ok().map(|edit| edit.rows.statement),
        Some(statement.chosen(0).rows.statement)
    );
    let typed = RowQuestion::Statement(asked_on(&document, PatternRowWords::MUTE_C3));
    let Some(Prompt::Type(text_box)) = typed.prompt() else { panic!("the number is typed") };
    let held = 2;
    assert_eq!(text_box.first_text, held.to_string());
    let not_a_number = Answer::Text(String::from("5x"));
    assert!(typed.answered(&not_a_number).is_err());
}

/// Every act a key makes on a step's row.
const EVERY_ACT: [RowAct; 10] = [
    RowAct::Less,
    RowAct::More,
    RowAct::Clear,
    RowAct::Toggle,
    RowAct::Note,
    RowAct::PlaceNote,
    RowAct::Digit,
    RowAct::ToggleNote,
    RowAct::Choose,
    RowAct::Ask,
];

/// On every row of every section, on a note's step and a rest's, with a chord and a statement and without, a cell is
/// drawn blocked exactly where no key acts on it, and a cell drawn unset is one a key can set.
#[test]
fn a_cell_is_drawn_blocked_exactly_where_no_key_acts_on_it() {
    let document = Document::new(read_set("pages/steps_of_every_kind.yml"), None);
    let view = PatternView::default();
    let page = tune_page(&document, &view);
    let rows = page.rows();
    let keys = RowKeys { rows: page.rows() };
    let mut checked_kinds = Vec::new();
    for row in rows.every_row() {
        let RowName::Row(name) = row else { continue };
        for step in 0..page.step_count() {
            let place = RowCell { row: name, step };
            let is_offered = EVERY_ACT.iter().any(|act| keys.offers(*act, place));
            let is_blocked = rows.blocked(name, step);
            assert_eq!(
                is_blocked, !is_offered,
                "{name} at step {step}: blocked {is_blocked}, a key acts {is_offered}"
            );
            let shown = StepsGrid { rows: &rows }.cell_text(name, step);
            if !is_blocked && shown == marks::MSG_UNSET_MARK {
                assert!(is_offered, "{name} at step {step} is drawn unset but no key sets it");
            }
            checked_kinds.push((RowKind::of(name), rows.is_note(step)));
        }
    }
    let is_checked = |kind, is_note| checked_kinds.contains(&(kind, is_note));
    assert!(
        is_checked(RowKind::Statement, true) && is_checked(RowKind::Octave, false),
        "the walk reaches every kind"
    );
}
