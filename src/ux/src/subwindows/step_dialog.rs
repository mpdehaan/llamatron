// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs of a pattern's step, the Chord dialog and the Keyswitch dialog, each drawn on the glass as the text UI
//! draws it, its cursor marked, with OK and Cancel at its foot; and the place of its drawing under the pointer.

use llamatron_drawing::text::Text;
use llamatron_model::pages::PATTERN_PAGE;
use llamatron_session::open_dialog::{DialogSpot, OpenDialog};

use crate::description::details::UiPageStripe;
use crate::description::grid::{UiCharacterGrid, UiGridMark, UiGridSpan};
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::looks::bespoke::{character_grid, drawn_page};
use crate::subwindows::chord::chord_spot;
use crate::subwindows::confirmation::ok_cancel_buttons;
use crate::subwindows::keyswitch::keyswitch_spot;
use crate::window::input::{UiClickCount, UiPointerPress};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// Where a dialog's cursor is drawn: its line, its first column and its width.
pub struct UiDrawnCursor {
    pub line: usize,
    pub column: usize,
    pub width: usize,
}

/// A dialog of a title holding a drawing of some lines in the color of a pattern's page, its target, the cursor marked
/// where it is drawn, and OK and Cancel under it.
pub fn drawing_dialog(
    title: &str,
    lines: &[Text],
    target: UiTargetId,
    cursor: &UiDrawnCursor,
) -> UiSubwindowDescription {
    let to_u32 = |number: usize| u32::try_from(number).unwrap_or(u32::MAX);
    let mut grid = UiCharacterGrid { target: Some(target), ..character_grid(lines) };
    grid.marks.push(UiGridSpan {
        line: to_u32(cursor.line),
        column: to_u32(cursor.column),
        width: to_u32(cursor.width),
        mark: UiGridMark::Cursor,
    });
    let color = PATTERN_PAGE.stripe(None).group;
    let stripe = UiPageStripe { color, caption: String::new() };
    let mut page = drawn_page(stripe, grid);
    page.cursor = Some(target);
    UiSubwindowDescription::dialog(
        title,
        UiPageDescription::Details(Box::new(page)),
        ok_cancel_buttons(),
    )
}

/// The place of a pattern's step dialog under the pointer, on its drawing: a row of the Chord dialog or of its fly-out,
/// a slot of the Keyswitch dialog, else the drawing; none off its drawing. The second click of a double click lands on
/// the drawing alone, so that a double click flips a tension or a slot once (2554).
pub fn step_dialog_spot(dialog: &OpenDialog, press: &UiPointerPress) -> Option<DialogSpot> {
    let range = match dialog {
        OpenDialog::Chord(_) => UiTargetRange::ChordDrawing,
        OpenDialog::Keyswitch(_) => UiTargetRange::KeyswitchDrawing,
        OpenDialog::Help(_) | OpenDialog::Notice(_) => return None,
    };
    if press.target != UiTargetId(range.first()) {
        return None;
    }
    let spot = match (dialog, press.cell.filter(|_| press.clicks == UiClickCount::Single)) {
        (OpenDialog::Chord(chord), Some(cell)) => chord_spot(chord, cell),
        (OpenDialog::Keyswitch(_), Some(cell)) => keyswitch_spot(cell),
        _ => None,
    };
    Some(spot.unwrap_or(DialogSpot::Drawing))
}
