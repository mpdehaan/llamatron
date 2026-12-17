// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs of a pattern's step, through the real page as a person's keys and pointer reach them, on a pattern's
//! Roll: H opens the Chord dialog, a click on a quality picks it, a click on a tension flips it, a click on a Borrow
//! scale row opens its fly-out, which ESC closes alone, and ENTER keeps the chord, which the dialog shows when opened
//! again; K opens the Keyswitch dialog, a click on a slot flips it, and ENTER writes it. Each is taken back by Undo.

use llamatron_model::pages::chord_lists::ChordList;
use llamatron_ux::testing::constants::INSTRUMENT_SIDE;

use crate::constants::{
    CHORD_KEY, CHORD_PICTURE, DOWN, FLYOUT_PICTURE, KEYSWITCH_KEY, KEYSWITCH_MAP_PICTURE,
    KEYSWITCH_PICTURE, NOTE_PICKER_PICTURE, RENAME, UNDO,
};
use crate::roll::drag;
use crate::tour::{picture_path, UiTour};
use crate::window::UiShown;
use crate::{UiDoorStep, UiSubwindowShown};

const ENTER_KEY: &str = "Enter";
const ESCAPE_KEY: &str = "Escape";
const TAB_KEY: &str = "Tab";
/// The rows walked down each of the Chord dialog's lists, past the ten a list shows at once.
const ROWS_WALKED: usize = 14;
/// The keys that make the glass's type a size larger and smaller, by the web engine's names; the keys pressed before
/// each walk, the type as it stands, a size larger, and a size smaller than it stood; and a large window's size.
const LARGER_TYPE: &str = "Control+=";
const SMALLER_TYPE: &str = "Control+-";
const TYPE_SIZES: [&[&str]; 3] = [&[], &[LARGER_TYPE], &[SMALLER_TYPE, SMALLER_TYPE]];
const LARGE_WINDOW: (u32, u32) = (1920, 1200);
/// The Chord dialog's title's start, and the Keyswitch dialog's.
const CHORD_TITLE: &str = "Chord:";
const KEYSWITCH_TITLE: &str = "Keyswitches:";
/// The Keyswitch Map's title's start, and its note picker's title's start.
const KEYSWITCH_MAP_TITLE: &str = "Keyswitch Map:";
const NOTE_PICKER_TITLE: &str = "Note of slot";
/// The Keyswitch Map's first slot's line, under its headings; what an empty slot shows for its name and its note.
const FIRST_SLOT_LINE: usize = 1;
const NONE_SHOWN: &str = "(none)";
const NAME_AND_NOTE: usize = 2;
/// The Chord dialog's first list's heading.
const QUALITY_HEADING: &str = "SELECT QUALITY";
/// Where the Quality list draws its second row, the first chord symbol's, on a step with none.
const SECOND_QUALITY: (u32, u32) = (2, 2);
/// The cursor's mark on its list's row.
const CURSOR_MARK: char = '\u{276f}';
/// A switch off and on, a closed Borrow scale row's start, and the fly-out's title's start.
const OFF_MARK: &str = "\u{25a1}";
const ON_MARK: &str = "\u{25a3}";
const CLOSED_CATEGORY: &str = "[ ";
const FLYOUT_TITLE: &str = "Scale: ";
/// A character of the dialog's drawing that no row stands on: its heading's first.
const CORNER: (u32, u32) = (0, 0);

/// A click on a character of the dialog's drawing; the drawing's lines after.
fn click(tour: &mut UiTour, at: (u32, u32)) -> Vec<String> {
    drag(tour, at, at)
}

/// The line and column of the first character of a text in some lines.
fn found(lines: &[String], text: &str) -> Option<(u32, u32)> {
    (0..).zip(lines).find_map(|(line, drawn)| {
        let at = drawn.find(text)?;
        Some((line, u32::try_from(drawn[..at].chars().count()).ok()?))
    })
}

/// Whether a text stands at a character of some lines.
fn is_at(lines: &[String], (line, column): (u32, u32), text: &str) -> bool {
    let drawn = lines.get(line as usize).map_or("", String::as_str);
    drawn.chars().skip(column as usize).collect::<String>().starts_with(text)
}

/// What a dialog's off marks stand for: the Chord dialog's tensions and the Keyswitch dialog's slots.
const TENSION: &str = "the Chord dialog's tension";
const SLOT: &str = "the Keyswitch dialog's slot";

/// A click on the first off mark a dialog draws, which turns it on: where it is and the lines drawn after the click;
/// none, with the fault told, where no mark is off or the click flips nothing.
fn flipped_on_by_a_click(
    tour: &mut UiTour,
    lines: &[String],
    what: &str,
) -> Option<((u32, u32), Vec<String>)> {
    let Some(mark) = found(lines, OFF_MARK) else {
        tour.fault(format!("{what} is drawn nowhere off: {lines:#?}"));
        return None;
    };
    let lines = click(tour, mark);
    tour.expect(
        is_at(&lines, mark, ON_MARK),
        format!("a click on {what} flips nothing: {lines:#?}"),
    );
    Some((mark, lines))
}

/// The title of the dialog open; none where none is.
fn dialog_title(tour: &mut UiTour) -> Option<String> {
    let shown: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
    shown.map(|shown| shown.title)
}

/// Whether a dialog whose title begins so is open.
fn is_open(tour: &mut UiTour, title: &str) -> bool {
    dialog_title(tour).is_some_and(|shown| shown.starts_with(title))
}

/// On a pattern's Roll: the Chord dialog by keys and clicks, its chord kept by ENTER, then the Keyswitch dialog's slot
/// flipped by a click and written by ENTER; both taken back.
pub(crate) fn the_rolls_chord_and_keyswitch_dialogs_take_keys_and_clicks(tour: &mut UiTour) {
    tour.press(&[CHORD_KEY]);
    let title = dialog_title(tour);
    let is_shown = is_open(tour, CHORD_TITLE);
    tour.expect(is_shown, format!("H opens no Chord dialog: {title:?}"));
    let lines = click(tour, CORNER);
    tour.expect(
        lines.first().is_some_and(|line| line.contains(QUALITY_HEADING)),
        format!("{lines:#?}"),
    );
    let _: String = tour.ask(&UiDoorStep::Picture { path: picture_path(CHORD_PICTURE) });
    let lines = click(tour, SECOND_QUALITY);
    let problem = format!("a click on a quality puts no cursor there: {lines:#?}");
    tour.expect(is_on_second_quality(&lines), problem);
    let Some((_, lines)) = flipped_on_by_a_click(tour, &lines, TENSION) else {
        return;
    };
    a_borrow_scale_row_clicked_opens_its_flyout_which_esc_closes_alone(tour, &lines);
    tour.press(&[TAB_KEY, ENTER_KEY]);
    let is_shown = is_open(tour, CHORD_TITLE);
    tour.expect(!is_shown, "ENTER on Quality leaves the Chord dialog open");
    tour.press(&[CHORD_KEY]);
    let lines = click(tour, CORNER);
    let problem = format!("the Chord dialog opens off the chord kept: {lines:#?}");
    tour.expect(is_on_second_quality(&lines), problem);
    tour.press(&[ESCAPE_KEY, UNDO]);
    the_keyswitch_dialog_takes_a_click_and_enter(tour);
}

/// The Chord dialog keeps its height as the cursor moves down each of its lists, past the rows each shows, in the
/// glass's type at its every size and in a large window (2711 A).
pub(crate) fn the_chord_dialog_keeps_its_height_down_every_list(tour: &mut UiTour) {
    for keys in TYPE_SIZES {
        tour.press(keys);
        walk_down_every_chord_list(tour, keys);
    }
    tour.press(&[LARGER_TYPE]);
    let (width, height) = LARGE_WINDOW;
    let _: String = tour.ask(&UiDoorStep::Size { width, height });
    walk_down_every_chord_list(tour, &["a large window"]);
}

/// H, then Down down each list of the Chord dialog, its height measured at every row; ESC and Undo after.
fn walk_down_every_chord_list(tour: &mut UiTour, sized_by: &[&str]) {
    tour.press(&[CHORD_KEY]);
    let Some(opened) = tour.ask::<Option<UiSubwindowShown>>(&UiDoorStep::Subwindow) else {
        return tour.fault("H opens no Chord dialog".to_string());
    };
    for list in ChordList::ALL {
        for row in 0..ROWS_WALKED {
            tour.press(&[DOWN]);
            let shown: Option<UiSubwindowShown> = tour.ask(&UiDoorStep::Subwindow);
            let height = shown.map(|shown| shown.height);
            tour.expect(
                height == Some(opened.height),
                format!(
                    "after {sized_by:?} the Chord dialog is {height:?} high on {list:?} row {row}, \
                     opened {} high",
                    opened.height
                ),
            );
        }
        tour.press(&[TAB_KEY]);
    }
    tour.press(&[ESCAPE_KEY, UNDO]);
}

/// Whether the cursor is on the Quality list's second row.
fn is_on_second_quality(lines: &[String]) -> bool {
    let line = lines.get(SECOND_QUALITY.0 as usize);
    line.is_some_and(|line| line.starts_with(CURSOR_MARK))
}

/// A click on a Borrow scale row opens its fly-out, and ESC closes the fly-out alone.
fn a_borrow_scale_row_clicked_opens_its_flyout_which_esc_closes_alone(
    tour: &mut UiTour,
    lines: &[String],
) {
    let Some(category) = found(lines, CLOSED_CATEGORY) else {
        return tour.fault(format!("the Chord dialog draws no Borrow scale row: {lines:#?}"));
    };
    let lines = click(tour, category);
    tour.expect(
        found(&lines, FLYOUT_TITLE).is_some(),
        format!("a click opens no fly-out: {lines:#?}"),
    );
    let _: String = tour.ask(&UiDoorStep::Picture { path: picture_path(FLYOUT_PICTURE) });
    tour.press(&[ESCAPE_KEY]);
    let is_shown = is_open(tour, CHORD_TITLE);
    tour.expect(is_shown, "ESC on the fly-out closes the Chord dialog");
    let lines = click(tour, CORNER);
    tour.expect(found(&lines, FLYOUT_TITLE).is_none(), "ESC leaves the fly-out open");
}

/// K opens the Keyswitch dialog; a click flips a slot, ENTER writes it, and the dialog opened again shows it.
fn the_keyswitch_dialog_takes_a_click_and_enter(tour: &mut UiTour) {
    tour.press(&[KEYSWITCH_KEY]);
    let is_shown = is_open(tour, KEYSWITCH_TITLE);
    tour.expect(is_shown, "K opens no Keyswitch dialog");
    let lines = click(tour, CORNER);
    let Some((slot, _)) = flipped_on_by_a_click(tour, &lines, SLOT) else {
        return;
    };
    let _: String = tour.ask(&UiDoorStep::Picture { path: picture_path(KEYSWITCH_PICTURE) });
    tour.press(&[ENTER_KEY]);
    let is_shown = is_open(tour, KEYSWITCH_TITLE);
    tour.expect(!is_shown, "ENTER leaves the Keyswitch dialog open");
    tour.press(&[KEYSWITCH_KEY]);
    let lines = click(tour, CORNER);
    tour.expect(is_at(&lines, slot, ON_MARK), format!("the slot written is not shown: {lines:#?}"));
    tour.press(&[ESCAPE_KEY, UNDO]);
}

/// N on the Keyswitch Map's slot opens its name's box inside the map, which keeps its height; ESC closes the box.
fn the_maps_name_box_leaves_its_height_as_it_was(tour: &mut UiTour) {
    let height = |tour: &mut UiTour| {
        tour.ask::<Option<UiSubwindowShown>>(&UiDoorStep::Subwindow).map(|shown| shown.height)
    };
    let closed = height(tour);
    tour.press(&[RENAME]);
    let renaming = height(tour);
    tour.expect(
        renaming == closed,
        format!(
            "the Keyswitch Map is {renaming:?} high with its name's box open, {closed:?} without"
        ),
    );
    tour.press(&[ESCAPE_KEY]);
}

/// The first track's Instrument side: K opens its Keyswitch Map, ENTER the note picker over it, which ESC closes alone,
/// and ESC the map; each pictured.
pub(crate) fn the_instrument_sides_keyswitch_map_opens_with_its_note_picker(tour: &mut UiTour) {
    let (track, _) = crate::first_track_tabs();
    let _: UiShown = tour.ask(&UiDoorStep::Open { text: track });
    tour.click(INSTRUMENT_SIDE);
    tour.press(&[KEYSWITCH_KEY]);
    let is_shown = is_open(tour, KEYSWITCH_MAP_TITLE);
    tour.expect(is_shown, "K opens no Keyswitch Map");
    let lines = click(tour, CORNER);
    let nones = lines.get(FIRST_SLOT_LINE).map_or(0, |line| line.matches(NONE_SHOWN).count());
    let problem =
        format!("the first slot draws other than none for its name and its note: {lines:#?}");
    tour.expect(nones == NAME_AND_NOTE, problem);
    let _: String = tour.ask(&UiDoorStep::Picture { path: picture_path(KEYSWITCH_MAP_PICTURE) });
    the_maps_name_box_leaves_its_height_as_it_was(tour);
    tour.press(&[ENTER_KEY]);
    let lines = click(tour, CORNER);
    let has_picker = found(&lines, NOTE_PICKER_TITLE).is_some();
    tour.expect(has_picker, format!("ENTER opens no note picker: {lines:#?}"));
    let _: String = tour.ask(&UiDoorStep::Picture { path: picture_path(NOTE_PICKER_PICTURE) });
    tour.press(&[ESCAPE_KEY]);
    let is_shown = is_open(tour, KEYSWITCH_MAP_TITLE);
    tour.expect(is_shown, "ESC on the note picker closes the map");
    tour.press(&[ESCAPE_KEY]);
    let is_shown = is_open(tour, KEYSWITCH_MAP_TITLE);
    tour.expect(!is_shown, "ESC leaves the Keyswitch Map open");
    let _: serde_json::Value = tour.ask(&UiDoorStep::Back);
}
