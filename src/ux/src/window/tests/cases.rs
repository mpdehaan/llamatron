// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The window's runner of a case of a rule that the session decides: from the same starts, by the keys a person presses
//! and the clicks a person makes on what a dialog draws, with the same readings.

use llamatron_session::input::key::Key;
use llamatron_session::testing::reads::{Found, Read};
use llamatron_session::testing::starts::CaseStart;

use crate::testing::UiDescriptionReader;
use crate::window::input::UiClickCount;
use crate::window::UiWindow;

/// One thing a person does in the window: a key pressed, a text typed in the open box, or a text that the open dialog
/// draws clicked, by its place from 0 among those drawn alike, once or twice.
#[derive(Clone, Copy, Debug)]
pub(in crate::window) enum UiAct {
    Press(Key),
    Type(&'static str),
    Click(&'static str, usize, UiClickCount),
}

/// A case in the window: the page it starts on, what a person does there, and what the person then reads.
pub(in crate::window) type UiCase = (CaseStart, &'static [UiAct], &'static [Read]);

/// The window on the page of a start, after what a person does there.
pub(in crate::window) fn reader_after(start: CaseStart, acts: &[UiAct]) -> UiDescriptionReader {
    let session = start.page().expect("the tests' set has the page");
    let mut reader = UiDescriptionReader::of(UiWindow::new(session));
    for act in acts {
        let is_done = match *act {
            UiAct::Press(key) => {
                reader.press(key);
                true
            }
            UiAct::Type(text) => reader.type_in_box(text),
            UiAct::Click(text, place, clicks) => reader.click_in_dialog(text, place, clicks),
        };
        assert!(is_done, "{act:?} in {:#?}", reader.dialog_lines());
    }
    reader
}

/// Each case run in the window, every reading as its row says: a list's rows and whether a dialog is open as the page
/// shows them, the rest as the set has it.
pub(in crate::window) fn run_in_window(cases: &[UiCase]) {
    for (start, acts, reads) in cases {
        let reader = reader_after(*start, acts);
        for read in *reads {
            let found = match read {
                Read::DialogOpen(expected) => Found::new(&reader.is_subwindow_open(), expected),
                Read::Rows(expected) => Found::new(&reader.listed_rows(), expected),
                _ => read.found(&reader.window().session),
            };
            assert!(found.is_expected, "{read:?} after {acts:?} from {start:?}: {}", found.shown);
        }
    }
}
