// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The mouse on a clip's Patterns, as a person uses it: a pattern dragged from the sidebar goes in where it is let go,
//! and a row dragged along the list moves there, the bar showing where while it is carried; each drop one undo step.

use std::path::Path;

use llamatron_document::Document;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_model::pages::lists::ListRowId;
use llamatron_session::dragging::LandingKind;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::labels::{PageName, MSG_PATTERNS_LABEL, MSG_USER_TAB};

use crate::testing::constants::{
    KIT_ON_MELODIC_REFUSED, KIT_TRACK, TEST_SCENE, TEST_SET, TEST_TRACK,
};
use crate::testing::live_pages::with_every_generator;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use crate::window::UiWindow;

/// The key that adds to a page's list.
const ADD_KEY: Key = Key::Character('a');
/// How many rows the tests' clip's list holds for a row to move past another on its way down or up.
const ROWS_TO_MOVE_ALONG: usize = 3;

/// The rows of the page's list, the row that adds one left out.
fn listed(reader: &UiDescriptionReader) -> Vec<String> {
    let rows = reader.details().and_then(|page| page.list.as_ref()).map(|list| list.rows.clone());
    let rows = rows.unwrap_or_default().into_iter().filter(|row| !row.is_new_item);
    rows.map(|row| row.name().to_string()).collect()
}

fn undo(reader: &mut UiDescriptionReader) {
    reader.send(UiUserInput::Action(UiChosenAction { action: Command::Undo }));
}

/// A row of the clip's list, by its pattern's name.
fn row(name: &str) -> Focus {
    Focus::Row(ListRowId::new(name))
}

/// The reader on the tests' clip's page, its Patterns tab shown and the sidebar showing the patterns; the patterns of
/// the clip's track's kind it does not play, and the pattern the kit track's clip plays, by name.
fn on_clips_patterns() -> (UiDescriptionReader, Vec<String>, String) {
    let mut reader = UiDescriptionReader::new();
    let Some(Focus::Clip { track, .. }) = reader.cell(TEST_TRACK, TEST_SCENE) else {
        panic!("Arrange shows the tests' clip");
    };
    let kit = reader.clip(KIT_TRACK, TEST_SCENE).map(|clip| clip.name.clone());
    let kit = kit.expect("the kit track plays on the tests' scene");
    let of_its_kind = patterns_for_track(reader.window().session.document.scope(), track);
    assert!(reader.click_cell(TEST_TRACK, TEST_SCENE, UiClickCount::Double));
    assert!(reader.click(MSG_PATTERNS_LABEL, UiClickCount::Single));
    assert!(reader.click_mode(PageName::PATTERNS));
    let played = listed(&reader);
    let others = of_its_kind.into_iter().filter(|name| !played.contains(name)).collect();
    (reader, others, kit)
}

/// The reader on the tests' clip's Patterns, the patterns of its track's kind it did not play put after its own, one by
/// one, until it plays enough to move a row along; its rows.
fn on_clip_of_several_patterns() -> (UiDescriptionReader, Vec<String>) {
    let (mut reader, others, _) = on_clips_patterns();
    for other in others {
        if listed(&reader).len() >= ROWS_TO_MOVE_ALONG {
            break;
        }
        assert!(reader.drag_onto(&other, &Focus::NewItem));
    }
    let rows = listed(&reader);
    assert!(rows.len() >= ROWS_TO_MOVE_ALONG, "the set has patterns enough of the track's kind");
    (reader, rows)
}

/// A pattern dragged from the sidebar over a row of a clip's Patterns shows the bar before the row, and let go there
/// goes in at the row's place, the cursor on it, one undo step; over "+ Add" the bar stands before it, and let go
/// there the pattern goes in after the last.
#[test]
fn a_pattern_dragged_from_the_sidebar_onto_a_clips_patterns_goes_in_where_it_is_let_go() {
    let (mut reader, others, _) = on_clips_patterns();
    let before = listed(&reader);
    let first = before.first().expect("the clip plays a pattern").clone();
    let dropped = others.first().expect("the set has another pattern of the track's kind").clone();
    let letting_go = reader.carry(&dropped, &row(&first)).expect("both rows are shown");
    assert_eq!(
        reader.landing(),
        Some((row(&first), LandingKind::Before)),
        "the bar before the row"
    );
    reader.send(letting_go);
    assert_eq!(listed(&reader), [vec![dropped.clone()], before.clone()].concat());
    assert_eq!(reader.cursor(), Some(row(&dropped)), "the cursor on the row put in");
    undo(&mut reader);
    assert_eq!(listed(&reader), before, "one undo step");
    let letting_go = reader.carry(&dropped, &Focus::NewItem).expect("both rows are shown");
    assert_eq!(
        reader.landing(),
        Some((Focus::NewItem, LandingKind::Before)),
        "the bar before + Add"
    );
    reader.send(letting_go);
    assert_eq!(listed(&reader), [before, vec![dropped]].concat(), "after the last");
}

/// A row of a clip's Patterns dragged down onto a later row shows its name on the pointer, its row as where it came
/// from and the bar after that row, and let go takes its place, the rows between closing up, the cursor on it, one
/// undo step; onto "+ Add" it goes last.
#[test]
fn a_row_of_a_clips_patterns_dragged_down_takes_the_place_of_the_row_it_is_let_go_on() {
    let (mut reader, before) = on_clip_of_several_patterns();
    let (first, last) = (before[0].clone(), before[before.len() - 1].clone());
    let letting_go = reader.carry(&first, &row(&last)).expect("both rows are shown");
    let label = reader.dragged().map(|drag| (drag.icon, drag.name.clone()));
    assert_eq!(label, Some((None, first.clone())), "the label is the row's name");
    assert_eq!(reader.drag_from(), Some(row(&first)));
    assert_eq!(reader.landing(), Some((row(&last), LandingKind::After)), "the bar after the row");
    reader.send(letting_go);
    assert_eq!(listed(&reader), [&before[1..], &before[..1]].concat());
    assert_eq!(reader.cursor(), Some(row(&first)), "the cursor on the row moved");
    undo(&mut reader);
    assert_eq!(listed(&reader), before, "one undo step");
    assert!(reader.drag_onto(&first, &Focus::NewItem));
    assert_eq!(listed(&reader), [&before[1..], &before[..1]].concat(), "onto + Add it goes last");
}

/// A row of a clip's Patterns dragged up onto an earlier row shows the bar before that row, and let go takes its place.
#[test]
fn a_row_of_a_clips_patterns_dragged_up_takes_the_place_of_the_row_it_is_let_go_on() {
    let (mut reader, before) = on_clip_of_several_patterns();
    let at_last = before.len() - 1;
    let (first, last) = (before[0].clone(), before[at_last].clone());
    let letting_go = reader.carry(&last, &row(&first)).expect("both rows are shown");
    assert_eq!(
        reader.landing(),
        Some((row(&first), LandingKind::Before)),
        "the bar before the row"
    );
    reader.send(letting_go);
    assert_eq!(listed(&reader), [&before[at_last..], &before[..at_last]].concat());
}

/// The kit track's pattern dragged over a melodic clip's Patterns shows nothing where it would land, and let go there
/// is refused, saying why, the list unchanged.
#[test]
fn a_pattern_of_the_other_kind_dragged_onto_a_clips_patterns_is_refused() {
    let (mut reader, _, kit) = on_clips_patterns();
    let before = listed(&reader);
    let first = before.first().expect("the clip plays a pattern").clone();
    let letting_go = reader.carry(&kit, &row(&first)).expect("both rows are shown");
    assert!(
        reader.dragged().is_some_and(|drag| drag.landing.is_none()),
        "nothing shows where it cannot land"
    );
    reader.send(letting_go);
    assert_eq!(listed(&reader), before, "nothing put in");
    let status = reader.status().expect("the status says why");
    assert_eq!((status.is_refusal, status.text.as_str()), (true, KIT_ON_MELODIC_REFUSED));
}

/// ESC while a row of a clip's Patterns is dragged puts it back: the drag gone, and letting go after moves nothing.
#[test]
fn escape_puts_a_dragged_row_of_a_clips_patterns_back_and_letting_go_after_moves_nothing() {
    let (mut reader, before) = on_clip_of_several_patterns();
    let (first, last) = (before[0].clone(), before[before.len() - 1].clone());
    let letting_go = reader.carry(&first, &row(&last)).expect("both rows are shown");
    assert!(reader.dragged().is_some(), "the drag is under way");
    reader.press(Key::Escape);
    assert!(reader.dragged().is_none(), "ESC puts the drag back");
    reader.send(letting_go);
    assert_eq!(listed(&reader), before, "letting go after ESC moves nothing");
    assert!(reader.details().is_some(), "the clip's page stays shown");
}

/// A row of a track's More Generators, whose rows do not move, carries nothing when dragged.
#[test]
fn a_row_of_more_generators_dragged_carries_nothing() {
    let document = Document::open(Path::new(TEST_SET)).expect("the tests' set opens");
    let window = UiWindow::new(SetSession::new(with_every_generator(document)));
    let mut reader = UiDescriptionReader::of(window);
    assert!(reader.click(TEST_TRACK, UiClickCount::Double));
    assert!(reader.click(MSG_USER_TAB, UiClickCount::Single));
    reader.press(ADD_KEY);
    let offered = reader.subwindow_rows();
    let chosen = offered.first().expect("the set has a generator").clone();
    assert!(reader.click_subwindow_row(&chosen));
    let listed_row = listed(&reader).first().expect("a generator listed").clone();
    reader.carry(&listed_row, &Focus::NewItem).expect("both rows are shown");
    assert!(reader.dragged().is_none(), "nothing is carried");
}
