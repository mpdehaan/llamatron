// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The prompt waiting described on the glass as a confirmation, a question answered YES or a text typed in its box,
//! the prompt holding the text and the answer button its cursor is on; and a dialog that only tells something.

use llamatron_core::editing::text_limit::TextLimit;
use llamatron_model::commands::bars::CONFIRM_BUTTONS;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::dialog::Dialog;
use llamatron_model::commands::pending_object::AnswerTitles;
use llamatron_session::open_dialog::AnswerButton;
use llamatron_session::prompts::PromptState;
use llamatron_strings::text::window::ActionTitle;

use crate::description::button_bar::{enabled_buttons, UiBarButton};
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{UiSubwindowDescription, UiSubwindowStyle, UiTextBox};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The answers' titles under a confirmation that asks for something typed, such as a number or a name: OK and Cancel,
/// in place of YES and NO (the user, 2026-12-13).
const TYPING_ANSWERS: AnswerTitles =
    AnswerTitles { accept: ActionTitle::OK, refuse: ActionTitle::CANCEL };

/// The prompt waiting in a confirmation: its title over its lines, the box holding the prompt's text where it has one,
/// in the prompt's area, taking at most the characters its limit says, and YES and NO, or OK and Cancel
/// under a box, the cursor on the prompt's answer button.
pub fn confirmation_subwindow(
    title: &str,
    lines: &[String],
    prompt: &PromptState,
    limit: Option<TextLimit>,
) -> UiSubwindowDescription {
    let text = prompt.text();
    let buttons = if text.is_some() { ok_cancel_buttons() } else { answer_buttons() };
    let text_box = text.zip(limit).map(|(text, limit)| UiTextBox {
        target: UiTargetId(UiTargetRange::TextBox.first()),
        text,
        area: prompt.area(),
        longest: limit.longest(),
        is_on_last_line: false,
    });
    let action = answer_command(prompt.button());
    UiSubwindowDescription::dialog(title, UiSubwindowStyle::Plain, lines_look(lines), buttons)
        .asking(action, text_box)
}

/// The command of a dialog's answer button, which its cursor is on.
pub fn answer_command(button: AnswerButton) -> Command {
    match button {
        AnswerButton::Yes => Command::Yes,
        AnswerButton::No => Command::No,
    }
}

/// YES and NO, as a dialog's buttons.
fn answer_buttons() -> Vec<UiBarButton> {
    enabled_buttons(CONFIRM_BUTTONS)
}

/// YES and NO titled OK and Cancel, as a dialog's buttons where it asks for something typed or picked.
pub fn ok_cancel_buttons() -> Vec<UiBarButton> {
    titled_answer_buttons(TYPING_ANSWERS)
}

/// YES and NO under a dialog's own titles, such as Import and Cancel.
pub fn titled_answer_buttons(titles: AnswerTitles) -> Vec<UiBarButton> {
    let mut buttons = answer_buttons();
    for (button, title) in buttons.iter_mut().zip([titles.accept, titles.refuse]) {
        button.title = title.to_string();
    }
    buttons
}

/// A notice's dialog, such as a refusal of deleting what is still used: its title over its lines, with its buttons,
/// closed with ESC.
pub fn notice_subwindow(notice: &Dialog) -> UiSubwindowDescription {
    let look = lines_look(&notice.message);
    UiSubwindowDescription::dialog(
        &notice.title,
        UiSubwindowStyle::Plain,
        look,
        enabled_buttons(notice.buttons),
    )
}

/// A dialog's lines, a row each.
fn lines_look(lines: &[String]) -> UiPageDescription {
    let rows = lines.iter().map(|line| vec![line.clone()]).collect();
    UiPageDescription::List(UiListDescription::of_rows(rows, UiTargetRange::DialogLines.first()))
}

#[cfg(test)]
mod tests {
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::commands::dialog::{Check, Dialog};
    use llamatron_session::navigation::focus::FieldId;
    use llamatron_session::set_session::SetSession;

    use super::{confirmation_subwindow, TYPING_ANSWERS};
    use crate::description::subwindow::UiSubwindowDescription;

    /// The titles of the answers of the confirmation asking a dialog, as its dialog shows them.
    fn answers(dialog: Dialog) -> Vec<String> {
        let mut session = SetSession::new(empty_set());
        session.ask_in_box(FieldId::Name, dialog, None);
        let prompt = session.prompt().expect("the dialog is asked");
        let UiSubwindowDescription::Open { buttons, .. } =
            confirmation_subwindow("", &[], prompt, None)
        else {
            panic!("a confirmation opens a dialog");
        };
        buttons.into_iter().map(|button| button.title).collect()
    }

    /// A dialog that asks for a value typed answers OK and Cancel; one that only asks answers YES and NO.
    #[test]
    fn a_typed_value_is_answered_ok_or_cancel_and_a_question_yes_or_no() {
        let typing = Dialog::text_input(String::new(), String::new(), Check::Name);
        let typing_answers = [TYPING_ANSWERS.accept, TYPING_ANSWERS.refuse];
        assert_eq!(answers(typing), typing_answers);
        assert_ne!(answers(Dialog::yes_no(String::new(), Vec::new())), typing_answers);
    }
}
