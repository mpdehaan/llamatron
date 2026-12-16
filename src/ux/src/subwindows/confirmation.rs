// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog on the glass asking the prompt the session waits on, a question answered YES or a text typed in its box,
//! or a field's value typed in its box. Left and Right move the keys' cursor between YES and NO, ENTER answers with the
//! one under it, ESC refuses. YES answers the prompt with the text of its box, or stores the field's value typed. A
//! dialog may also only tell something.

use llamatron_core::editing::control::TextArea;
use llamatron_model::commands::bars::CONFIRM_BUTTONS;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::dialog::Dialog;
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::FieldId;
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

/// What YES on a confirmation answers: the prompt the session waits on, or a field's value typed in its box.
#[derive(Clone, Debug, PartialEq)]
pub enum UiConfirmed {
    Prompt,
    Field(FieldId),
}

/// A confirmation open: its title, its lines, the text of its box where it asks for one, the answer the keys' cursor is
/// on, the area its box takes where it has several lines, the most characters its box takes where they are declared,
/// and what YES answers.
#[derive(Clone, Debug, PartialEq)]
pub struct UiConfirmation {
    title: String,
    lines: Vec<String>,
    text: Option<String>,
    cursor: UiAnswer,
    area: Option<TextArea>,
    longest: Option<usize>,
    confirmed: UiConfirmed,
}

/// The answers' titles under a confirmation that asks for something typed, such as a number or a name: OK and Cancel,
/// in place of YES and NO (the user, 2026-12-13).
const TYPING_ANSWERS: [&str; 2] = [ActionTitle::OK, ActionTitle::CANCEL];

impl UiConfirmation {
    /// A question the session waits on, under its title with its lines under it, answered YES or NO.
    pub fn question(title: &str, lines: Vec<String>) -> UiConfirmation {
        UiConfirmation::new(title, lines, None, UiConfirmed::Prompt)
    }

    /// A field's value typed in a box, titled as the field's prompt, its value first, YES answering what it confirms.
    pub fn typing(title: &str, text: String, confirmed: UiConfirmed) -> UiConfirmation {
        UiConfirmation::new(title, Vec::new(), Some(text), confirmed)
    }

    fn new(
        title: &str,
        lines: Vec<String>,
        text: Option<String>,
        confirmed: UiConfirmed,
    ) -> UiConfirmation {
        UiConfirmation {
            title: title.to_string(),
            lines,
            text,
            cursor: UiAnswer::Yes,
            area: None,
            longest: None,
            confirmed,
        }
    }

    /// The confirmation, its box an area of several lines of a size, where it has one.
    pub fn in_area(self, area: Option<TextArea>) -> UiConfirmation {
        UiConfirmation { area, ..self }
    }

    /// The confirmation, its box taking at most a number of characters, where its value declares one.
    pub fn taking_at_most(self, longest: Option<usize>) -> UiConfirmation {
        UiConfirmation { longest, ..self }
    }

    /// The text of its box, empty where it has none.
    pub fn text(&self) -> &str {
        self.text.as_deref().unwrap_or_default()
    }

    /// What YES answers.
    pub fn confirmed(&self) -> &UiConfirmed {
        &self.confirmed
    }

    /// The dialog: its title over its lines, the box where it has one, and YES and NO, the cursor on one.
    pub fn subwindow(&self) -> UiSubwindowDescription {
        let look = lines_look(&self.lines);
        let buttons = if self.text.is_some() { ok_cancel_buttons() } else { answer_buttons() };
        let text_box = self.text.clone().map(|text| UiTextBox {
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

    /// Take a text typed or pasted into the box, where the target is the box's, only as many of its characters as the
    /// box takes; whether it was the box's.
    pub fn type_into(&mut self, target: UiTargetId, text: String) -> bool {
        let is_box = target == UiTargetId(UiTargetRange::TextBox.first()) && self.text.is_some();
        if is_box {
            self.text = Some(at_most(text, self.longest));
        }
        is_box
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
    use llamatron_session::navigation::focus::FieldId;

    use super::{UiConfirmation, UiConfirmed, TYPING_ANSWERS};
    use crate::description::subwindow::UiSubwindowDescription;

    /// The titles of a confirmation's answers, as its dialog shows them.
    fn answers(confirmation: &UiConfirmation) -> Vec<String> {
        let UiSubwindowDescription::Open { buttons, .. } = confirmation.subwindow() else {
            panic!("a confirmation opens a dialog");
        };
        buttons.into_iter().map(|button| button.title).collect()
    }

    /// A dialog that asks for a value typed answers OK and Cancel; one that only asks answers YES and NO.
    #[test]
    fn a_typed_value_is_answered_ok_or_cancel_and_a_question_yes_or_no() {
        let field = UiConfirmed::Field(FieldId::Name);
        let typing = UiConfirmation::typing("Tempo", String::from("120"), field);
        assert_eq!(answers(&typing), TYPING_ANSWERS);
        let asking = UiConfirmation::question("Delete?", Vec::new());
        assert_ne!(answers(&asking), TYPING_ANSWERS);
    }
}
