// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The steps' rows: what a draw's row shows, and which cells are drawn blocked.

use llamatron_document::testing::sets::read_set;
use llamatron_document::testing::test_names;
use llamatron_document::Document;
use llamatron_model::file::constants::file_format::DRAW_NOTE_ROWS;
use llamatron_model::objects::pattern::rows::RowKind;
use llamatron_model::pages::pattern_rows::edits::{RowAct, RowCell};
use llamatron_model::pages::pattern_rows::RowName;
use llamatron_strings::text::marks;

use crate::pattern_page::{PatternPage, PatternView};

/// A set's tune, as its page reads it.
fn tune_page<'a>(document: &'a Document, view: &'a PatternView) -> PatternPage<'a> {
    PatternPage { document, name: test_names::TUNE, view, opened_track: None }
}

#[test]
fn a_draws_row_shows_what_each_step_does() {
    let document = Document::new(read_set("pages/draw_uses.yml"), None);
    let view = PatternView::default();
    let rows = tune_page(&document, &view).rows();
    let row = DRAW_NOTE_ROWS[0].1;
    let visible_step_count = 4;
    let shown: Vec<String> =
        (0..visible_step_count).map(|step| rows.shown_value(row, step)).collect();
    let expected = [
        marks::MSG_REGISTER_ADDS,
        marks::MSG_REGISTER_SUBTRACTS,
        marks::MSG_TOGGLE_OFF,
        marks::MSG_REGISTER_ADDS,
    ];
    assert_eq!(shown, expected);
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

/// On every row of every section, on a note's step and a rest's, with a chord and without, a cell is drawn blocked
/// exactly where no key acts on it.
#[test]
fn a_cell_is_drawn_blocked_exactly_where_no_key_acts_on_it() {
    let document = Document::new(read_set("pages/steps_of_every_kind.yml"), None);
    let view = PatternView::default();
    let page = tune_page(&document, &view);
    let rows = page.rows();
    let mut checked_kinds = Vec::new();
    for row in rows.every_row() {
        let RowName::Row(name) = row else { continue };
        for step in 0..page.step_count() {
            let place = RowCell { row: name, step };
            let is_offered = EVERY_ACT.iter().any(|act| rows.offers(*act, place));
            let is_blocked = rows.blocked(name, step);
            assert_eq!(
                is_blocked, !is_offered,
                "{name} at step {step}: blocked {is_blocked}, a key acts {is_offered}"
            );
            checked_kinds.push((RowKind::of(name), rows.is_note(step)));
        }
    }
    let is_checked = |kind, is_note| checked_kinds.contains(&(kind, is_note));
    assert!(
        is_checked(RowKind::Toggle, true) && is_checked(RowKind::Octave, false),
        "the walk reaches every kind"
    );
}
