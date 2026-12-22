// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a front end does for the commands the session performs, where what a command needs is the front end's until
//! the cursor's place (C4) and the dialogs (C5) are the session's: what the cursor is on, running an operation with its
//! prompts and result, and each kind of action that reads where the cursor stands or what a dialog shows.

use llamatron_model::commands::action::{DialogAnswer, EditRequest, Modal, Move, TargetKind};
use llamatron_model::commands::operation::{Operation, Request, Target};
use llamatron_model::commands::outcome::ProgramRequest;

use crate::input::key::Key;
use crate::navigation::page_address::PageAddress;
use crate::set_session::SetSession;

/// A front end, as the session's command dispatcher performs a command through it.
pub trait CommandHost {
    /// The set the person has open.
    fn session(&mut self) -> &mut SetSession;

    /// What an operation acts on where the cursor stands; none where it stands on nothing of that kind.
    fn target(&self, kind: TargetKind) -> Option<Target>;

    /// Run an operation on a request: its prompt shown, or its result applied.
    fn run_operation(&mut self, operation: &'static Operation, request: Request);

    /// Move where the person is, a step back or on where the move goes either way.
    fn navigate(&mut self, to: Move, by: isize);

    /// Open a page over the page shown, the keys going to it.
    fn open_page(&mut self, address: PageAddress);

    /// Carry out what only the program can do.
    fn carry_out(&mut self, request: ProgramRequest);

    /// Open a dialog over the page.
    fn open_modal(&mut self, modal: Modal);

    /// Edit what the cursor is on.
    fn edit_under_cursor(&mut self, edit: EditRequest);

    /// Give a key to what the cursor is on, which does with it what its kind does.
    fn press_under_cursor(&mut self, key: Key);

    /// Answer the dialog open.
    fn answer_dialog(&mut self, answer: DialogAnswer);
}
