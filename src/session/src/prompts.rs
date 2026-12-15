// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The prompt state machine: an operation run on a target asks its prompts one at a time, each reply checked into an
//! answer, and is applied once it asks nothing more, its change one undo step.

use llamatron_core::editing::refused::Refused;
use llamatron_model::commands::operation::{Operation, Request};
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
            (Prompt::Choose { rows, .. }, Reply::Row(row)) => {
                Some(Ok(rows.get(row)?.answer.clone()))
            }
            (Prompt::Type { check, .. }, Reply::Yes(text)) => Some(check.answer(text)),
            (Prompt::Confirm { .. }, Reply::Yes(_)) => Some(Ok(Answer::Yes)),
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
        match operation.prompt(self.document.setlist(), &request) {
            Err(refused) => Some(Err(refused)),
            Ok(Some(prompt)) => {
                self.prompt = Some(PromptState { operation, request, prompt });
                None
            }
            Ok(None) => Some(self.apply(operation, &request)),
        }
    }

    /// The operation's change of the set, one undo step where it is made.
    fn apply(&mut self, operation: &Operation, request: &Request) -> Result<Outcome, Refused> {
        let random = &mut self.random;
        let applied = self.document.change_set_in(|scope| operation.apply(scope, request, random));
        if applied.is_ok() {
            self.document.record_edit();
        }
        applied
    }
}
