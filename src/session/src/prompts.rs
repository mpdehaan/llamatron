// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The prompt state machine: an operation run on a target asks its prompts one at a time, each reply checked into an
//! answer, and is applied once it asks nothing more, its change one undo step; a pattern page's question asks its one
//! prompt the same way, its answer handed back for the page's edit.

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::addressed::SharedRows;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::commands::dialog::{Answer, Dialog, DialogInput};
use llamatron_model::commands::operation::{Change, Operation, Request};
use llamatron_model::commands::outcome::Outcome;
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::objects::setlist::Setlist;

use crate::dialog_values::DialogValues;
use crate::pattern_page::questions::PageQuestion;
use crate::set_session::SetSession;

/// What waits on a dialog, the dialog shown, and its values.
#[derive(Clone)]
pub struct PromptState {
    asking: Asking,
    dialog: Dialog,
    values: DialogValues,
}

/// What waits on a prompt: an operation with its request so far, or a pattern page's question, whose edit the front
/// end makes once answered.
#[derive(Clone)]
enum Asking {
    Operation { operation: &'static Operation, request: Request },
    Page(PageQuestion),
}

/// What a reply to the prompt led to: the operation's result, or a pattern page's question with its answer.
pub enum Answered {
    Operation(Result<Outcome, Refused>),
    Page(PageQuestion, Answer),
}

/// A reply to the prompt shown: YES with the text typed in its box, empty where it has none, or a choice of its picker
/// by the key it stores, none for the choice that leaves a field's setting out.
#[derive(Clone, Copy, Debug)]
pub enum Reply<'a> {
    Yes(&'a str),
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
            Asking::Page(_) => None,
        }
    }

    /// The answer a reply gives the dialog: YES, a field's choice or text, or the dialog's own choice or text stored in
    /// its values and read back; nothing where the reply does not answer this dialog.
    fn answer(&mut self, reply: Reply<'_>, setlist: &Setlist) -> Option<Result<Answer, Refused>> {
        match (self.dialog.input(), reply) {
            (Some(DialogInput::Choice(_)), Reply::Choice(key)) => {
                self.values.answer(&self.dialog, FieldEdit::Choose(key), setlist)
            }
            (Some(DialogInput::TextInput(_)), Reply::Yes(text)) => {
                self.values.answer(&self.dialog, FieldEdit::Type(text), setlist)
            }
            (None, Reply::Yes(_)) => Some(Ok(Answer::Yes)),
            (Some(DialogInput::Field(_)), Reply::Yes(text)) => {
                Some(Ok(Answer::Text(text.to_string())))
            }
            (Some(DialogInput::Field(_)), Reply::Choice(key)) => {
                Some(Ok(Answer::Choice(key.map(str::to_string))))
            }
            _ => None,
        }
    }
}

impl SetSession {
    /// Run an operation on a request, answered so far as it is: its next prompt shown, or, where it asks nothing more,
    /// its result. None while a prompt waits.
    pub fn run(
        &mut self,
        operation: &'static Operation,
        request: Request,
    ) -> Option<Result<Outcome, Refused>> {
        self.ask_or_apply(operation, request)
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
                self.ask_or_apply(operation, request).map(Answered::Operation)
            }
            Asking::Page(question) => Some(Answered::Page(question, answer)),
        }
    }

    /// The operation's next prompt of the request, waiting; or, where it asks nothing more, its change made.
    fn ask_or_apply(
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

    /// What the operation does of the request: its request of the program, which changes nothing of the set; or its
    /// change of the set, made whole on a copy of the set or not at all, so that a refusal partway through changes
    /// nothing, and one undo step where it changes the set; a change that leaves the set as it was leaves its unsaved
    /// changes as they were, and only ends an undo step it was continuing.
    fn apply(&mut self, operation: &Operation, request: &Request) -> Result<Outcome, Refused> {
        if let Change::Request(requesting) = operation.change() {
            return Ok(requesting(request));
        }
        let mut changed = self.document.setlist().clone();
        let song = self.document.current_song_name().to_string();
        let mut copy = EditScope { setlist: &mut changed, song: song.clone() };
        let outcome = operation.apply(&mut copy, request, self.document.random())?;
        let changed_song = copy.song;
        if changed != *self.document.setlist() || changed_song != song {
            self.document.change_set_in(|scope| {
                *scope.setlist = changed;
                scope.song = changed_song;
                Ok::<(), Refused>(())
            })?;
        }
        self.document.record_edit();
        Ok(outcome)
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::refused::Refused;
    use llamatron_document::testing::fixtures::empty_set;
    use llamatron_model::commands::dialog::Dialog;
    use llamatron_model::commands::operation::{Change, Operation, Request, Target};
    use llamatron_model::commands::outcome::{Outcome, ProgramRequest};
    use llamatron_model::file::constants::file_format::SetSectionWords;
    use llamatron_model::file::set_file::{QUIT, SAVE};
    use llamatron_strings::text::window::ActionTitle;

    use crate::prompts::Reply;
    use crate::set_session::SetSession;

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
        assert!(session.answer(Reply::Yes("")).is_none(), "a YES answers nothing");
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
        let file = session.document.set_file(session.is_drafting());
        let result = session.run(&QUIT, Request::new(Target::File(file)));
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
        let file = session.document.set_file(session.is_drafting());
        let result = session.run(&SAVE, Request::new(Target::File(file)));
        assert!(matches!(result, Some(Err(_))), "Save is refused");
        assert!(session.prompt().is_none(), "nothing is asked");
    }
}
