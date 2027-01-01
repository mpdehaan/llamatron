// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the page shows of a drag and of a row picked up by M, where the cursor then is, and which clicks and keys a
//! place takes: what the window itself decides of them.

use llamatron_core::editing::icon::Icon;
use llamatron_model::commands::command::Command;
use llamatron_model::pages::lists::ListRowId;
use llamatron_model::pages::sidebar_modes::SidebarMode::Scales;
use llamatron_session::dragging::{DragPlace, LandingKind};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::KeyRegion;
use llamatron_session::testing::constants::{BASS, LEAD, MAIN, TUNE};
use llamatron_session::testing::places::Place::{self, Cell, Item, NewScene, Row, Scene, Track};
use llamatron_session::testing::reads::Read::{Clip, CursorOn, Rows};
use llamatron_session::testing::starts::CaseStart::{self, Arrange, ClipPatterns};
use llamatron_strings::text::labels::PageName;
use llamatron_strings::text::legends::LegendWord;
use llamatron_strings::text::window::ActionTitle;

use crate::description::drag::UiDragLook;
use crate::testing::constants::{ADD_KEY, JUMP_KEY, MOVE_KEY, UNDO_KEY};
use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::tests::cases::UiAct::Press;
use crate::window::tests::cases::{reader_after, run_in_window};
use crate::window::tests::choose;

/// A drag as the page shows it: the page it is on, the place it came from and the one it is over; its look, its icon
/// and its name on the pointer.
type UiDragCase = (CaseStart, Place, Place, UiDragLook, Option<Icon>, &'static str);

const DRAGS: &[UiDragCase] = &[
    (Arrange, Scene(1), Scene(3), UiDragLook::AsItsBox, None, "scene-1"),
    (Arrange, Track(1), Track(3), UiDragLook::AsItsBox, Some(Icon::Keyboard), MAIN),
    (Arrange, Cell(1, 1), Cell(3, 1), UiDragLook::AsItsBox, None, TUNE),
    (Arrange, Item(Scales, SCALE), Cell(1, 1), UiDragLook::AsAClip, Some(Scales.icon()), SCALE),
    (ClipPatterns, Row(BASS), Row(LEAD), UiDragLook::Named, None, BASS),
];
/// A thing dragged from its place, where it is let go, and where the cursor then is.
const DROPS: &[(CaseStart, Place, Place, Place)] = &[
    (Arrange, Cell(1, 1), Cell(3, 1), Cell(3, 1)),
    (ClipPatterns, Row(BASS), Row(LEAD), Row(BASS)),
    (Arrange, Item(Scales, SCALE), Cell(1, 1), Cell(1, 1)),
];
/// The scale of the tests' set.
const SCALE: &str = "scale-1";
/// How many patterns main1's first clip has after its first, and all of them once its first is moved one place on.
const MORE_PATTERNS: usize = 2;
const MOVED: &[&str] = &[BASS, TUNE, LEAD];

/// A place of the page or of the sidebar's list as the cursor is on it.
fn focus(place: Place) -> Focus {
    match (place, place.focus()) {
        (Item(_, name), _) => Focus::Row(ListRowId::new(name)),
        (_, Some(DragPlace::Page(focus))) => focus,
        _ => panic!("{place:?} is no place of the page or of the sidebar"),
    }
}

/// The window on the page of a start, the sidebar showing the scales, a thing dragged from its place over another.
fn dragged(start: CaseStart, from: Place, onto: Place) -> UiDescriptionReader {
    let mut reader = reader_after(start, &[]);
    reader.click_mode(PageName::SCALES);
    let onto = focus(onto);
    match from {
        Item(_, name) => reader.carry(name, &onto),
        _ => reader.carry_place(&focus(from), &onto),
    }
    reader
}

#[test]
fn a_drag_shows_what_is_dragged_and_where_it_came_from_and_would_land() {
    for (start, from, onto, look, icon, name) in DRAGS {
        let reader = dragged(*start, *from, *onto);
        let drag = reader.dragged().map(|drag| (drag.look, drag.icon, drag.name.as_str()));
        assert_eq!(drag, Some((*look, *icon, *name)));
        assert_eq!(reader.drag_from(), Some(focus(*from)), "{from:?}");
        assert_eq!(reader.landing().map(|(place, _)| place), Some(focus(*onto)));
    }
}

#[test]
fn the_cursor_is_on_what_was_let_go() {
    for (start, from, onto, cursor) in DROPS {
        let mut reader = dragged(*start, *from, *onto);
        reader.let_go();
        assert_eq!(reader.cursor(), Some(focus(*cursor)), "{from:?} on {onto:?}");
    }
}

#[test]
fn a_scale_over_a_clips_play_button_lands_on_the_clip() {
    let mut reader = dragged(Arrange, Item(Scales, SCALE), Scene(1));
    reader.press(Key::Escape);
    reader.carry_onto_play_button(SCALE, MAIN, "scene-1");
    assert_eq!(reader.landing(), Some((focus(Cell(1, 1)), LandingKind::Onto)));
}

#[test]
fn a_click_on_a_cell_of_the_row_that_adds_a_scene_puts_no_cursor_there() {
    let mut reader = reader_after(Arrange, &[]);
    let cell = focus(NewScene(1));
    reader.click_place(&cell, UiClickCount::Single);
    assert_ne!(reader.cursor(), Some(cell));
}

#[test]
fn copy_and_paste_act_on_the_clip_a_click_chose() {
    let mut reader = reader_after(Arrange, &[]);
    for (scene, action) in [("scene-1", Command::Copy), ("scene-3", Command::Paste)] {
        reader.click_cell(MAIN, scene, UiClickCount::Single);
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
        &[Press(MOVE_KEY), Press(Key::Right), Press(Key::Enter)],
        &[Rows(MOVED), Clip(1, 1, MOVED), CursorOn(Row(TUNE))],
    )]);
}

#[test]
fn a_picked_up_pattern_takes_no_key_or_button_but_its_own_and_carry_drop_and_a_click_move_it() {
    let mut reader = reader_after(ClipPatterns, &[Press(MOVE_KEY)]);
    let titles: Vec<&str> = reader.legend_entries().into_iter().map(|(_, title)| title).collect();
    assert_eq!(titles, [ActionTitle::BACK, LegendWord::DROP, LegendWord::CARRY]);
    reader.click_legend(LegendWord::CARRY);
    let set = reader.window().session.document.setlist().clone();
    let others = [Key::Space, Key::Backspace, Key::Tab, Key::Up, Key::Home, ADD_KEY, UNDO_KEY];
    for key in others.into_iter().chain([JUMP_KEY]) {
        reader.press(key);
        assert!(!reader.is_subwindow_open() && reader.clip_patterns() == MOVED, "{key:?}");
    }
    for region in [KeyRegion::PageButtons, KeyRegion::Foot] {
        let buttons: Vec<_> = reader.buttons(region).iter().map(|button| button.action).collect();
        for button in buttons {
            reader.click_button(region, button);
            assert!(!reader.is_subwindow_open() && reader.clip_patterns() == MOVED, "{button:?}");
        }
    }
    assert_eq!(*reader.window().session.document.setlist(), set, "the set stays as it was");
    reader.click(LEAD, UiClickCount::Single);
    let played = Clip(1, 1, MOVED).found(&reader.window().session);
    assert!(played.is_expected, "a click drops it: {}", played.shown);
}
