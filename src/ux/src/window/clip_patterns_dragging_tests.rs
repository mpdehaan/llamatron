// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The mouse and the keys that move a row on a clip's patterns, the first column of its Settings, as a person uses them: a pattern dragged from the sidebar goes in where it is let go,
//! and a row dragged along the list moves there, the bar showing where while it is carried; M picks up a row, which Up
//! and Down carry, ENTER dropping it and ESC putting it back, or a click on the legend's carry and drop; each drop one
//! undo step.

use std::path::Path;

use llamatron_document::Document;
use llamatron_model::addresses::ClipRef;
use llamatron_model::commands::command::Command;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_model::pages::lists::ListRowId;
use llamatron_session::dragging::LandingKind;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::page_address::PageAddress;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::set_session::SetSession;
use llamatron_strings::text::labels::{PageName, MSG_USER_TAB};
use llamatron_strings::text::legends::LegendWord;
use llamatron_strings::text::window::ActionTitle;

use crate::testing::constants::{
    ADD_KEY, JUMP_KEY, KIT_ON_MELODIC_REFUSED, KIT_TRACK, MOVE_KEY, TEST_SCENE, TEST_SET,
    TEST_TRACK, UNDO_KEY,
};
use crate::testing::live_pages::with_every_generator;
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiChosenAction, UiClickCount, UiUserInput};
use crate::window::UiWindow;

/// How many rows the tests' clip's list holds for a row to move past another on its way down or up.
const ROWS_TO_MOVE_ALONG: usize = 3;
/// The legend's entries while a row is picked up: carry and drop.
const CARRYING_ENTRIES: usize = 2;

/// The rows of the page's list, the row that adds one left out.
fn listed(reader: &UiDescriptionReader) -> Vec<String> {
    let rows = reader.details().and_then(|page| page.list().cloned()).map(|list| list.rows);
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

/// The reader on the tests' clip's page, which opens on the Settings that list its patterns, the sidebar showing the
/// patterns; the patterns of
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

/// A clip of several patterns with no name of its own shows its first pattern's name on Arrange, and beside it how many
/// more it plays, apart from the name so that a narrow cell cuts the name alone.
#[test]
fn a_clip_of_several_patterns_shows_on_arrange_how_many_it_plays_after_its_first() {
    let (mut reader, rows) = on_clip_of_several_patterns();
    reader.press(Key::Escape);
    let clip = reader.clip(TEST_TRACK, TEST_SCENE).expect("Arrange shows the tests' clip");
    assert_eq!(clip.name, rows[0]);
    assert_eq!(clip.more_patterns, format!("+{}", rows.len() - 1));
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

/// The patterns the set holds for the clip whose page is open, in their order.
fn stored(reader: &UiDescriptionReader) -> Vec<String> {
    let window = reader.window();
    let &PageAddress::Clip { track, scene } = window.page_address() else {
        panic!("a clip's page is open");
    };
    let song = window.session.document.song();
    let scene = song.scene_index(scene).expect("the clip's scene");
    ClipRef { scene, track }.patterns(song).expect("the clip's patterns")
}

/// The reader on the tests' clip's several patterns, the first picked up by M; its rows before.
fn on_picked_up_row() -> (UiDescriptionReader, Vec<String>) {
    let (mut reader, before) = on_clip_of_several_patterns();
    assert!(reader.click(&before[0], UiClickCount::Single));
    reader.press(MOVE_KEY);
    (reader, before)
}

/// M picks up the pattern under the cursor, and each Down and Up shows its row a place further, stopping at either end,
/// the clip playing them as before until ENTER drops it there, one undo step; the legend and F1's list name M, then
/// the arrows and ENTER (4012).
#[test]
fn m_picks_up_a_clips_pattern_which_the_arrows_carry_and_enter_drops() {
    let (mut reader, before) = on_clip_of_several_patterns();
    let first = before[0].clone();
    let count = before.len();
    assert!(reader.click(&first, UiClickCount::Single));
    let named = |reader: &UiDescriptionReader, title: &str| {
        reader.legend_entries().iter().any(|(_, each)| *each == title)
    };
    assert!(named(&reader, ActionTitle::MOVE_ROW), "the legend names M");
    reader.press(MOVE_KEY);
    assert!(named(&reader, LegendWord::CARRY) && named(&reader, LegendWord::DROP));
    assert_eq!(reader.legend_entries().len(), CARRYING_ENTRIES, "it names these alone");
    for place in (1..count).chain([count - 1]) {
        reader.press(Key::Down);
        let mut shown = before[1..].to_vec();
        shown.insert(place, first.clone());
        assert_eq!(listed(&reader), shown, "Down shows the row a place down");
        assert_eq!(reader.cursor(), Some(row(&first)), "the cursor on the row");
        assert_eq!(stored(&reader), before, "the clip plays them as before");
    }
    reader.press(Key::Up);
    let carried = listed(&reader);
    reader.press(Key::Enter);
    assert_eq!((stored(&reader), listed(&reader)), (carried.clone(), carried), "ENTER drops it");
    assert_eq!(reader.cursor(), Some(row(&first)), "the cursor on the row dropped");
    undo(&mut reader);
    assert_eq!(stored(&reader), before, "one undo step");
}

/// ESC puts a picked-up pattern back where it came from, the clip's page still open and no undo step made.
#[test]
fn esc_puts_a_picked_up_pattern_back() {
    let (mut reader, before) = on_picked_up_row();
    let revision = reader.window().session.document.revision();
    reader.press(Key::Down);
    reader.press(Key::Escape);
    assert_eq!((listed(&reader), stored(&reader)), (before.clone(), before.clone()));
    assert_eq!(reader.cursor(), Some(row(&before[0])), "the cursor on the row put back");
    assert_eq!(reader.window().session.document.revision(), revision, "nothing changed");
    reader.press(Key::Down);
    assert_eq!(listed(&reader), before, "Down moves the cursor again");
}

/// While a pattern is picked up no key but its own changes the clip, the page or the set; a click leaves it where the
/// arrows carried it.
#[test]
fn a_picked_up_pattern_takes_only_its_own_keys_and_a_click_drops_it() {
    let (mut reader, before) = on_picked_up_row();
    reader.press(Key::Down);
    let carried = listed(&reader);
    let address = reader.window().page_address().clone();
    let revision = reader.window().session.document.revision();
    for key in [
        Key::Space,
        Key::Backspace,
        Key::Tab,
        Key::Left,
        Key::Right,
        Key::Home,
        ADD_KEY,
        UNDO_KEY,
        JUMP_KEY,
    ] {
        reader.press(key);
        assert_eq!(listed(&reader), carried, "{key:?}");
        assert_eq!(*reader.window().page_address(), address, "{key:?}");
        assert_eq!(reader.window().session.document.revision(), revision, "{key:?}");
        assert!(!reader.is_subwindow_open(), "{key:?}");
    }
    let last = before.last().expect("the clip plays patterns");
    assert!(reader.click(last, UiClickCount::Single));
    assert_eq!(stored(&reader), carried, "a click drops it where it stands");
}

/// While a pattern is picked up a click on "carry" in the legend moves it a place down, as Down does, still picked up,
/// a click on another of the page's or the sidebar's buttons does nothing, as its key does, and a click on "drop"
/// drops it.
#[test]
fn a_click_on_carry_in_the_legend_moves_a_picked_up_pattern_and_one_on_drop_drops_it() {
    let (mut clicked, before) = on_picked_up_row();
    let (mut pressed, _) = on_picked_up_row();
    for place in 1..before.len() {
        assert!(clicked.click_legend(LegendWord::CARRY), "the legend offers carry");
        pressed.press(Key::Down);
        assert_eq!(listed(&clicked), listed(&pressed), "a click shows it at place {place}");
        assert_eq!(listed(&clicked).get(place), before.first(), "a place down");
        assert_eq!(stored(&clicked), before, "the clip plays them as before");
    }
    let carried = listed(&clicked);
    let buttons = clicked.details().map(|page| page.buttons.clone()).unwrap_or_default();
    let foot = clicked.sidebar().map(|sidebar| sidebar.buttons.clone()).unwrap_or_default();
    assert!(!buttons.is_empty() && !foot.is_empty(), "the page and the sidebar have buttons");
    let in_page = buttons.iter().map(|button| (KeyRegion::Page, button.action));
    let at_foot = foot.iter().map(|button| (KeyRegion::List, button.action));
    for (region, command) in in_page.chain(at_foot) {
        clicked.click_button(region, command);
        assert_eq!((stored(&clicked), listed(&clicked)), (before.clone(), carried.clone()));
        assert!(!clicked.is_subwindow_open(), "{command:?} does nothing");
    }
    assert!(clicked.click_legend(LegendWord::DROP), "the legend offers drop");
    assert_eq!(stored(&clicked), carried, "drop drops it where it stands");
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
