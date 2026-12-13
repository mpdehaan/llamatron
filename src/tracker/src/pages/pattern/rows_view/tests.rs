// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests the rows view.

use llamatron_core::data::Data;
use llamatron_model::file::constants::file_format;
use llamatron_model::file::constants::file_format::{PatternRowWords, DRAW_NAMES, DRAW_NOTE_ROWS};
use llamatron_model::objects::setlist::Setlist;
use llamatron_session::constants::spec;
use llamatron_session::drawing::open_headings::OpenHeadings;

use super::*;
use crate::keybindings::StatementRow;
use crate::keys::shown::KeyItem;
use crate::prelude::*;
use crate::testing::sets::read_set;
use crate::testing::test_names;

#[test]
fn a_use_draws_row_shows_what_each_step_does() {
    let setlist = read_set("pages/draw_uses.yml");
    let song = setlist.song(spec::SONG).expect("the song");
    let pattern = setlist.pattern(test_names::TUNE).expect("the pattern");
    let open = OpenHeadings::default();
    let middle_octave = 4;
    let rows = RowsViewInputs {
        setlist: &setlist,
        song,
        pattern,
        name: test_names::TUNE.to_string(),
        scale: Some(test_names::C_MAJOR.to_string()),
        open: &open,
        gauge_rows: 0,
        default_octave: middle_octave,
        keyswitch_slots: Vec::new(),
        slot_names: Vec::new(),
        keyswitch_hint: String::new(),
    };
    let row = DRAW_NOTE_ROWS[0].1;
    let visible_step_count = 4;
    let shown: Vec<String> =
        (0..visible_step_count).map(|step| rows.cell_text(row, step)).collect();
    let expected = [
        marks::MSG_REGISTER_ADDS,
        marks::MSG_REGISTER_SUBTRACTS,
        marks::MSG_TOGGLE_OFF,
        marks::MSG_REGISTER_ADDS,
    ];
    assert_eq!(shown, expected);
}

fn mute_statements() -> Setlist {
    read_set("pages/mute_statements.yml")
}

fn asked_on(setlist: &Setlist, row: &str) -> StatementQuestion {
    let song = setlist.song(spec::SONG).expect("the song");
    let pattern = setlist.pattern(test_names::TUNE).expect("the pattern");
    let open = OpenHeadings::default();
    let middle_octave = 4;
    let rows = RowsViewInputs {
        setlist,
        song,
        pattern,
        name: test_names::TUNE.to_string(),
        scale: Some(test_names::C_MAJOR.to_string()),
        open: &open,
        gauge_rows: 0,
        default_octave: middle_octave,
        keyswitch_slots: Vec::new(),
        slot_names: Vec::new(),
        keyswitch_hint: String::new(),
    };
    let item = KeyItem::of(&StatementRow::CLASS, &StatementRow::CHOOSE);
    let pressed = RowKeyPress { item: &item, key: crate::keys::constants::keys::ENTER, typed: "" };
    let first_step = 0;
    let edit = RowKeys { rows }.edit(row, first_step, &pressed);
    let Some(RowQuestion::Statement(question)) = edit.question else {
        panic!("ENTER on {row} asks nothing");
    };
    question
}

#[test]
fn enter_on_the_draw_tested_picks_among_the_draws() {
    let setlist = mute_statements();
    let question = asked_on(&setlist, PatternRowWords::MUTE_C1);
    let mut expected = vec![marks::MSG_NONE_SHOWN.to_string()];
    expected.extend(DRAW_NAMES.iter().map(|name| name.to_string()));
    assert_eq!(question.shown_choices(), expected);
    let held = DRAW_NAMES[1];
    assert_eq!(question.shown_choices()[question.current_place()], held);
    let chosen = DRAW_NAMES[0];
    let edit = question.change.with_value(Some(Data::text(chosen)));
    let Some((_, Some(statement))) = edit.statement else {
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
    let setlist = mute_statements();
    let question = asked_on(&setlist, PatternRowWords::MUTE_C3);
    let held = 2;
    assert!(question.choices.is_none());
    assert_eq!(question.current_text(), held.to_string());
    let typed = 5;
    let edit = question.change.with_value(Some(Data::whole(typed)));
    let Some((_, Some(statement))) = edit.statement else {
        panic!("the number gives no statement");
    };
    let value = statement.get(file_format::StatementPart::VALUE).cloned();
    assert_eq!(value, Some(Data::whole(typed)));
}
