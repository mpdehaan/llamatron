// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog asking before an action, in the tracker's words, on the glass: the song page's Save (naming the set's
//! file), Save As (asking the file's name in a box, the set's file name in it first) and Delete (naming the song).
//! Left and Right move the keys' cursor between YES and NO, ENTER answers with the one under it, ESC refuses. YES does
//! the action, which is not built yet.

use llamatron_strings::named;
use llamatron_strings::text::fill;
use llamatron_strings::text::labels::{PageName, MSG_SAVE_AS_BUTTON};
use llamatron_strings::text::legends::MSG_SONG_WHAT;
use llamatron_strings::text::messages::{MSG_DELETE_QUESTION, MSG_SAVE_AS_PROMPT};

use crate::actions::bars::CONFIRM_BUTTONS;
use crate::actions::{ActionId, ActionStanding};
use crate::description::button_bar::BarButton;
use crate::description::list::ListDescription;
use crate::description::page::PageDescription;
use crate::description::subwindow::{SubwindowDescription, TextBox};
use crate::keys::constants::{ENTER, LEFT, RIGHT};
use crate::window::targets::TargetId;
use crate::window::UxWindow;

/// The target of Save As's box, and the first of the dialog's lines', past Help's.
const BOX_TARGET: u32 = 8690;
const FIRST_LINE_TARGET: u32 = 8700;

/// An answer to a dialog asking to confirm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
}

impl Answer {
    /// The button that gives the answer.
    fn action(self) -> ActionId {
        match self {
            Answer::Yes => ActionId::Yes,
            Answer::No => ActionId::No,
        }
    }
}

/// A confirmation open: its title, its lines, the text of its box where it asks for one, the title of the action it
/// asks before, and the answer the keys' cursor is on.
#[derive(Clone, Debug, PartialEq)]
pub struct Confirmation {
    title: String,
    lines: Vec<String>,
    text: Option<String>,
    pub action: &'static str,
    cursor: Answer,
}

impl Confirmation {
    /// Save's: titled Save, naming the set's file.
    pub fn save(window: &UxWindow) -> Confirmation {
        let lines = vec![window.set_name().to_string()];
        Confirmation::asking(PageName::SAVE, lines, None, PageName::SAVE)
    }

    /// Save As's: the tracker's prompt, its box holding the set's file name first.
    pub fn save_as(window: &UxWindow) -> Confirmation {
        let text = Some(window.set_name().to_string());
        Confirmation::asking(MSG_SAVE_AS_PROMPT, Vec::new(), text, MSG_SAVE_AS_BUTTON)
    }

    /// Delete's, as the tracker asks before deleting a song: the song by its name.
    pub fn delete_song(name: &str, action: &'static str) -> Confirmation {
        let what = named(MSG_SONG_WHAT, &[(fill::NAME, name.into())]);
        let question = named(MSG_DELETE_QUESTION, &[(fill::WHAT, what.as_str().into())]);
        Confirmation::asking(&question, Vec::new(), None, action)
    }

    fn asking(
        title: &str,
        lines: Vec<String>,
        text: Option<String>,
        action: &'static str,
    ) -> Confirmation {
        Confirmation { title: title.to_string(), lines, text, action, cursor: Answer::Yes }
    }

    /// The dialog: its title over its lines, the box where it has one, and YES and NO, the cursor on one.
    pub fn subwindow(&self) -> SubwindowDescription {
        let rows = self.lines.iter().map(|line| vec![line.clone()]).collect();
        let look = PageDescription::List(ListDescription::of_rows(rows, FIRST_LINE_TARGET));
        let ids = CONFIRM_BUTTONS.iter().copied().flatten();
        let buttons = ids.filter_map(|id| BarButton::of(*id, ActionStanding::Applies)).collect();
        let text_box = self.text.clone().map(|text| TextBox { target: TargetId(BOX_TARGET), text });
        SubwindowDescription::dialog(&self.title, look, buttons)
            .asking(self.cursor.action(), text_box)
    }

    /// A key: Left and Right move the cursor to YES or NO; ENTER answers with the one under it.
    pub fn press(&mut self, key: &str) -> Option<Answer> {
        match key {
            LEFT => self.cursor = Answer::Yes,
            RIGHT => self.cursor = Answer::No,
            ENTER => return Some(self.cursor),
            _ => {}
        }
        None
    }

    /// Take a text typed into the box, where the target is the box's; whether it was.
    pub fn type_into(&mut self, target: TargetId, text: String) -> bool {
        let is_box = target == TargetId(BOX_TARGET) && self.text.is_some();
        if is_box {
            self.text = Some(text);
        }
        is_box
    }
}
