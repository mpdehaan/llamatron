// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The prompt state machine: an operation run on a target asks its prompts one at a time, each reply checked into an
//! answer, and is applied once it asks nothing more, its change one undo step; a pattern page's question, and a page's
//! field typed in its box, ask their one prompt the same way, the answer handed back for the page's edit.

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::commands::dialog::{Answer, Dialog, DialogInput};
use llamatron_model::commands::operation::{Change, Operation, Request};
use llamatron_model::commands::outcome::Outcome;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::setlist::Setlist;

use crate::dialog_values::DialogValues;
use crate::navigation::focus::FieldId;
use crate::pattern_page::questions::PageQuestion;
use crate::set_session::SetSession;

/// What waits on a dialog, the dialog shown, and its values.
#[derive(Clone)]
pub struct PromptState {
    asking: Asking,
    dialog: Dialog,
    values: DialogValues,
}

/// What waits on a prompt: an operation with its request so far, a pattern page's question, or a page's field typed in
/// its box, whose edit the front end makes once answered.
#[derive(Clone)]
enum Asking {
    Operation { operation: &'static Operation, request: Request },
    Page(PageQuestion),
    Field(FieldId),
}

/// What a reply to the prompt led to: the operation's result, a pattern page's question with its answer, or a page's
/// field with the text typed in its box.
pub enum Answered {
    Operation(Result<Outcome, Refused>),
    Page(PageQuestion, Answer),
    Field(FieldId, String),
}

/// A reply to the prompt shown: YES, with the text its box holds where it has one, or a choice of its picker by the
/// key it stores, none for the choice that leaves a field's setting out.
#[derive(Clone, Copy, Debug)]
pub enum Reply<'a> {
    Yes,
    Choice(Option<&'a str>),
}

impl PromptState {
    /// What waits on a dialog, the dialog's values as it starts.
    fn new(asking: Asking, dialog: Dialog) -> PromptState {
        PromptState { asking, values: DialogValues::of(&dialog), dialog }
    }

    /// The dialog shown.
    pub fn dialog(&self) -> &Dialog {
        &self.dialog
    }

    /// Whether the dialog's picker marks the choice it opens on: a field's marks its value, as on its page; the
    /// dialog's own choice marks only one its values hold.
    pub fn marks_current(&self) -> bool {
        match self.dialog.input() {
            Some(DialogInput::Field(_)) => true,
            _ => self.values.has_choice(),
        }
    }

    /// The rows of settings the operation's target's fields show, which a field's prompt asks of; none for a page's
    /// question or a target with none.
    fn rows(&self) -> Option<SharedRows> {
        match &self.asking {
            Asking::Operation { request, .. } => request.target.rows(),
            Asking::Page(_) | Asking::Field(_) => None,
        }
    }

    /// The text in the dialog's box, empty where nothing is typed there; none for a question, which has no box.
    pub fn text(&self) -> Option<String> {
        self.dialog.input().map(|_| self.values.text())
    }

    /// The answer a reply gives the dialog: YES, a field's choice or text, or the dialog's own choice or text stored in
    /// its values and read back; nothing where the reply does not answer this dialog.
    fn answer(&mut self, reply: Reply<'_>, setlist: &Setlist) -> Option<Result<Answer, Refused>> {
        let text = self.values.text();
        match (self.dialog.input(), reply) {
            (Some(DialogInput::Choice(_)), Reply::Choice(key)) => {
                self.values.answer(&self.dialog, FieldEdit::Choose(key), setlist)
            }
            (Some(DialogInput::TextInput(_)), Reply::Yes) => {
                self.values.answer(&self.dialog, FieldEdit::Type(&text), setlist)
            }
            (None, Reply::Yes) => Some(Ok(Answer::Yes)),
            (Some(DialogInput::Field(_)), Reply::Yes) => Some(Ok(Answer::Text(text))),
            (Some(DialogInput::Field(_)), Reply::Choice(key)) => {
                Some(Ok(Answer::Choice(key.map(str::to_string))))
            }
            _ => None,
        }
    }
}

impl SetSession {
    /// Run an operation on a request, answered so far as it is: its next prompt shown and waiting, or, where it asks
    /// nothing more, its result, its change made. None while a prompt waits.
    pub fn run(
        &mut self,
        operation: &'static Operation,
        request: Request,
    ) -> Option<Result<Outcome, Refused>> {
        match operation.dialog(self.document.scope(), &request) {
            Err(refused) => Some(Err(refused)),
            Ok(Some(dialog)) => {
                let asking = Asking::Operation { operation, request };
                self.prompt = Some(PromptState::new(asking, dialog));
                None
            }
            Ok(None) => Some(self.apply(operation, &request)),
        }
    }

    /// The prompt waiting, where one is.
    pub fn prompt(&self) -> Option<&PromptState> {
        self.prompt.as_ref()
    }

    /// The facts of the field the prompt waiting asks by, as a page's field's: a setting of the operation's target, or
    /// the dialog's own choice or box; none for a question.
    pub fn prompted_row(&self) -> Option<ResolvedRow> {
        let state = self.prompt.as_ref()?;
        match state.dialog.input()? {
            DialogInput::Field(setting) => state.rows()?.row(self.document.scope(), *setting),
            DialogInput::Choice(_) | DialogInput::TextInput(_) => state.values.row(&state.dialog),
        }
    }

    /// Close the prompt waiting unanswered, as ESC refuses it: what waited on it is not done.
    pub fn close_prompt(&mut self) {
        self.prompt = None;
    }

    /// Ask a pattern page's question by its dialog, waiting on the answer.
    pub fn ask_on_page(&mut self, question: PageQuestion, dialog: Dialog) {
        self.prompt = Some(PromptState::new(Asking::Page(question), dialog));
    }

    /// Ask a page's field by the box its value is typed in, waiting on the text typed.
    pub fn ask_in_box(&mut self, field: FieldId, dialog: Dialog) {
        self.prompt = Some(PromptState::new(Asking::Field(field), dialog));
    }

    /// Put a text typed or pasted into the box of the prompt waiting in place of what it held; nothing where none waits.
    pub fn type_in_box(&mut self, text: String) {
        if let Some(state) = self.prompt.as_mut() {
            state.values.type_text(text);
        }
    }

    /// Answer the prompt waiting: an operation's next prompt shown, or its result once it asks nothing more; a page's
    /// question given its answer; a text that is no answer refused. None while a prompt waits, or where none did.
    pub fn answer(&mut self, reply: Reply<'_>) -> Option<Answered> {
        let mut state = self.prompt.take()?;
        let answer = match state.answer(reply, self.document.setlist())? {
            Ok(answer) => answer,
            Err(refused) => return Some(Answered::Operation(Err(refused))),
        };
        match state.asking {
            Asking::Operation { operation, mut request } => {
                request.answers.push(answer);
                self.run(operation, request).map(Answered::Operation)
            }
            Asking::Page(question) => Some(Answered::Page(question, answer)),
            Asking::Field(field) => Some(Answered::Field(field, state.values.text())),
        }
    }

    /// What the operation does of the request: its request of the program, which changes nothing of the set; or its
    /// change of the set, made as every edit is (`edit`).
    fn apply(&mut self, operation: &Operation, request: &Request) -> Result<Outcome, Refused> {
        if let Change::Request(requesting) = operation.change() {
            return Ok(requesting(request));
        }
        self.edit(|scope, random| operation.apply(scope, request, random))
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::refused::Refused;
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::commands::dialog::{Check, Dialog};
    use llamatron_model::commands::operation::{Change, Operation, Request, Target};
    use llamatron_model::commands::outcome::{Outcome, ProgramRequest};
    use llamatron_model::file::constants::file_format::SetSectionWords;
    use llamatron_model::file::set_file::{QUIT, SAVE};
    use llamatron_strings::text::window::ActionTitle;

    use crate::navigation::focus::FieldId;
    use crate::prompts::{Answered, PromptState, Reply};
    use crate::set_session::SetSession;

    /// A page's field asked in its box holds the text typed there in the prompt, which starts as the field's value and
    /// is handed back with the field on YES.
    #[test]
    fn a_fields_box_hands_back_the_text_typed_in_it() {
        let mut session = SetSession::new(empty_set());
        let (first, typed) = ("bass", "lead");
        let dialog = Dialog::text_input(String::new(), first.to_string(), Check::Name);
        session.ask_in_box(FieldId::Name, dialog);
        let held = session.prompt().and_then(PromptState::text);
        assert_eq!(held.as_deref(), Some(first), "the box starts with the field's value");
        session.type_in_box(typed.to_string());
        let Some(Answered::Field(field, text)) = session.answer(Reply::Yes) else {
            panic!("YES hands the field back");
        };
        assert_eq!((field, text.as_str()), (FieldId::Name, typed));
        assert!(session.prompt().is_none(), "nothing waits once answered");
    }

    /// An operation that copies each of the set's patterns, then is refused.
    static COPIES_THEN_REFUSES: Operation = Operation::immediate(
        ActionTitle::FRACTURE,
        Change::Edit(|scope, _, _| {
            for name in scope.setlist.names_of(SetSectionWords::PATTERNS) {
                scope.setlist.copy_listed(SetSectionWords::PATTERNS, &name)?;
            }
            Err(Refused::said(String::new()))
        }),
    );

    /// An operation that asks YES or NO, then copies each of the set's patterns.
    static ASKS_THEN_COPIES: Operation = Operation::asks_once(
        ActionTitle::FRACTURE,
        |_, _| Ok(Some(Dialog::yes_no(String::new(), Vec::new()))),
        Change::Edit(|scope, _, _| {
            for name in scope.setlist.names_of(SetSectionWords::PATTERNS) {
                scope.setlist.copy_listed(SetSectionWords::PATTERNS, &name)?;
            }
            Ok(Outcome::default())
        }),
    );

    /// A prompt closed unanswered, as ESC closes it, leaves nothing waiting: a YES after it answers nothing and
    /// changes nothing.
    #[test]
    fn a_prompt_closed_unanswered_leaves_nothing_waiting() {
        let mut session = SetSession::new(empty_set());
        let before = session.document.setlist().clone();
        let result = session.run(&ASKS_THEN_COPIES, Request::new(Target::Song));
        assert!(result.is_none(), "the operation waits on its question");
        session.close_prompt();
        assert!(session.prompt().is_none(), "nothing waits");
        assert!(session.answer(Reply::Yes).is_none(), "a YES answers nothing");
        assert_eq!(session.document.setlist(), &before, "the set is as it was");
    }

    /// An operation refused partway through its change leaves the set as it was, unsaved changes and history alike.
    #[test]
    fn a_refusal_partway_through_an_operation_changes_nothing() {
        let mut session = SetSession::new(empty_set());
        let before = session.document.setlist().clone();
        let result = session.run(&COPIES_THEN_REFUSES, Request::new(Target::Song));
        assert!(matches!(result, Some(Err(_))), "the operation is refused");
        assert_eq!(session.document.setlist(), &before, "the set is as it was");
        assert!(!session.document.is_dirty(), "nothing is unsaved");
    }

    /// Quit on a set with no unsaved changes asks nothing and asks the program to quit, changing nothing of the set.
    #[test]
    fn an_operation_asking_the_program_changes_nothing_of_the_set() {
        let mut session = SetSession::new(empty_set());
        let before = session.document.setlist().clone();
        let result = session.run(&QUIT, Request::new(Target::File(session.set_file())));
        let outcome = result.expect("Quit asks nothing").expect("Quit is not refused");
        assert_eq!(outcome.request, Some(ProgramRequest::Quit));
        assert_eq!(session.document.setlist(), &before, "the set is as it was");
        assert!(!session.document.is_dirty(), "nothing is unsaved");
    }

    /// Save while the song wizard's notes are open is refused before it asks anything.
    #[test]
    fn save_while_a_draft_is_held_is_refused() {
        let mut session = SetSession::new(empty_set());
        session.open_draft(empty_set());
        let result = session.run(&SAVE, Request::new(Target::File(session.set_file())));
        assert!(matches!(result, Some(Err(_))), "Save is refused");
        assert!(session.prompt().is_none(), "nothing is asked");
    }
}
