// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog on the glass asking the prompt the session waits on, a question answered YES or a text typed in its box,
//! the session's prompt holding the text. Left and Right move the keys' cursor between YES and NO, ENTER answers with
//! the one under it, ESC refuses. A dialog may also only tell something.

use llamatron_core::editing::control::TextArea;
use llamatron_model::commands::bars::CONFIRM_BUTTONS;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::dialog::Dialog;
use llamatron_session::input::key::Key;
use llamatron_strings::text::window::ActionTitle;

use crate::description::button_bar::{enabled_buttons, UiBarButton};
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiSubwindowDescription, UiTextBox};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// An answer to a dialog asking to confirm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiAnswer {
    Yes,
    No,
}

impl UiAnswer {
    /// The button that gives the answer.
    fn action(self) -> Command {
        match self {
            UiAnswer::Yes => Command::Yes,
            UiAnswer::No => Command::No,
        }
    }
}

/// A confirmation open, showing the prompt the session waits on: its title, its lines, the answer the keys' cursor is
/// on, the area its box takes where it has several lines, and the most characters its box takes where they are
/// declared.
#[derive(Clone, Debug, PartialEq)]
pub struct UiConfirmation {
    title: String,
    lines: Vec<String>,
    cursor: UiAnswer,
    area: Option<TextArea>,
    longest: Option<usize>,
}

/// The answers' titles under a confirmation that asks for something typed, such as a number or a name: OK and Cancel,
/// in place of YES and NO (the user, 2026-12-13).
const TYPING_ANSWERS: [&str; 2] = [ActionTitle::OK, ActionTitle::CANCEL];

impl UiConfirmation {
    /// The prompt the session waits on, under its title with its lines under it.
    pub fn new(title: &str, lines: Vec<String>) -> UiConfirmation {
        let title = title.to_string();
        UiConfirmation { title, lines, cursor: UiAnswer::Yes, area: None, longest: None }
    }

    /// The confirmation, its box an area of several lines of a size, where it has one.
    pub fn in_area(self, area: Option<TextArea>) -> UiConfirmation {
        UiConfirmation { area, ..self }
    }

    /// The confirmation, its box taking at most a number of characters, where its value declares one.
    pub fn taking_at_most(self, longest: Option<usize>) -> UiConfirmation {
        UiConfirmation { longest, ..self }
    }

    /// The dialog: its title over its lines, the box holding the prompt's text where it has one, and YES and NO, the
    /// cursor on one.
    pub fn subwindow(&self, text: Option<String>) -> UiSubwindowDescription {
        let look = lines_look(&self.lines);
        let buttons = if text.is_some() { ok_cancel_buttons() } else { answer_buttons() };
        let text_box = text.map(|text| UiTextBox {
            target: UiTargetId(UiTargetRange::TextBox.first()),
            text,
            area: self.area,
            longest: self.longest.and_then(|longest| u32::try_from(longest).ok()),
        });
        UiSubwindowDescription::dialog(&self.title, look, buttons)
            .asking(self.cursor.action(), text_box)
    }

    /// A key: Left and Right move the cursor to YES or NO; ENTER answers with the one under it.
    pub fn press(&mut self, key: Key) -> Option<UiAnswer> {
        match key {
            Key::Left => self.cursor = UiAnswer::Yes,
            Key::Right => self.cursor = UiAnswer::No,
            Key::Enter => return Some(self.cursor),
            _ => {}
        }
        None
    }

    /// A text typed or pasted into the box, where the target is the box's, cut to as many characters as the box takes;
    /// none where it was not the box's.
    pub fn typed(&self, target: UiTargetId, text: String) -> Option<String> {
        let is_box = target == UiTargetId(UiTargetRange::TextBox.first());
        is_box.then(|| at_most(text, self.longest))
    }
}

/// A text cut to at most a number of characters, where there is one.
fn at_most(text: String, longest: Option<usize>) -> String {
    match longest {
        Some(longest) if text.chars().count() > longest => text.chars().take(longest).collect(),
        _ => text,
    }
}

/// YES and NO, as a dialog's buttons.
fn answer_buttons() -> Vec<UiBarButton> {
    enabled_buttons(CONFIRM_BUTTONS)
}

/// YES and NO titled OK and Cancel, as a dialog's buttons where it asks for something typed or picked.
pub fn ok_cancel_buttons() -> Vec<UiBarButton> {
    let mut buttons = answer_buttons();
    for (button, title) in buttons.iter_mut().zip(TYPING_ANSWERS) {
        button.title = title.to_string();
    }
    buttons
}

/// A notice's dialog, such as a refusal of deleting what is still used: its title over its lines, with its buttons,
/// closed with ESC.
pub fn notice_subwindow(notice: &Dialog) -> UiSubwindowDescription {
    let look = lines_look(&notice.message);
    UiSubwindowDescription::dialog(&notice.title, look, enabled_buttons(notice.buttons))
}

/// A dialog's lines, a row each.
fn lines_look(lines: &[String]) -> UiPageDescription {
    let rows = lines.iter().map(|line| vec![line.clone()]).collect();
    UiPageDescription::List(UiListDescription::of_rows(rows, UiTargetRange::DialogLines.first()))
}

#[cfg(test)]
mod tests {
    use super::{UiConfirmation, TYPING_ANSWERS};
    use crate::description::subwindow::UiSubwindowDescription;

    /// The titles of a confirmation's answers, as its dialog shows them.
    fn answers(confirmation: &UiConfirmation, text: Option<String>) -> Vec<String> {
        let UiSubwindowDescription::Open { buttons, .. } = confirmation.subwindow(text) else {
            panic!("a confirmation opens a dialog");
        };
        buttons.into_iter().map(|button| button.title).collect()
    }

    /// A dialog that asks for a value typed answers OK and Cancel; one that only asks answers YES and NO.
    #[test]
    fn a_typed_value_is_answered_ok_or_cancel_and_a_question_yes_or_no() {
        let typing = UiConfirmation::new("Tempo", Vec::new());
        assert_eq!(answers(&typing, Some(String::from("120"))), TYPING_ANSWERS);
        let asking = UiConfirmation::new("Delete?", Vec::new());
        assert_ne!(answers(&asking, None), TYPING_ANSWERS);
    }
}
