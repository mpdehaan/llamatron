// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of `rows_view`.

use llamatron_names::{spec, test_names};
use llamatron_strings::marks;

use super::*;
use crate::keybindings::StatementRow;
use crate::keys::shown::KeyItem;

/// A Use Draws row shows each step's use of its draw: + for adding, - for subtracting, off for neither, and + for an
/// older file's true.
#[test]
fn a_use_draws_row_shows_what_each_step_does() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/draw_uses.yml");
    let text = std::fs::read_to_string(path).expect("the scenario's set is there");
    let setlist = Setlist::read_text(&text).expect("the scenario's set is valid");
    let song = setlist.get_song(spec::SONG).expect("the song");
    let pattern = setlist.get_pattern(spec::TUNE).expect("the pattern");
    let open = OpenHeadings::default();
    let middle_octave = 4;
    let rows = Rows {
        setlist: &setlist,
        song,
        pattern,
        name: spec::TUNE.to_string(),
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
    let shown: Vec<String> = (0..visible_step_count)
        .map(|step| rows.cell_text(row, step))
        .collect();
    let expected = [
        marks::MSG_REGISTER_ADDS,
        marks::MSG_REGISTER_SUBTRACTS,
        marks::MSG_TOGGLE_OFF,
        marks::MSG_REGISTER_ADDS,
    ];
    assert_eq!(shown, expected);
}

/// The scenario: a pattern whose every step mutes when draw BD is below 2.
fn mute_statements() -> Setlist {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/mute_statements.yml");
    let text = std::fs::read_to_string(path).expect("the scenario's set is there");
    Setlist::read_text(&text).expect("the scenario's set is valid")
}

/// What ENTER on a row asks at the first step, through the rows the pattern editor shows.
fn asked_on(setlist: &Setlist, row: &str) -> StatementAsking {
    let song = setlist.get_song(spec::SONG).expect("the song");
    let pattern = setlist.get_pattern(spec::TUNE).expect("the pattern");
    let open = OpenHeadings::default();
    let middle_octave = 4;
    let rows = Rows {
        setlist,
        song,
        pattern,
        name: spec::TUNE.to_string(),
        scale: Some(test_names::C_MAJOR.to_string()),
        open: &open,
        gauge_rows: 0,
        default_octave: middle_octave,
        keyswitch_slots: Vec::new(),
        slot_names: Vec::new(),
        keyswitch_hint: String::new(),
    };
    let item = KeyItem::of(&StatementRow::CLASS, &StatementRow::CHOOSE);
    let pressed = RowKey {
        item: &item,
        key: llamatron_names::keys::ENTER,
        typed: "",
    };
    let first_step = 0;
    let edit = rows.edit(row, first_step, &pressed);
    let Some(RowAsking::Statement(asking)) = edit.asking else {
        panic!("ENTER on {row} asks nothing");
    };
    asking
}

/// ENTER on the row of the draw tested opens a picker of no draw and every draw, on the one held, and the draw
/// chosen there takes the statement's place while its operator and number stay.
#[test]
fn enter_on_the_draw_tested_picks_among_the_draws() {
    let setlist = mute_statements();
    let asking = asked_on(&setlist, Row::MUTE_C1);
    let mut expected = vec![marks::MSG_NONE_SHOWN.to_string()];
    expected.extend(DRAW_NAMES.iter().map(|name| name.to_string()));
    assert_eq!(asking.shown_choices(), expected);
    let held = DRAW_NAMES[1];
    assert_eq!(asking.shown_choices()[asking.current_place()], held);
    let chosen = DRAW_NAMES[0];
    let edit = asking.change.given(Some(Data::text(chosen)));
    let Some((_, Some(statement))) = edit.statement else {
        panic!("the choice gives no statement");
    };
    let part = |name: &str| statement.get(name).cloned();
    let below = "<";
    let number = 2;
    assert_eq!(
        part(file_format::StatementPart::REGISTER),
        Some(Data::text(chosen))
    );
    assert_eq!(
        part(file_format::StatementPart::OPERATOR),
        Some(Data::text(below))
    );
    assert_eq!(
        part(file_format::StatementPart::VALUE),
        Some(Data::whole(number))
    );
}

/// ENTER on the row of the statement's number asks for a number, showing the one held, and the number typed takes
/// its place.
#[test]
fn enter_on_a_number_part_asks_for_the_number() {
    let setlist = mute_statements();
    let asking = asked_on(&setlist, Row::MUTE_C3);
    let held = 2;
    assert!(asking.choices.is_none());
    assert_eq!(asking.current_text(), held.to_string());
    let typed = 5;
    let edit = asking.change.given(Some(Data::whole(typed)));
    let Some((_, Some(statement))) = edit.statement else {
        panic!("the number gives no statement");
    };
    let value = statement.get(file_format::StatementPart::VALUE).cloned();
    assert_eq!(value, Some(Data::whole(typed)));
}
