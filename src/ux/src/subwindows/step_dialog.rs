// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs of a pattern's step, the Chord dialog and the Keyswitch dialog, each drawn on the glass as the text UI
//! draws it, its cursor marked, with OK and Cancel at its foot; and a click on its drawing carried to the session.

use llamatron_drawing::text::Text;
use llamatron_model::pages::PATTERN_PAGE;
use llamatron_session::open_dialog::OpenDialog;
use llamatron_session::set_session::SetSession;

use crate::description::details::UiPageStripe;
use crate::description::grid::{UiCharacterGrid, UiGridMark, UiGridSpan};
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::looks::bespoke::{character_grid, drawn_page};
use crate::subwindows::chord::click_chord;
use crate::subwindows::confirmation::ok_cancel_buttons;
use crate::subwindows::keyswitch::click_keyswitch;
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

/// A click on the pattern's step dialog open, on a character of its drawing; whether it was on its drawing. The second
/// click of a double click does nothing more, so that a double click flips a tension or a slot once (2554).
pub fn click_step_dialog(session: &mut SetSession, press: &UiPointerPress) -> bool {
    let (range, click): (UiTargetRange, fn(&mut SetSession, _)) = match session.dialog() {
        Some(OpenDialog::Chord(_)) => (UiTargetRange::ChordDrawing, click_chord),
        Some(OpenDialog::Keyswitch(_)) => (UiTargetRange::KeyswitchDrawing, click_keyswitch),
        _ => return false,
    };
    if press.target != UiTargetId(range.first()) {
        return false;
    }
    if let Some(cell) = press.cell.filter(|_| press.clicks == UiClickCount::Single) {
        click(session, cell);
    }
    true
}
