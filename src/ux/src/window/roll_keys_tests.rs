// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The piano roll by keys on a melodic pattern's Roll tab, on the wizard's song: each act's key leaves the set as the
//! session's own act there does, as one undo step, the period's sharp or flat heard once with Audition notes on, and E
//! asks the entry size.

use core::time::Duration;

use llamatron_core::data::Data;
use llamatron_core::editing::described::HasSettings as _;
use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_drawing::drawn::{Primitive, Role, DOTS_DOWN};
use llamatron_midi::{NOTE_OFF, NOTE_ON};
use llamatron_model::commands::command::Command;
use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::file::constants::file_format::NOTE_LETTERS;
use llamatron_model::objects::global::midi_input::AUDITION_NOTES;
use llamatron_model::objects::pattern::note_edits::{
    ERASE_NOTE, GRAB_NOTE, LENGTHEN_NOTE, PLACE_NOTE, SHARP_OR_FLAT, SHORTEN_NOTE, SPLIT_NOTE,
};
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::ENTRY_SIZE;
use llamatron_model::objects::song::clip_patterns::patterns_for_track;
use llamatron_playback::launches::Playback;
use llamatron_playback::realtime::test_clock::TestClock;
use llamatron_session::history::HistoryDirection;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::KeyRegion;
use llamatron_strings::labels::MungeLabel;
use llamatron_strings::text::window::ActionTitle;

use super::pattern_edits_tests::{
    down_into_drawing, melodic_pattern, on_pattern, operated, pick, press, set, wizard_song,
};
use super::*;
use crate::looks::bespoke::pattern::shown_pattern;
use crate::testing::click_on;
use crate::window::input::{UiGlassRoom, UiRowsScroll};
use crate::window::tests::{choose, type_and_answer};

/// The keys this file presses, each by what it does here.
const ENTRY_SIZE_KEY: Key = Key::Character('e');
const MUNGE_KEY: Key = Key::Character('m');

/// The web engine's names of the keys the tests press.
const DOWN_KEY: Key = Key::Down;
const RIGHT_KEY: Key = Key::Right;
const SPACE_KEY: Key = Key::Space;
const BACKSPACE_KEY: Key = Key::Backspace;
const SPLIT_KEY: Key = Key::Character('x');
const SHARP_OR_FLAT_KEY: Key = Key::Character('.');
/// Audition notes on and off, as the Set page's toggle and the headphones turn it.
pub(super) const AUDITION_ON: bool = true;
pub(super) const AUDITION_OFF: bool = false;
/// The step of the new set's second note, a beat on from its first.
const STEPS_A_BEAT: usize = 4;

/// Each act of the piano roll, by the key that makes it, in an order that leaves a note to act on: put, lengthened,
/// split inside it, shortened, made sharp or flat, grabbed, taken away.
const ROLL_KEYS: [(Key, &Operation); 7] = [
    (SPACE_KEY, &PLACE_NOTE),
    (Key::Character(']'), &LENGTHEN_NOTE),
    (Key::Character('['), &SHORTEN_NOTE),
    (SHARP_OR_FLAT_KEY, &SHARP_OR_FLAT),
    (Key::Character('g'), &GRAB_NOTE),
    (SPLIT_KEY, &SPLIT_NOTE),
    (BACKSPACE_KEY, &ERASE_NOTE),
];

/// The clock's steps while a pattern is heard, enough for its first bar, and how far apart they are.
const CLOCK_STEPS: usize = 30;
const CLOCK_STEP: Duration = Duration::from_millis(100);

/// A note that the Roll's Listen sends: its MIDI note, and where it starts and ends in steps from the pattern's start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct UiSentNote {
    pub(super) number: i64,
    pub(super) start: f64,
    pub(super) end: f64,
}

/// The notes of the Roll's pattern as its Listen sends them the first time through, on a clock moved on by hand, with
/// nothing played before it, whose notes would be read as this Listen's.
pub(super) fn listened_notes(window: &mut UiWindow) -> Vec<UiSentNote> {
    window.session.playback = Playback::default();
    let clock = TestClock::default();
    window.session.playback.use_test_clock(&clock);
    window.perform(choose(Command::Listen));
    for _ in 0..CLOCK_STEPS {
        clock.advance(CLOCK_STEP);
        window.tick();
    }
    let sent = window.session.playback.preview().sent_events().to_vec();
    window.perform(choose(Command::Stop));
    let name = roll_name(window);
    let step_size = Roll::of(window.session.document.scope(), &name).context.step_size;
    let first = sent.first().expect("the pattern is heard").tag.clone();
    let is_kind = |kind: i64, wanted: u8| kind == i64::from(wanted);
    let mut notes = Vec::new();
    for start in sent.iter().filter(|event| event.tag == first && is_kind(event.kind, NOTE_ON)) {
        let end = sent.iter().find(|event| {
            is_kind(event.kind, NOTE_OFF)
                && event.number == start.number
                && event.whole > start.whole
        });
        let end = end.expect("the note ends").whole / step_size;
        let first = (start.whole / step_size).to_float();
        notes.push(UiSentNote { number: start.number, start: first, end: end.to_float() });
    }
    notes
}

/// What a test writes on a step of the Roll's pattern: the step, the row and the value.
pub(super) type UiStepValue = (usize, &'static str, Data);

/// The window on a melodic pattern's Roll tab, the cursor put in the piano roll by Down from the tab, on a step with
/// no note; what plays runs on a test's clock that stands still, so that a note heard once sounds until Stop.
pub(super) fn on_roll() -> UiWindow {
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    window.session.playback.use_test_clock(&TestClock::default());
    down_into_drawing(&mut window, tabs::ROLL);
    window
}

/// The pattern the window's Roll shows.
pub(super) fn roll_name(window: &UiWindow) -> String {
    shown_pattern(&window.session.document, window.session.navigation.trail().top())
        .expect("a pattern")
        .name
}

/// The window on a melodic pattern's Roll, its notes taken away so that the tests' notes have room.
pub(super) fn on_empty_roll() -> UiWindow {
    let mut window = on_roll();
    let name = roll_name(&window);
    let cleared = window.session.document.change_pattern(&name, |pattern| {
        let steps = 0..pattern.step_count() as usize;
        let cleared = steps.into_iter().try_for_each(|step| pattern.clear_sound(step));
        cleared.map_err(Refused::from)
    });
    assert!(cleared.is_ok(), "the pattern's notes are taken away");
    assert!(window.session.document.record_edit(), "as an undo step of its own");
    window
}

/// The window on the Roll of a pattern that holds only values written on its steps in turn, the cursor on its first
/// step and on the row of its first note.
pub(super) fn on_roll_of(values: &[UiStepValue]) -> UiWindow {
    let mut window = on_empty_roll();
    let name = roll_name(&window);
    let written = window.session.document.change_pattern(&name, |pattern| {
        let written = values
            .iter()
            .try_for_each(|(step, row, value)| pattern.set_value(row, *step, Some(value.clone())));
        written.map_err(Refused::from)
    });
    written.expect("the pattern takes the values");
    assert!(window.session.document.record_edit(), "as an undo step of its own");
    let cursor = &mut window.session.navigation.trail_mut().top_mut().pattern;
    cursor.go_to_step(0);
    cursor.go_to_pitch(None);
    window
}

/// The window on the Roll with the global Audition notes turned on or off, the cursor's step emptied of the note it is
/// on.
pub(super) fn on_roll_auditioning(auditions: bool) -> UiWindow {
    let mut window = on_roll();
    let turned =
        window.session.edit(|scope, _| Ok(scope.global.set(&AUDITION_NOTES, Some(auditions))?));
    turned.expect("Audition notes turned on or off");
    let document = &window.session.document;
    let shown =
        shown_pattern(document, window.session.navigation.trail().top()).expect("a pattern's page");
    if shown.page(document).note_place().note_under_cursor.is_some() {
        press(&mut window, &[BACKSPACE_KEY]);
    }
    window
}

/// Whether what a person just did is heard, Stop then ending it.
pub(super) fn is_heard(window: &mut UiWindow) -> bool {
    let is_heard = window.is_playing();
    window.perform(choose(Command::Stop));
    is_heard
}

/// The period on a note of the Roll steps it sharp or flat, which is heard once while Audition notes is on and made
/// silently while it is off (3484 A).
#[test]
fn a_note_stepped_sharp_or_flat_on_the_roll_is_heard_once_only_with_audition_notes_on() {
    let is_stepped_heard = |auditions: bool| {
        let mut window = on_roll_auditioning(auditions);
        press(&mut window, &[SPACE_KEY]);
        assert_eq!(is_heard(&mut window), auditions, "the note put");
        let before = set(&window);
        press(&mut window, &[SHARP_OR_FLAT_KEY]);
        assert_ne!(set(&window), before, "the note is stepped sharp or flat");
        is_heard(&mut window)
    };
    assert!(is_stepped_heard(AUDITION_ON), "heard with Audition notes on");
    assert!(!is_stepped_heard(AUDITION_OFF), "silent with Audition notes off");
}

#[test]
fn each_key_of_the_piano_roll_makes_the_models_edit_as_one_undo_step() {
    let mut window = on_roll();
    assert_eq!(window.session.navigation.trail().top().cursor, Some(Focus::GridCell));
    for (key, operation) in ROLL_KEYS {
        if key == SPLIT_KEY {
            press(&mut window, &[RIGHT_KEY]);
        }
        let before = set(&window);
        let document = &window.session.document;
        let shown = shown_pattern(document, window.session.navigation.trail().top())
            .expect("a pattern's page");
        let expected =
            operated(&window, operation, Target::Note(shown.page(document).note_place()));
        press(&mut window, &[key]);
        assert_eq!(set(&window), expected, "{key:?} makes the model's edit");
        let is_changed = set(&window) != before;
        assert!(is_changed || key != SPACE_KEY, "Space puts a note");
        if is_changed {
            window.session.step_history(HistoryDirection::Undo);
            assert_eq!(set(&window), before, "{key:?} is one undo step");
            window.session.step_history(HistoryDirection::Redo);
        }
    }
}

#[test]
fn e_asks_the_entry_size_and_the_size_chosen_is_the_patterns() {
    let mut window = on_roll();
    let name = melodic_pattern(&wizard_song());
    let size = ENTRY_SIZE.kind().lengths().into_iter().next().expect("an entry size");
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

/// The Roll tab has a short legend of the pattern page's own keys that act there, such as Split and Entry size, and
/// never the window's own keys, which the keys list holds (LOOP-1.2).
#[test]
fn the_roll_shows_a_short_legend_of_its_own_keys_and_none_of_the_windows() {
    let mut window = on_roll();
    let legend = window.description().legend.expect("the legend is described");
    let shown: Vec<String> = legend.keys.into_iter().map(|key| key.title).collect();
    for title in [ActionTitle::SPLIT, ActionTitle::ENTRY_SIZE, ActionTitle::SIZE] {
        assert!(shown.contains(&title.to_string()), "the Roll's legend shows {title}: {shown:?}");
    }
    assert!(
        !shown.contains(&ActionTitle::UNDO.to_string()),
        "the window's own keys are F1's alone"
    );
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
            Some(UiPageDescription::Details(page)) => {
                page.grid.map_or(0, |grid| grid.drawing.lines.len())
            }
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
    assert!(window.open(PageAddress::pattern(&name)));
    window.session.navigation.give_keys(KeyRegion::Page);
    let roll = Focus::Tab(tabs::ROLL);
    let target = window.page_targets().target(&roll);
    click_on(&mut window, target.expect("the Roll's tab"), UiClickCount::Single);
    assert_eq!(window.session.navigation.trail().top().cursor, Some(Focus::GridCell));
    let page = window.describe_page();
    assert_eq!(page.cursor_place(), Some(Focus::GridCell), "the page's cursor is the roll");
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
    let label = |line: &String| {
        let words = line.as_str();
        let mut parts = words.split_whitespace();
        let is_note = parts
            .next()
            .and_then(|note| note.chars().next())
            .is_some_and(|letter| NOTE_LETTERS.contains(letter.to_ascii_uppercase()));
        let is_pitch = is_note && parts.next().is_some_and(|degree| degree.parse::<u8>().is_ok());
        is_pitch.then(|| words.trim().to_string())
    };
    let cursor = grid.drawing.primitives.iter().find_map(|primitive| match primitive {
        Primitive::Box { area, role: Role::Cursor } => Some((area.top / DOTS_DOWN) as usize),
        _ => None,
    });
    let cursor = cursor.unwrap_or_default();
    let on_cursor = grid.drawing.lines.get(cursor).and_then(label).unwrap_or_default();
    (grid.drawing.lines.iter().filter_map(label).collect(), on_cursor)
}

/// The Roll opens with its cursor's row in the middle of the rows shown: on the pattern's first note, and again after
/// the roll was scrolled away from it and the Roll chosen anew from the Grid (the user, 2026-12-17).
#[test]
fn the_roll_opens_centered_on_the_patterns_first_note_even_after_scrolling_away() {
    let mut window = on_roll();
    let centered = |window: &mut UiWindow| {
        let (rows, on) = roll_view(window);
        let at = rows.iter().position(|row| *row == on).expect("the cursor's row shown");
        assert!(at.abs_diff(rows.len() / 2) <= 1, "row {at} of {} is the middle", rows.len());
        (on, rows.len())
    };
    let (first, rows_shown) = centered(&mut window);
    press(&mut window, &vec![DOWN_KEY; rows_shown]);
    assert_ne!(roll_view(&mut window).1, first, "the cursor left the first note");
    let roll = Focus::Tab(tabs::ROLL);
    let target = window.page_targets().target(&roll);
    click_on(&mut window, target.expect("the Roll's tab"), UiClickCount::Single);
    assert_eq!(centered(&mut window).0, first, "the Roll chosen again centers the first note");
}

/// The Roll opens on a pattern with no notes with its cursor on the scale's root in the pattern's default octave, that
/// row in the middle of the rows shown: the pattern cleared by Munge's Clear every, every one step.
#[test]
fn the_roll_opens_centered_on_the_scales_root_at_the_default_octave_when_the_pattern_has_no_notes()
{
    let every_step = 1;
    let name = melodic_pattern(&wizard_song());
    let mut window = on_pattern(&name);
    press(&mut window, &[MUNGE_KEY]);
    assert!(pick(&mut window, MungeLabel::CLEAR_EVERY), "Clear every is in Munge's list");
    type_and_answer(&mut window, &every_step.to_string());
    let document = &window.session.document;
    let pattern = document.setlist().pattern(&name).expect("the pattern");
    assert!(note_steps(pattern).is_empty(), "the pattern has no notes");
    let roll = Roll::of(document.scope(), &name);
    let root = roll.row_label(roll.context.default_octave * roll.context.per_octave);
    down_into_drawing(&mut window, tabs::ROLL);
    let (rows, on) = roll_view(&mut window);
    let note_and_degree = 2;
    let words = |label: &str| {
        label.split_whitespace().take(note_and_degree).map(str::to_string).collect::<Vec<_>>()
    };
    assert_eq!(words(&on), words(&root), "the cursor on the scale's root at the default octave");
    let at = rows.iter().position(|row| *row == on).expect("the cursor's row shown");
    assert!(at.abs_diff(rows.len() / 2) <= 1, "row {at} of {} is the middle", rows.len());
}

/// The Roll's rows scrolled by the wheel or the bar leave the cursor on its step and pitch, off screen where its row is,
/// and stop at the last row; the next key that moves the cursor brings its row back.
#[test]
fn the_rolls_rows_scroll_with_the_cursor_staying_until_a_key_moves_it() {
    let mut window = on_roll();
    let cursor = |window: &UiWindow| window.session.navigation.trail().top().pattern.cursor();
    let (rows, _) = roll_view(&mut window);
    let before = cursor(&window);
    let is_unsaved = window.session.document.is_dirty();
    window.perform(UiUserInput::Rows(UiRowsScroll { first: 0 }));
    let (top, on) = roll_view(&mut window);
    assert_ne!(top, rows, "the rows scroll to the highest");
    assert_eq!(on, "", "the cursor's row is off screen");
    assert_eq!(cursor(&window), before, "the cursor stays on its step and pitch");
    window.perform(UiUserInput::Rows(UiRowsScroll { first: u32::MAX }));
    let (foot, _) = roll_view(&mut window);
    assert!(foot.len() + 1 >= top.len(), "past the last row the rows still fill the roll");
    press(&mut window, &[RIGHT_KEY]);
    let (_, on) = roll_view(&mut window);
    assert_ne!(on, "", "the next key that moves the cursor shows its row");
    assert_eq!(cursor(&window).pitch, before.pitch, "on the same pitch");
    assert_eq!(window.session.document.is_dirty(), is_unsaved, "nothing of the set changed");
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
        // A pitch that leaves the top with the octave's rule under it frees two lines, so one pitch more may show.
        assert_eq!(after.first(), before.get(1), "Down from the foot moves the roll by one pitch");
        let below = before.len().min(after.len());
        assert_eq!(after[..below - 1], before[1..below], "the pitches shown move up by one");
        assert_eq!(
            after.get(below - 1),
            Some(&now_on),
            "the cursor is on the pitch under the last one shown"
        );
        return;
    }
    panic!("Down never left the view");
}
