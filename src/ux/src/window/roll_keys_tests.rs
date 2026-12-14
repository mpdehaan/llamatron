// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll by keys on a melodic pattern's Roll tab, on the wizard's song: each act's key leaves the set as the
//! session's own act there does, as one undo step, and E asks the entry size.

use llamatron_core::editing::described::HasSettings as _;
use llamatron_model::objects::pattern::ENTRY_SIZE;
use llamatron_session::document::whole_pattern::entry_sizes;
use llamatron_session::document::Document;
use llamatron_session::pattern_page::roll_edits::RollAct;
use llamatron_strings::text::window::ActionTitle;

use super::pattern_edits_tests::{melodic_pattern, on_pattern, pick, press, set, wizard_song};
use super::*;
use crate::keys::chords::UiKeyChord;
use crate::looks::bespoke::pattern::{shown_pattern, UiPatternTab};
use crate::window::history::UiHistoryDirection;
use crate::window::input::UiGlassRoom;

/// The web engine's names of the keys the tests press.
const DOWN_KEY: &str = "ArrowDown";
const RIGHT_KEY: &str = "ArrowRight";
const SPACE_KEY: &str = " ";
const BACKSPACE_KEY: &str = "Backspace";

/// Each act of the piano roll, by the key that makes it, in an order that leaves a note to act on: put, lengthened,
/// split inside it, shortened, made sharp or flat, grabbed, taken away.
const ROLL_KEYS: [(&str, RollAct); 7] = [
    (SPACE_KEY, RollAct::Place),
    (UiKeyChord::RIGHT_BRACKET.name, RollAct::Longer),
    (UiKeyChord::LEFT_BRACKET.name, RollAct::Shorter),
    (UiKeyChord::PERIOD.name, RollAct::SharpOrFlat),
    (UiKeyChord::G.name, RollAct::Grab),
    (UiKeyChord::X.name, RollAct::Split),
    (BACKSPACE_KEY, RollAct::Erase),
];

/// The window on a melodic pattern's Roll tab, the cursor put in the piano roll by Down from the tab, on a step with
/// no note.
fn on_roll() -> UiWindow {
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
        assert_eq!(set(&window), expected, "{act:?} by {key}");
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
    press(&mut window, &[UiKeyChord::E.name]);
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
