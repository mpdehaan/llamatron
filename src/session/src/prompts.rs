// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The prompt state machine: an operation run on a target asks its prompts one at a time, each reply checked into an
//! answer, and is applied once it asks nothing more, its change one undo step.

use llamatron_core::editing::refused::Refused;
use llamatron_model::addresses::scope::EditScope;
use llamatron_model::commands::operation::{Change, Operation, Request};
use llamatron_model::commands::outcome::Outcome;
use llamatron_model::commands::prompt::{Answer, Prompt};

use crate::set_session::SetSession;

/// An operation waiting on a prompt: the operation, its request so far, and the prompt shown.
#[derive(Clone)]
pub struct PromptState {
    operation: &'static Operation,
    request: Request,
    prompt: Prompt,
}

/// A reply to the prompt shown: a row of a choice by its place, or YES with the text typed in its box, empty where it
/// has none.
#[derive(Clone, Copy, Debug)]
pub enum Reply<'a> {
    Row(usize),
    Yes(&'a str),
}

impl PromptState {
    /// The title of the command waiting on the prompt.
    pub fn title(&self) -> &'static str {
        self.operation.title
    }

    /// The prompt shown.
    pub fn prompt(&self) -> &Prompt {
        &self.prompt
    }

    /// The answer a reply gives the prompt: the row's answer, or the text checked; nothing where the reply does not
    /// answer this prompt.
    fn answer(&self, reply: Reply<'_>) -> Option<Result<Answer, Refused>> {
        match (&self.prompt, reply) {
            (Prompt::Choose(choice), Reply::Row(row)) => {
                Some(Ok(choice.rows.get(row)?.answer.clone()))
            }
            (Prompt::Type(text_box), Reply::Yes(text)) => Some(text_box.check.answer(text)),
            (Prompt::Confirm(_), Reply::Yes(_)) => Some(Ok(Answer::Yes)),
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

    /// Answer the prompt waiting: its next prompt shown, or the operation's result once it asks nothing more; a text
    /// that is no answer refused. None while a prompt waits, or where none did.
    pub fn answer(&mut self, reply: Reply<'_>) -> Option<Result<Outcome, Refused>> {
        let state = self.prompt.take()?;
        let answer = match state.answer(reply)? {
            Ok(answer) => answer,
            Err(refused) => return Some(Err(refused)),
        };
        let mut request = state.request;
        request.answers.push(answer);
        self.ask_or_apply(state.operation, request)
    }

    /// The operation's next prompt of the request, waiting; or, where it asks nothing more, its change made.
    fn ask_or_apply(
        &mut self,
        operation: &'static Operation,
        request: Request,
    ) -> Option<Result<Outcome, Refused>> {
        match operation.prompt(self.document.scope(), &request) {
            Err(refused) => Some(Err(refused)),
            Ok(Some(prompt)) => {
                self.prompt = Some(PromptState { operation, request, prompt });
                None
            }
            Ok(None) => Some(self.apply(operation, &request)),
        }
    }

    /// What the operation does of the request: its request of the program, which changes nothing of the set; or its
    /// change of the set, made whole on a copy of the set or not at all, so that a refusal partway through changes
    /// nothing, and one undo step where it is made.
    fn apply(&mut self, operation: &Operation, request: &Request) -> Result<Outcome, Refused> {
        if let Change::Request(requesting) = operation.change() {
            return Ok(requesting(request));
        }
        let random = &mut self.random;
        let applied = self.document.change_set_in(|scope| {
            let mut changed = scope.setlist.clone();
            let mut copy = EditScope { setlist: &mut changed, song: scope.song.clone() };
            let outcome = operation.apply(&mut copy, request, random)?;
            scope.song = copy.song;
            *scope.setlist = changed;
            Ok(outcome)
        });
        if applied.is_ok() {
            self.document.record_edit();
        }
        applied
    }
}

#[cfg(test)]
mod tests {
    use llamatron_core::editing::refused::Refused;
    use llamatron_model::commands::operation::{Change, Operation, Request, Target};
    use llamatron_model::commands::outcome::ProgramRequest;
    use llamatron_model::file::constants::file_format::SetSectionWords;
    use llamatron_model::file::set_file::{QUIT, SAVE};
    use llamatron_strings::text::window::ActionTitle;

    use crate::set_session::SetSession;
    use crate::testing::fixtures::empty_set;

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
