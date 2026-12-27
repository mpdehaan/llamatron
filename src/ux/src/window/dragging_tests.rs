// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the page shows of a drag and of a row picked up by M, where the cursor then is, and which clicks and keys a
//! place takes: what the window itself decides of them.

use llamatron_core::editing::icon::Icon;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::sidebar_modes::SidebarMode::Patterns;
use llamatron_session::dragging::{DragPlace, LandingKind};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::testing::constants::{BASS, DRUM_GROUP, LEAD, MAIN, SOLO, TUNE};
use llamatron_session::testing::places::Place::{
    self, Cell, Item, NewScene, NewTrack, Row, Scene, Track,
};
use llamatron_session::testing::reads::Read::{Clip, CursorOn, Rows};
use llamatron_session::testing::starts::CaseStart::{self, Arrange, ClipPatterns};
use llamatron_strings::text::labels::PageName;
use llamatron_strings::text::legends::LegendWord;

use crate::description::drag::UiDragLook;
use crate::testing::constants::{ADD_KEY, JUMP_KEY, MOVE_KEY, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::{UiClickCount, UiUserInput};
use crate::window::tests::cases::UiAct::Press;
use crate::window::tests::cases::{reader_after, run_in_window};
use crate::window::tests::choose;

/// A drag as the page shows it: the page it is on, the place it came from and the one it is over; its look, its icon
/// and its name on the pointer.
type UiDragCase = (CaseStart, Place, Place, fn() -> UiDragLook, Option<Icon>, &'static str);

const ITS_BOX: fn() -> UiDragLook = || UiDragLook::AsItsBox;
const ITS_NAME: fn() -> UiDragLook = || UiDragLook::Named;
const A_CLIP: fn() -> UiDragLook = || UiDragLook::AsAClip { picture: Some(SOLO.to_string()) };
const DRAGS: &[UiDragCase] = &[
    (Arrange, Scene(1), Scene(3), ITS_BOX, None, "scene-1"),
    (Arrange, Track(1), Track(3), ITS_BOX, Some(Icon::Keyboard), MAIN),
    (Arrange, Cell(1, 1), Cell(3, 1), ITS_BOX, None, TUNE),
    (Arrange, Item(Patterns, SOLO), Cell(1, 1), A_CLIP, Some(Icon::Keyboard), SOLO),
    (ClipPatterns, Row(BASS), Row(LEAD), ITS_NAME, None, BASS),
];
/// Where solo, dragged from the sidebar, is let go, and where the cursor then is.
const DROPS: &[(CaseStart, Place, Place)] = &[
    (Arrange, NewTrack, Cell(4, 1)),
    (ClipPatterns, Row(BASS), Row(SOLO)),
    (Arrange, Place::Group(DRUM_GROUP), Item(Patterns, SOLO)),
];
/// How many patterns main1's first clip has after its first, and all of them once its first is moved down one row.
const MORE_PATTERNS: usize = 2;
const MOVED: &[&str] = &[BASS, TUNE, LEAD];

/// A place of the page or of the sidebar's list as the cursor is on it.
fn focus(reader: &UiDescriptionReader, place: Place) -> Focus {
    match place.focus(&reader.window().session).expect("the tests' set has the place") {
        DragPlace::Page(focus) | DragPlace::Sidebar(focus) => focus,
    }
}

/// The window on the page of a start, the sidebar showing the patterns, a thing dragged from its place over another; the
/// step that lets it go there.
fn dragged(start: CaseStart, from: Place, onto: Place) -> (UiDescriptionReader, UiUserInput) {
    let mut reader = reader_after(start, &[]);
    assert!(reader.click_mode(PageName::PATTERNS));
    let onto = focus(&reader, onto);
    let letting_go = match from {
        Item(_, name) => reader.carry(name, &onto),
        _ => reader.carry_place(&focus(&reader, from), &onto),
    };
    (reader, letting_go.expect("both places are shown"))
}

#[test]
fn a_drag_shows_what_is_dragged_and_where_it_came_from_and_would_land() {
    for (start, from, onto, look, icon, name) in DRAGS {
        let (reader, _) = dragged(*start, *from, *onto);
        let drag = reader.dragged().map(|drag| (drag.look.clone(), drag.icon, drag.name.as_str()));
        assert_eq!(drag, Some((look(), *icon, *name)));
        assert_eq!(reader.drag_from(), Some(focus(&reader, *from)), "{from:?}");
        assert_eq!(reader.landing().map(|(place, _)| place), Some(focus(&reader, *onto)));
    }
}

#[test]
fn the_cursor_is_on_what_was_let_go() {
    for (start, onto, cursor) in DROPS {
        let (mut reader, letting_go) = dragged(*start, Item(Patterns, SOLO), *onto);
        reader.send(letting_go);
        let cursors = [reader.cursor(), reader.sidebar_cursor()];
        assert!(cursors.contains(&Some(focus(&reader, *cursor))), "{cursor:?} in {cursors:?}");
    }
}

#[test]
fn a_pattern_over_a_clips_play_button_lands_on_the_clip() {
    let (mut reader, _) = dragged(Arrange, Item(Patterns, SOLO), Scene(1));
    reader.press(Key::Escape);
    reader.carry_onto_play_button(SOLO, MAIN, "scene-1").expect("the clip is shown");
    assert_eq!(reader.landing(), Some((focus(&reader, Cell(1, 1)), LandingKind::Onto)));
}

#[test]
fn a_click_on_a_cell_of_the_row_that_adds_a_scene_puts_no_cursor_there() {
    let mut reader = reader_after(Arrange, &[]);
    let cell = focus(&reader, NewScene(1));
    assert!(reader.click_place(&cell, UiClickCount::Single));
    assert_ne!(reader.cursor(), Some(cell));
}

#[test]
fn copy_and_paste_act_on_the_clip_a_click_chose() {
    let mut reader = reader_after(Arrange, &[]);
    for (scene, action) in [("scene-1", Command::Copy), ("scene-3", Command::Paste)] {
        assert!(reader.click_cell(MAIN, scene, UiClickCount::Single));
        reader.send(choose(action));
    }
    let pasted = reader.clip(MAIN, "scene-3").map(|clip| clip.more_patterns.clone());
    assert_eq!(pasted, Some(format!("+{MORE_PATTERNS}")), "the cell shows the first's name alone");
}

/// One case of the keys that move a clip's pattern; the session's tests have the rest.
#[test]
fn m_and_the_arrows_move_a_clips_pattern_and_enter_drops_it() {
    run_in_window(&[(
        ClipPatterns,
        &[Press(MOVE_KEY), Press(Key::Down), Press(Key::Enter)],
        &[Rows(MOVED), Clip(1, 1, MOVED), CursorOn(Row(TUNE))],
    )]);
}

#[test]
fn a_picked_up_pattern_takes_no_key_or_button_but_its_own_and_carry_drop_and_a_click_move_it() {
    let mut reader = reader_after(ClipPatterns, &[Press(MOVE_KEY)]);
    let titles: Vec<&str> = reader.legend_entries().into_iter().map(|(_, title)| title).collect();
    assert_eq!(titles, [LegendWord::CARRY, LegendWord::DROP]);
    assert!(reader.click_legend(LegendWord::CARRY));
    let set = reader.window().session.document.setlist().clone();
    let others = [Key::Space, Key::Backspace, Key::Tab, Key::Left, Key::Home, ADD_KEY, UNDO_KEY];
    for key in others.into_iter().chain([JUMP_KEY]) {
        reader.press(key);
        assert!(!reader.is_subwindow_open() && reader.listed_rows() == MOVED, "{key:?}");
    }
    for region in [KeyRegion::PageButtons, KeyRegion::Foot] {
        let buttons: Vec<_> = reader.buttons(region).iter().map(|button| button.action).collect();
        for button in buttons {
            reader.click_button(region, button);
            assert!(!reader.is_subwindow_open() && reader.listed_rows() == MOVED, "{button:?}");
        }
    }
    assert_eq!(*reader.window().session.document.setlist(), set, "the set stays as it was");
    assert!(reader.click(LEAD, UiClickCount::Single));
    let played = Clip(1, 1, MOVED).found(&reader.window().session);
    assert!(played.is_expected, "a click drops it: {}", played.shown);
}
