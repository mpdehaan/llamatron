// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog on the glass asking the prompt the session waits on, a question answered YES or a text typed in its box,
//! or a field's value typed in its box. Left and Right move the keys' cursor between YES and NO, ENTER answers with the
//! one under it, ESC refuses. YES answers the prompt with the text of its box, or stores the field's value typed. A
//! dialog may also only tell something.

use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::FieldName;
use llamatron_strings::text::window::ActionTitle;

use crate::actions::bars::CONFIRM_BUTTONS;
use crate::actions::{UiActionId, UiActionStanding};
use crate::description::button_bar::UiBarButton;
use crate::description::details::UiTextArea;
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
    fn action(self) -> UiActionId {
        match self {
            UiAnswer::Yes => UiActionId::Yes,
            UiAnswer::No => UiActionId::No,
        }
    }
}

/// What YES on a confirmation answers: the prompt the session waits on, or a field's value typed in its box.
#[derive(Clone, Debug, PartialEq)]
pub enum UiConfirmed {
    Prompt,
    Field(FieldName),
}

/// A confirmation open: its title, its lines, the text of its box where it asks for one, the answer the keys' cursor is
/// on, the area its box takes where it has several lines, and what YES answers.
#[derive(Clone, Debug, PartialEq)]
pub struct UiConfirmation {
    title: String,
    lines: Vec<String>,
    text: Option<String>,
    cursor: UiAnswer,
    area: Option<UiTextArea>,
    confirmed: UiConfirmed,
}

/// The answers' titles under a confirmation that asks for something typed, such as a number or a name: OK and Cancel,
/// in place of YES and NO (the user, 2026-12-13).
const TYPING_ANSWERS: [&str; 2] = [ActionTitle::OK, ActionTitle::CANCEL];

impl UiConfirmation {
    /// A prompt the session waits on asked in a dialog: its title, the lines under it, and the text of its box where
    /// it asks one typed.
    pub fn of_prompt(title: &str, lines: Vec<String>, text: Option<String>) -> UiConfirmation {
        UiConfirmation {
            title: title.to_string(),
            lines,
            text,
            cursor: UiAnswer::Yes,
            area: None,
            confirmed: UiConfirmed::Prompt,
        }
    }

    /// A field's value typed in a box, as the text UI's prompt types it: titled as the field's prompt, its value first.
    pub fn typing(title: &str, text: String, field: FieldName) -> UiConfirmation {
        let asked = UiConfirmation::of_prompt(title, Vec::new(), Some(text));
        UiConfirmation { confirmed: UiConfirmed::Field(field), ..asked }
    }

    /// The confirmation, its box an area of several lines of a size, where it has one.
    pub fn in_area(self, area: Option<UiTextArea>) -> UiConfirmation {
        UiConfirmation { area, ..self }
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

    /// Take a text typed into the box, where the target is the box's; whether it was.
    pub fn type_into(&mut self, target: UiTargetId, text: String) -> bool {
        let is_box = target == UiTargetId(UiTargetRange::TextBox.first()) && self.text.is_some();
        if is_box {
            self.text = Some(text);
        }
        is_box
    }
}

/// YES and NO, as a dialog's buttons.
fn answer_buttons() -> Vec<UiBarButton> {
    let ids = CONFIRM_BUTTONS.iter().copied().flatten();
    ids.filter_map(|id| UiBarButton::of(*id, UiActionStanding::Applies)).collect()
}

/// YES and NO titled OK and Cancel, as a dialog's buttons where it asks for something typed or picked.
pub fn ok_cancel_buttons() -> Vec<UiBarButton> {
    let mut buttons = answer_buttons();
    for (button, title) in buttons.iter_mut().zip(TYPING_ANSWERS) {
        button.title = title.to_string();
    }
    buttons
}

/// A dialog telling something, such as a notice or a refusal of deleting what is still used: its title over its lines,
/// with no answer, closed with ESC.
pub fn telling(title: &str, lines: &[String]) -> UiSubwindowDescription {
    UiSubwindowDescription::dialog(title, lines_look(lines), Vec::new())
}

/// A dialog's lines, a row each.
fn lines_look(lines: &[String]) -> UiPageDescription {
    let rows = lines.iter().map(|line| vec![line.clone()]).collect();
    UiPageDescription::List(UiListDescription::of_rows(rows, UiTargetRange::DialogLines.first()))
}

#[cfg(test)]
mod tests {
    use llamatron_session::navigation::focus::FieldName;

    use super::{UiConfirmation, TYPING_ANSWERS};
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
        let field = FieldName { heading: None, label: String::from("Tempo") };
        let typing = UiConfirmation::typing("Tempo", String::from("120"), field);
        assert_eq!(answers(&typing), TYPING_ANSWERS);
        let asking = UiConfirmation::of_prompt("Delete?", Vec::new(), None);
        assert_ne!(answers(&asking), TYPING_ANSWERS);
    }
}
