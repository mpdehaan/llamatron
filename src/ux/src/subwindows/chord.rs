// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord dialog of a pattern's step, the session's (`ChordDialog`), drawn on the glass as the text UI draws it: its
//! five lists side by side, the Borrow scale fly-out over them, the sentence and the keyboard, with OK and Cancel at
//! its foot (1551 A); and the row a click on its drawing lands on (1552 A).

use llamatron_document::Document;
use llamatron_drawing::chord_dialog::{ChordDialogDrawing, VISIBLE_ROWS};
use llamatron_drawing::drawn::Drawing;
use llamatron_drawing::keyboard::{chord_keys, Keyboard, KeyboardView};
use llamatron_drawing::text::Text;
use llamatron_model::objects::pattern::notes::{scale_half_steps, scale_root, scales_of_pattern};
use llamatron_model::objects::pattern::Pattern;
use llamatron_model::pages::chord_lists::ChordList;
use llamatron_session::chord_dialog::open::ChordDialog;
use llamatron_session::chord_dialog::step::ChordStep;
use llamatron_session::chord_dialog::{ChordChoice, ChordPicker};
use llamatron_session::open_dialog::DialogSpot;

use crate::description::subwindow::UiSubwindowDescription;
use crate::subwindows::step_dialog::{
    drawing_dialog, lay_flyout_over, UiDrawnCursor, BOX_INDENT, BOX_SIDES, BOX_TOP, FLYOUT_SHIFT,
};
use crate::window::input::UiGridCell;
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The lines the fly-out's box covers at least: the lists' heading, their rows and the blank line under them.
const FLYOUT_LINES: usize = 1 + VISIBLE_ROWS + 1;

/// The Chord dialog's lists, cursor and fly-out as the drawing reads them.
fn drawing(picker: &ChordPicker) -> ChordDialogDrawing<'_> {
    let offer = picker.offer();
    ChordDialogDrawing {
        list: picker.list(),
        chosen_rows: ChordList::ALL.map(|list| picker.chosen_row(list)),
        row_counts: ChordList::ALL.map(|list| picker.row_count(list)),
        quality_names: &offer.quality_names,
        inversions: &offer.inversions,
        doublings: &offer.doublings,
        picked: picker.picked(),
        kind: picker.kind(),
        flyout: picker.flyout(),
    }
}

/// The dialog's lines: its lists, the sentences saying its choice, and the keyboard holding it where it has one.
fn choice_lines(dialog: &ChordDialog, document: &Document) -> Vec<Text> {
    let choice = dialog.picker().choice();
    let sentences = dialog.step().words(document, &choice).sentences();
    let keyboard = keyboard(dialog.step(), document, &choice);
    drawing(dialog.picker()).lines(&sentences, keyboard)
}

/// The keyboard with the notes of a choice of a step's chord, on a melodic pattern of one scale; none on any other, or
/// where the choice names no notes.
fn keyboard(step: &ChordStep, document: &Document, choice: &ChordChoice) -> Option<Vec<Text>> {
    let setlist = document.setlist();
    if setlist.pattern(&step.pattern).is_none_or(Pattern::is_drum) {
        return None;
    }
    let scales = scales_of_pattern(setlist, document.song(), &step.pattern);
    let [scale]: [_; 1] = scales.try_into().ok()?;
    let names = step.words(document, choice).note_names();
    if names.is_empty() {
        return None;
    }
    let inversion =
        choice.quality.as_ref().and(choice.inversion).map(|inversion| inversion as usize);
    let keyboard = Keyboard {
        root: scale_root(setlist, &scale),
        half_steps: scale_half_steps(setlist, &scale),
        chord: chord_keys(&names, inversion, choice.doubling.as_deref()),
    };
    Some(KeyboardView { rows: keyboard.rows() }.lines())
}

/// The Chord dialog: its title over its drawing, with the fly-out drawn over the lists where it is open, the cursor
/// marked on its row, and OK and Cancel.
pub fn chord_subwindow(dialog: &ChordDialog, document: &Document) -> UiSubwindowDescription {
    let lines = choice_lines(dialog, document);
    let drawing = drawing(dialog.picker());
    let drawn = match drawing.flyout_lines() {
        Some(flyout) => lay_flyout_over(lines, &flyout, drawing.width(), FLYOUT_LINES),
        None => Drawing::from_lines(&lines),
    };
    let target = UiTargetId(UiTargetRange::ChordDrawing.first());
    drawing_dialog(dialog.picker().title(), drawn, target, Some(&drawn_cursor(&drawing)))
}

/// Where the cursor is drawn: on the fly-out's row where it is open, else on its list's.
fn drawn_cursor(drawing: &ChordDialogDrawing<'_>) -> UiDrawnCursor {
    match drawing.flyout_cursor() {
        Some(row) => UiDrawnCursor {
            line: BOX_TOP + row,
            column: FLYOUT_SHIFT + BOX_INDENT,
            width: drawing.width() - FLYOUT_SHIFT - BOX_SIDES - BOX_INDENT,
        },
        None => {
            let (line, column, width) = drawing.cursor_cell();
            UiDrawnCursor { line, column, width }
        }
    }
}

/// The row under a character of the Chord dialog's drawing: while its fly-out is open, a row of the fly-out; else a
/// list's row; none elsewhere.
pub fn chord_spot(dialog: &ChordDialog, cell: UiGridCell) -> Option<DialogSpot> {
    let (line, column) = (cell.line as usize, cell.column as usize);
    let drawing = drawing(dialog.picker());
    if dialog.picker().has_flyout() {
        let row = drawing.flyout_row_at(line.checked_sub(BOX_TOP)?)?;
        return Some(DialogSpot::FlyoutRow(row));
    }
    let (list, row) = drawing.row_at(line, column)?;
    Some(DialogSpot::ChordRow(list, row))
}
