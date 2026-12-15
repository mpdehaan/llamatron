// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A dialog asking before an action, in the tracker's words, on the glass: the song page's Save (naming the set's
//! file) and Save As (asking the file's name in a box, the set's file name in it first), and the lists' edits.
//! Left and Right move the keys' cursor between YES and NO, ENTER answers with the one under it, ESC refuses. YES does
//! the list's edit it asks before, such as a deletion or a rename by the name in its box; where the dialog types a
//! field's value in its box, stores it; where it asks before opening a set over unsaved changes, opens it; where it
//! asks an edit's question, answers it with the text of its box; any other action is not built yet. A dialog may also
//! only tell something.

use llamatron_strings::text::labels::{PageName, MSG_SAVE_AS_BUTTON};
use llamatron_strings::text::messages::{
    MSG_SAVE_AS_PROMPT, MSG_UNSAVED_CONTINUE, MSG_UNSAVED_TITLE,
};
use llamatron_strings::text::window::ActionTitle;

use crate::actions::bars::CONFIRM_BUTTONS;
use crate::actions::{UiActionId, UiActionStanding};
use crate::description::button_bar::UiBarButton;
use crate::description::details::UiTextArea;
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiSubwindowDescription, UiTextBox};
use crate::keys::constants::{ENTER, LEFT, RIGHT};
use crate::window::cursor_place::UiFieldName;
use crate::window::list_edits::UiListEdit;
use crate::window::questions::UiQuestion;
use crate::window::targets::UiTargetId;
use crate::window::UiWindow;

/// The target of Save As's box, and the first of the dialog's lines', past Help's.
const BOX_TARGET: u32 = 8690;
const FIRST_LINE_TARGET: u32 = 8700;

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

/// A confirmation open: its title, its lines, the text of its box where it asks for one, the title of the action it
/// asks before, the answer the keys' cursor is on, the list's edit YES does where it asks before one, the field its box
/// types a value into, where YES stores it, and the set file YES opens where it asks before opening one over unsaved
/// changes.
#[derive(Clone, Debug, PartialEq)]
pub struct UiConfirmation {
    title: String,
    lines: Vec<String>,
    text: Option<String>,
    pub action: &'static str,
    cursor: UiAnswer,
    pub edit: Option<UiListEdit>,
    field: Option<UiFieldName>,
    pub opens: Option<String>,
    area: Option<UiTextArea>,
    question: Option<UiQuestion>,
}

/// The answers' titles under a confirmation that asks for something typed, such as a number or a name: OK and Cancel,
/// in place of YES and NO (the user, 2026-12-13).
const TYPING_ANSWERS: [&str; 2] = [ActionTitle::OK, ActionTitle::CANCEL];

impl UiConfirmation {
    /// A field's value typed in a box, as the text UI's prompt types it: titled as the field's prompt, its value first.
    pub fn typing(title: &str, text: String, field: UiFieldName) -> UiConfirmation {
        let asked = UiConfirmation::asking(title, Vec::new(), Some(text), ActionTitle::OK);
        UiConfirmation { field: Some(field), ..asked }
    }

    /// The confirmation, its box an area of several lines of a size, where it has one.
    pub fn in_area(self, area: Option<UiTextArea>) -> UiConfirmation {
        UiConfirmation { area, ..self }
    }

    /// The field the box types into and the text typed, where the confirmation types a field's value.
    pub fn typed(&self) -> Option<(UiFieldName, String)> {
        Some((self.field.clone()?, self.text.clone()?))
    }

    /// Save's: titled Save, naming the set's file.
    pub fn save(window: &UiWindow) -> UiConfirmation {
        let lines = vec![window.set_name()];
        UiConfirmation::asking(PageName::SAVE, lines, None, PageName::SAVE)
    }

    /// Save As's: the tracker's prompt, its box holding the set's file name first.
    pub fn save_as(window: &UiWindow) -> UiConfirmation {
        let text = Some(window.set_name());
        UiConfirmation::asking(MSG_SAVE_AS_PROMPT, Vec::new(), text, MSG_SAVE_AS_BUTTON)
    }

    fn asking(
        title: &str,
        lines: Vec<String>,
        text: Option<String>,
        action: &'static str,
    ) -> UiConfirmation {
        UiConfirmation {
            title: title.to_string(),
            lines,
            text,
            action,
            cursor: UiAnswer::Yes,
            edit: None,
            field: None,
            opens: None,
            area: None,
            question: None,
        }
    }

    /// A list's edit asked before: its title and lines, and the name in its box where it asks for one.
    pub fn of_edit(
        title: &str,
        lines: Vec<String>,
        text: Option<String>,
        edit: UiListEdit,
    ) -> UiConfirmation {
        let asked = UiConfirmation::asking(title, lines, text, edit.title());
        UiConfirmation { edit: Some(edit), ..asked }
    }

    /// Opening a set file over a set with unsaved changes: the tracker's question, YES opening the file.
    pub fn discard_for(path: String) -> UiConfirmation {
        let lines = vec![MSG_UNSAVED_CONTINUE.to_string()];
        let asked = UiConfirmation::asking(MSG_UNSAVED_TITLE, lines, None, PageName::OPEN);
        UiConfirmation { opens: Some(path), ..asked }
    }

    /// The text of its box, where it has one.
    pub fn text(&self) -> Option<&str> {
        self.text.as_deref()
    }

    /// One asking an edit's question, titled and with lines under the title, which YES answers.
    pub fn of_question(question: UiQuestion, title: &str, lines: Vec<String>) -> UiConfirmation {
        let asked = UiConfirmation::asking(title, lines, None, question.action());
        UiConfirmation { question: Some(question), ..asked }
    }

    /// The confirmation asking a text in a box, which starts with a text in it.
    pub fn with_text(self, text: String) -> UiConfirmation {
        UiConfirmation { text: Some(text), ..self }
    }

    /// The edit's question it asks, where it asks one.
    pub fn question(&self) -> Option<&UiQuestion> {
        self.question.as_ref()
    }

    /// The dialog: its title over its lines, the box where it has one, and YES and NO, the cursor on one.
    pub fn subwindow(&self) -> UiSubwindowDescription {
        let look = lines_look(&self.lines);
        let buttons = if self.text.is_some() { ok_cancel_buttons() } else { answer_buttons() };
        let text_box = self.text.clone().map(|text| UiTextBox {
            target: UiTargetId(BOX_TARGET),
            text,
            area: self.area,
        });
        UiSubwindowDescription::dialog(&self.title, look, buttons)
            .asking(self.cursor.action(), text_box)
    }

    /// A refusal, such as of deleting what is still used, titled, with its lines and no answer: ESC closes it.
    pub fn refusal(title: &str, lines: &[String]) -> UiSubwindowDescription {
        UiSubwindowDescription::dialog(title, lines_look(lines), Vec::new())
    }

    /// A key: Left and Right move the cursor to YES or NO; ENTER answers with the one under it.
    pub fn press(&mut self, key: &str) -> Option<UiAnswer> {
        match key {
            LEFT => self.cursor = UiAnswer::Yes,
            RIGHT => self.cursor = UiAnswer::No,
            ENTER => return Some(self.cursor),
            _ => {}
        }
        None
    }

    /// Take a text typed into the box, where the target is the box's; whether it was.
    pub fn type_into(&mut self, target: UiTargetId, text: String) -> bool {
        let is_box = target == UiTargetId(BOX_TARGET) && self.text.is_some();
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

/// A dialog telling something, as the tracker's message dialog does: its title over its lines, closed with ESC.
pub fn telling(title: &str, lines: &[&str]) -> UiSubwindowDescription {
    let lines: Vec<String> = lines.iter().map(|line| line.to_string()).collect();
    UiSubwindowDescription::dialog(title, lines_look(&lines), Vec::new())
}

/// A dialog's lines, a row each.
fn lines_look(lines: &[String]) -> UiPageDescription {
    let rows = lines.iter().map(|line| vec![line.clone()]).collect();
    UiPageDescription::List(UiListDescription::of_rows(rows, FIRST_LINE_TARGET))
}

#[cfg(test)]
mod tests {
    use llamatron_strings::text::window::ActionTitle;

    use super::{UiConfirmation, TYPING_ANSWERS};
    use crate::description::subwindow::UiSubwindowDescription;
    use crate::window::cursor_place::UiFieldName;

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
        let field = UiFieldName { heading: None, label: String::from("Tempo") };
        let typing = UiConfirmation::typing("Tempo", String::from("120"), field);
        assert_eq!(answers(&typing), TYPING_ANSWERS);
        let asking = UiConfirmation::asking("Delete?", Vec::new(), None, ActionTitle::OK);
        assert_ne!(answers(&asking), TYPING_ANSWERS);
    }
}
