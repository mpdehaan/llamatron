// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The prompt waiting described on the glass as a confirmation, a question answered by its buttons or a text typed in
//! its box; and a dialog that only tells something.

use llamatron_core::editing::text_limit::TextLimit;
use llamatron_model::commands::bars::CONFIRM_BUTTONS;
use llamatron_model::commands::command::Command;
use llamatron_model::commands::dialog::{Dialog, FileQuestion};
use llamatron_model::commands::pending_object::AnswerTitles;
use llamatron_session::prompts::PromptState;
use llamatron_strings::text::window::ActionTitle;

use crate::description::button_bar::{enabled_buttons, UiBarButton};
use crate::description::list::UiListDescription;
use crate::description::page::UiPageDescription;
use crate::description::subwindow::{
    UiFileLine, UiFilesPart, UiSubwindowDescription, UiSubwindowStyle, UiTextBox,
};
use crate::window::targets::{UiTargetId, UiTargetRange};

/// The answers' titles under a confirmation that asks for something typed, such as a number or a name: OK and Cancel,
/// in place of YES and NO (the user, 2026-12-13).
const TYPING_ANSWERS: AnswerTitles =
    AnswerTitles { accept: ActionTitle::OK, refuse: ActionTitle::CANCEL };

/// The prompt waiting in a confirmation: its title over its lines, the box containing the prompt's text where it has
/// one, in the prompt's area, taking at most the characters its limit says, and YES and NO, or OK and Cancel under
/// a box, the cursor on the prompt's answer button; one whose answers have titles of its own with those, its title in a
/// title bar; one about a file as `file_question` draws it.
pub fn confirmation_subwindow(
    title: &str,
    lines: &[String],
    prompt: &PromptState,
    limit: Option<TextLimit>,
) -> UiSubwindowDescription {
    let text_box = prompt.text().zip(limit).map(|(text, limit)| UiTextBox {
        target: UiTargetId(UiTargetRange::TextBox.first()),
        text,
        area: prompt.area(),
        longest: limit.longest(),
        is_on_last_line: false,
    });
    let (dialog, action) = (prompt.dialog(), prompt.button().command());
    let subwindow = match (&dialog.file, dialog.titles, prompt.text()) {
        (Some(file), ..) => file_question(dialog, file),
        (None, Some(titles), _) => {
            let (style, buttons) = (UiSubwindowStyle::Question, titled_answer_buttons(titles));
            UiSubwindowDescription::dialog(title, style, lines_look(lines), buttons)
        }
        (None, None, Some(_)) => plain_dialog(title, lines, titled_answer_buttons(TYPING_ANSWERS)),
        (None, None, None) => plain_dialog(title, lines, enabled_buttons(CONFIRM_BUTTONS)),
    };
    subwindow.asking(action, text_box)
}

/// A dialog of lines under its title, with its buttons.
fn plain_dialog(
    title: &str,
    lines: &[String],
    buttons: Vec<UiBarButton>,
) -> UiSubwindowDescription {
    UiSubwindowDescription::dialog(title, UiSubwindowStyle::Plain, lines_look(lines), buttons)
}

/// A question about a file: its icon and its title in a dark title bar, its line with the file's name underlined, and
/// its buttons under its own titles.
fn file_question(dialog: &Dialog, file: &FileQuestion) -> UiSubwindowDescription {
    let mut buttons = enabled_buttons(dialog.buttons);
    title_answers(&mut buttons, file.titles);
    for button in &mut buttons {
        if let (Command::Discard, Some(title)) = (button.action, file.discard) {
            button.title = title.to_string();
        }
    }
    let (style, look) = (UiSubwindowStyle::Question, lines_look(&[]));
    UiSubwindowDescription::dialog(&dialog.title, style, look, buttons).with_files(UiFilesPart {
        icon: file.icon,
        folder: None,
        line: dialog.message.first().map(|line| UiFileLine::new(line, &file.name)),
    })
}

/// YES and NO under a dialog's own titles, such as Import and Cancel.
pub fn titled_answer_buttons(titles: AnswerTitles) -> Vec<UiBarButton> {
    let mut buttons = enabled_buttons(CONFIRM_BUTTONS);
    title_answers(&mut buttons, titles);
    buttons
}

/// Give YES and NO among some buttons a dialog's own titles.
pub fn title_answers(buttons: &mut [UiBarButton], titles: AnswerTitles) {
    for button in buttons {
        match button.action {
            Command::Yes => button.title = titles.accept.to_string(),
            Command::No => button.title = titles.refuse.to_string(),
            _ => {}
        }
    }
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
