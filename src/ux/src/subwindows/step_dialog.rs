// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The dialogs of a pattern's step, the Chord dialog and the Keyswitch dialog, each drawn on the glass as the text UI
//! draws it, its cursor marked, with OK and Cancel at its foot.

use llamatron_document::Document;
use llamatron_drawing::text::Text;
use llamatron_model::objects::pattern::step_rows::StepWrite;
use llamatron_model::pages::PATTERN_PAGE;
use llamatron_session::input::key::Key;
use llamatron_session::set_session::SetSession;

use crate::description::details::UiPageStripe;
use crate::description::grid::{UiCharacterGrid, UiGridMark, UiGridSpan};
use crate::description::page::UiPageDescription;
use crate::description::subwindow::UiSubwindowDescription;
use crate::looks::bespoke::{character_grid, drawn_page};
use crate::subwindows::chord::UiChordDialog;
use crate::subwindows::confirmation::{ok_cancel_buttons, UiAnswer};
use crate::subwindows::keyswitch::UiKeyswitchDialog;
use crate::window::input::{UiClickCount, UiPointerPress};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// A dialog of a pattern's step, open.
#[derive(Clone, Debug, PartialEq)]
pub enum UiStepDialog {
    Chord(Box<UiChordDialog>),
    Keyswitch(UiKeyswitchDialog),
}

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

impl UiStepDialog {
    /// The dialog as it shows now.
    pub fn subwindow(&self, document: &Document) -> UiSubwindowDescription {
        match self {
            UiStepDialog::Chord(chord) => chord.subwindow(document),
            UiStepDialog::Keyswitch(keyswitch) => keyswitch.subwindow(),
        }
    }

    /// A key in the dialog; YES where it answers it.
    pub fn press(&mut self, session: &mut SetSession, key: Key) -> Option<UiAnswer> {
        match self {
            UiStepDialog::Chord(chord) => chord.press(session, key),
            UiStepDialog::Keyswitch(keyswitch) => keyswitch.press(key),
        }
    }

    /// A click in the dialog, on a character of its drawing; whether it was on its drawing. The second click of a double
    /// click does nothing more, so that a double click flips a tension or a slot once (2554).
    pub fn click(&mut self, session: &mut SetSession, press: &UiPointerPress) -> bool {
        if press.target != self.target() {
            return false;
        }
        let Some(cell) = press.cell.filter(|_| press.clicks == UiClickCount::Single) else {
            return true;
        };
        match self {
            UiStepDialog::Chord(chord) => chord.click(session, cell),
            UiStepDialog::Keyswitch(keyswitch) => keyswitch.click(cell),
        }
        true
    }

    /// The target the dialog's drawing is clicked by.
    fn target(&self) -> UiTargetId {
        let range = match self {
            UiStepDialog::Chord(_) => UiTargetRange::ChordDrawing,
            UiStepDialog::Keyswitch(_) => UiTargetRange::KeyswitchDrawing,
        };
        UiTargetId(range.first())
    }

    /// ESC: closes the Chord dialog's fly-out alone, where it is open; whether it did.
    pub fn close_flyout(&mut self, session: &mut SetSession) -> bool {
        match self {
            UiStepDialog::Chord(chord) => chord.close_flyout(session),
            UiStepDialog::Keyswitch(_) => false,
        }
    }

    /// The dialog answered, OK or YES keeping its choice and Cancel or NO putting the step back: the Chord dialog
    /// writes its step as it goes; the Keyswitch dialog gives back what YES writes to its step.
    pub fn answer(&self, session: &mut SetSession, answer: UiAnswer) -> Option<StepWrite> {
        match self {
            UiStepDialog::Chord(chord) => {
                chord.answer(session, answer);
                None
            }
            UiStepDialog::Keyswitch(keyswitch) => keyswitch.answer(answer),
        }
    }
}
