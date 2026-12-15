// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll by keys on a melodic pattern's Roll tab, on the wizard's song: each act's key leaves the set as the
//! session's own act there does, as one undo step, and E asks the entry size.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::pattern::ENTRY_SIZE;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_session::document::whole_pattern::entry_sizes;
use llamatron_session::document::Document;
use llamatron_session::input::key::Key;
use llamatron_session::pattern_page::roll_edits::RollAct;
use llamatron_strings::text::window::ActionTitle;

use super::pattern_edits_tests::{melodic_pattern, on_pattern, pick, press, set, wizard_song};
use super::*;
use crate::description::grid::UiGridMark;
use crate::looks::bespoke::pattern::{shown_pattern, UiPatternTab};
use crate::testing::click_on;
use crate::window::constants::NOTE_LETTERS;
use crate::window::history::UiHistoryDirection;
use crate::window::input::{UiGlassRoom, UiKeyRegion};
use crate::window::targets::UiTargetTable;

/// The keys this file presses, each by what it does here.
const ENTRY_SIZE_KEY: Key = Key::Character('e');

/// The web engine's names of the keys the tests press.
const DOWN_KEY: Key = Key::Down;
const RIGHT_KEY: Key = Key::Right;
const SPACE_KEY: Key = Key::Space;
const BACKSPACE_KEY: Key = Key::Backspace;
/// The characters that draw the roll's boxes, which part its labels from its cells.
const BOX_DRAWING: std::ops::RangeInclusive<char> = '\u{2500}'..='\u{257f}';
/// The step of the new set's second note, a beat on from its first.
const STEPS_A_BEAT: usize = 4;

/// Each act of the piano roll, by the key that makes it, in an order that leaves a note to act on: put, lengthened,
/// split inside it, shortened, made sharp or flat, grabbed, taken away.
const ROLL_KEYS: [(Key, RollAct); 7] = [
    (SPACE_KEY, RollAct::Place),
    (Key::Character(']'), RollAct::Longer),
    (Key::Character('['), RollAct::Shorter),
    (Key::Character('.'), RollAct::SharpOrFlat),
    (Key::Character('g'), RollAct::Grab),
    (Key::Character('x'), RollAct::Split),
    (BACKSPACE_KEY, RollAct::Erase),
];

/// The window on a melodic pattern's Roll tab, the cursor put in the piano roll by Down from the tab, on a step with
/// no note.
pub(super) fn on_roll() -> UiWindow {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    let roll = UiPatternTab::Roll.title().to_string();
    window.trail.top_mut().tab = Some(roll.clone());
    window.trail.top_mut().cursor = Some(UiCursorPlace::Tab(roll));
    press(&mut window, &[DOWN_KEY]);
    window
}

/// The set as the session's own act of the piano roll leaves it where the window's cursor is.
fn acted(window: &UiWindow, act: RollAct) -> llamatron_model::objects::setlist::Setlist {
    let document = &window.session.document;
    let shown = shown_pattern(document, window.trail.top()).expect("a pattern's page");
    let target = shown.page(document).roll_target();
    let mut expected = Document::new(set(window), None);
    let _ = expected.make_roll_edit(&shown.name, &target, act);
    expected.setlist().clone()
}

#[test]
fn each_key_of_the_piano_roll_makes_the_sessions_act_as_one_undo_step() {
    let mut window = on_roll();
    assert_eq!(window.trail.top().cursor, Some(UiCursorPlace::Drawing));
    for (key, act) in ROLL_KEYS {
        if act == RollAct::Split {
            press(&mut window, &[RIGHT_KEY]);
        }
        let before = set(&window);
        let expected = acted(&window, act);
        press(&mut window, &[key]);
        assert_eq!(set(&window), expected, "{act:?} by {key:?}");
        let is_changed = set(&window) != before;
        assert!(is_changed || act != RollAct::Place, "Space puts a note");
        if is_changed {
            window.step_history(UiHistoryDirection::Undo);
            assert_eq!(set(&window), before, "{act:?} is one undo step");
            window.step_history(UiHistoryDirection::Redo);
        }
    }
}

#[test]
fn e_asks_the_entry_size_and_the_size_chosen_is_the_patterns() {
    let mut window = on_roll();
    let name = melodic_pattern(&wizard_song());
    let size = entry_sizes().into_iter().next().expect("an entry size");
    press(&mut window, &[ENTRY_SIZE_KEY]);
    assert!(pick(&mut window, &size.to_string()), "Entry size lists {size}");
    let own = window
        .session
        .document
        .setlist()
        .pattern(&name)
        .and_then(|pattern| pattern.own(&ENTRY_SIZE));
    assert_eq!(own, Some(size));
}

/// The Roll tab, alone with the Grid and Kit tabs, has a short legend of the pattern page's own keys that act there, such
/// as Split and Entry size; the pattern's Details tab has none.
#[test]
fn the_roll_shows_a_short_legend_of_its_own_keys_and_details_none() {
    let mut window = on_roll();
    let titles = |window: &mut UiWindow| -> Vec<String> {
        let page = match window.description().page {
            Some(UiPageDescription::Details(page)) => page.legend,
            _ => Vec::new(),
        };
        page.into_iter().map(|key| key.title).collect()
    };
    let shown = titles(&mut window);
    for title in [ActionTitle::SPLIT, ActionTitle::ENTRY_SIZE, ActionTitle::SIZE] {
        assert!(shown.contains(&title.to_string()), "the Roll's legend shows {title}: {shown:?}");
    }
    assert!(
        !shown.contains(&ActionTitle::UNDO.to_string()),
        "the window's own keys are F1's alone"
    );
    window.trail.top_mut().tab = Some(UiPatternTab::Details.title().to_string());
    assert!(titles(&mut window).is_empty(), "Details has no legend");
}

/// The characters of a line the glass has room for in the roll's tests.
const ROOM_COLUMNS: u16 = 100;

/// The piano roll fills the room the page's glass has, all but at most a line: told a taller glass, it draws more
/// lines, and a shorter, fewer.
#[test]
fn the_roll_fills_the_lines_the_glass_has() {
    let mut window = on_roll();
    let drawn_lines = |window: &mut UiWindow, lines: u16| {
        window.perform(UiUserInput::Room(UiGlassRoom { lines, columns: ROOM_COLUMNS }));
        match window.description().page {
            Some(UiPageDescription::Details(page)) => page.grid.map_or(0, |grid| grid.lines.len()),
            _ => 0,
        }
    };
    let (short, tall) = (16, 48);
    let (on_tall, on_short) = (drawn_lines(&mut window, tall), drawn_lines(&mut window, short));
    assert!(
        on_tall <= usize::from(tall) && on_tall + 1 >= usize::from(tall),
        "a tall glass's roll: {on_tall}"
    );
    assert!(
        on_short <= usize::from(short) && on_short + 1 >= usize::from(short),
        "a short glass's: {on_short}"
    );
}

/// The starting set's pattern, its Roll tab clicked, has the cursor in the roll on the pattern's first note, the page's
/// cursor on the drawing though the note under it is drawn shaded rather than marked, where Space takes the note away;
/// Tab on to the Grid and back round to the Roll lands in the drawing again (the user, 2026-12-14, where the cursor stood
/// on the tab's word).
#[test]
fn the_roll_chosen_puts_the_cursor_on_the_patterns_first_note() {
    let document = Document::new_set().expect("a new set");
    let track = document.song().shown_tracks().first().map(|track| track.id()).unwrap_or_default();
    let name = patterns_for_track(document.scope(), track)
        .into_iter()
        .next()
        .expect("the first track's pattern");
    let mut window = UiWindow::new(SetSession::new(document));
    assert!(window.open(UiPageAddress::pattern(&name)));
    window.give_keys(UiKeyRegion::Page);
    let roll = UiCursorPlace::Tab(UiPatternTab::Roll.title().to_string());
    let target = UiTargetTable::of(window.describe_page().places()).target(&roll);
    click_on(&mut window, target.expect("the Roll's tab"), UiClickCount::Single);
    assert_eq!(window.trail.top().cursor, Some(UiCursorPlace::Drawing));
    let page = window.describe_page();
    assert_eq!(page.cursor_place(), Some(UiCursorPlace::Drawing), "the page's cursor is the roll");
    let before = set(&window);
    press(&mut window, &[SPACE_KEY]);
    let pattern = window.session.document.setlist().pattern(&name).map(note_steps);
    assert_ne!(set(&window), before, "Space takes the first note away");
    assert_eq!(
        pattern.and_then(|steps| steps.first().copied()),
        Some(STEPS_A_BEAT),
        "the note on the first step"
    );
}

/// The roll as the page now draws it, a key having moved its cursor: the labels of its pitch rows, top to bottom, and
/// the label of the row its cursor is on.
fn roll_view(window: &mut UiWindow) -> (Vec<String>, String) {
    let Some(UiPageDescription::Details(page)) = window.description().page else {
        panic!("the roll's page changes as its cursor moves");
    };
    let grid = page.grid.expect("the Roll draws the piano roll");
    let is_box = |letter: char| BOX_DRAWING.contains(&letter);
    let label = |line: &String| {
        let words = line.split(is_box).find(|part| !part.trim().is_empty()).unwrap_or_default();
        let mut parts = words.split_whitespace();
        let is_note = parts
            .next()
            .and_then(|note| note.chars().next())
            .is_some_and(|letter| NOTE_LETTERS.contains(letter.to_ascii_lowercase()));
        let is_pitch = is_note && parts.next().is_some_and(|degree| degree.parse::<u8>().is_ok());
        is_pitch.then(|| words.trim().to_string())
    };
    let cursor = grid.marked(UiGridMark::Cursor).next().map_or(0, |span| span.line as usize);
    let on_cursor = grid.lines.get(cursor).and_then(label).unwrap_or_default();
    (grid.lines.iter().filter_map(label).collect(), on_cursor)
}

/// The piano roll scrolls only to keep its cursor in sight, as the text UI's does: Down inside the view moves the
/// cursor and leaves the roll where it was; Down from the view's last pitch moves the roll by just that one pitch.
#[test]
fn the_roll_scrolls_only_as_its_cursor_leaves_the_view_and_then_by_a_pitch() {
    let mut window = on_roll();
    let (mut before, mut on) = roll_view(&mut window);
    let mut moves_inside = 0;
    for _ in 0..before.len() {
        press(&mut window, &[DOWN_KEY]);
        let (after, now_on) = roll_view(&mut window);
        if before.last() != Some(&on) {
            assert_eq!(
                after, before,
                "Down from {on} inside the view leaves the roll where it was"
            );
            moves_inside += 1;
            (before, on) = (after, now_on);
            continue;
        }
        assert!(moves_inside > 0, "the cursor starts inside the view, not at its foot");
        assert_eq!(
            after[..after.len() - 1],
            before[1..],
            "Down from the foot moves the roll by one pitch"
        );
        assert_eq!(after.last(), Some(&now_on), "the cursor is on the new last pitch");
        return;
    }
    panic!("Down never left the view");
}
