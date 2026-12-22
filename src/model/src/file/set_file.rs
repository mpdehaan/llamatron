// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's file as the program holds it, and the operations on it that only the program carries out: Save, Open,
//! New and Quit, each asking first as the file stands.

use llamatron_core::editing::refused::Refused;
use llamatron_strings::text::labels::{
    PageName, MSG_NEW_SET_BUTTON, MSG_QUIT_WITHOUT_SAVING_BUTTON, MSG_SAVE_AS_BUTTON,
    MSG_SAVE_THEN_QUIT_BUTTON,
};
use llamatron_strings::{fill, messages, named};

use crate::addresses::scope::ReadScope;
use crate::commands::dialog::{Answer, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{Outcome, ProgramRequest, Status};

/// The set's file as the program holds it: its path, none before it is first saved; whether the set has changes not
/// saved; whether a draft is held over the set, the song wizard's notes; whether the file is protected; whether it
/// holds the set as it stands; and whether it was changed elsewhere since it was opened or saved here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetFile {
    pub path: Option<String>,
    pub is_dirty: bool,
    pub is_drafting: bool,
    pub is_protected: bool,
    pub holds_set: bool,
    pub is_changed_elsewhere: bool,
}

/// A copy of the set to save at a path, and whether a file is there that a person has not been asked about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedCopy {
    pub path: String,
    pub overwrites: bool,
}

/// Save a copy at the path chosen: asked first where it writes over a file nothing asked about yet, then written.
pub static SAVE_COPY: Operation =
    Operation::asks_once(MSG_SAVE_AS_BUTTON, copy_question, Change::Request(save_copy));

/// Save: refused while a draft is held; asked first, of a protected file, whether to save a copy, and of a file changed
/// elsewhere, whether to write over it; then the system's chooser asked where a set with no file or a copy goes, the
/// set marked saved where its file already holds it, as the status says, or else written to its file.
pub static SAVE: Operation =
    Operation::asks_once(PageName::SAVE, save_question, Change::Request(save));

/// Open: asked first where the set has unsaved changes, then the set file opened.
pub static OPEN: Operation =
    Operation::asks_once(PageName::OPEN, unsaved_question, Change::Request(open)).closing_pages();

/// New: refused while a draft is held, asked first where the set has unsaved changes, then a new set started.
pub static NEW_SET: Operation =
    Operation::asks_once(MSG_NEW_SET_BUTTON, new_set_question, Change::Request(new_set))
        .closing_pages();

/// Quit: where the set has unsaved changes, a choice between quitting without saving and saving first; then quitting.
pub static QUIT: Operation =
    Operation::asks_once(PageName::QUIT, quit_choice, Change::Request(quit)).closing_pages();

/// The set's file a request acts on.
fn set_file(target: &Target) -> Option<&SetFile> {
    match target {
        Target::File(file) | Target::Opening { file, .. } => Some(file),
        _ => None,
    }
}

/// Save's question, as the file stands: whether to save a copy of a protected file, or to write over one changed
/// elsewhere; none where it saves without asking; refused while a draft is held.
fn save_question(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Some(file) = set_file(target) else { return Ok(None) };
    if file.is_drafting {
        return Err(Refused::said(messages::MSG_DRAFT_HELD.to_string()));
    }
    let Some(path) = &file.path else { return Ok(None) };
    let words = [(fill::PATH, path.as_str().into())];
    let question = if file.is_protected {
        let lines = vec![
            named(messages::MSG_PROTECTED_EXPLAINED, &words),
            messages::MSG_PROTECTED_SAVE_COPY_QUESTION.to_string(),
        ];
        Dialog::yes_no(messages::MSG_PROTECTED_TITLE.to_string(), lines)
    } else if file.is_changed_elsewhere && !file.holds_set {
        let lines = vec![named(messages::MSG_FILE_CHANGED_ELSEWHERE_QUESTION, &words)];
        Dialog::yes_no(messages::MSG_FILE_CHANGED_ELSEWHERE_TITLE.to_string(), lines)
    } else {
        return Ok(None);
    };
    Ok(Some(question))
}

/// Save, as the file stands: where a set with no file or a copy of a protected one goes asked of the system's chooser;
/// a file holding the set marked saved, the status saying so; else the set written to its file.
fn save(request: &Request) -> Outcome {
    let Some(file) = set_file(&request.target) else { return Outcome::default() };
    match &file.path {
        Some(path) if !file.is_protected && file.holds_set => {
            let said = named(messages::MSG_FILE_UNCHANGED, &[(fill::PATH, path.as_str().into())]);
            let status = Some(Status::Told(said));
            Outcome { status, ..Outcome::requesting(ProgramRequest::MarkSaved) }
        }
        Some(_) if !file.is_protected => Outcome::requesting(ProgramRequest::Write),
        _ => Outcome::requesting(ProgramRequest::ChooseSavePath),
    }
}

/// Whether to write a copy over the file at its path; none where there is nothing to ask about.
fn copy_question(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Target::SavingCopy(copy) = target else { return Ok(None) };
    let question = Dialog::overwrite(messages::MSG_OVERWRITE_FILE_TITLE, &copy.path);
    Ok(copy.overwrites.then_some(question))
}

/// The program asked to write the copy at its path.
fn save_copy(request: &Request) -> Outcome {
    let Target::SavingCopy(copy) = &request.target else { return Outcome::default() };
    Outcome::requesting(ProgramRequest::WriteCopy(copy.path.clone()))
}

/// Whether to go on where the set has unsaved changes, which would be lost; none where it has none.
fn unsaved_question(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let is_dirty = set_file(target).is_some_and(|file| file.is_dirty);
    let question = Dialog::yes_no(
        messages::MSG_UNSAVED_TITLE.to_string(),
        vec![messages::MSG_UNSAVED_CONTINUE.to_string()],
    );
    Ok(is_dirty.then_some(question))
}

/// The set file of the request opened.
fn open(request: &Request) -> Outcome {
    let Target::Opening { path, .. } = &request.target else { return Outcome::default() };
    Outcome::requesting(ProgramRequest::Open(path.clone()))
}

/// New's question: whether to go on over unsaved changes; refused while a draft is held.
fn new_set_question(scope: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    if set_file(target).is_some_and(|file| file.is_drafting) {
        return Err(Refused::said(messages::MSG_DRAFT_HELD.to_string()));
    }
    unsaved_question(scope, target)
}

/// A new set started.
fn new_set(_: &Request) -> Outcome {
    Outcome::requesting(ProgramRequest::NewSet)
}

/// Quit's choice where the set has unsaved changes: quitting without saving, or saving first.
fn quit_choice(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let is_dirty = set_file(target).is_some_and(|file| file.is_dirty);
    let answers = [MSG_QUIT_WITHOUT_SAVING_BUTTON, MSG_SAVE_THEN_QUIT_BUTTON];
    Ok(is_dirty.then(|| Dialog::of_words(messages::MSG_QUIT_WITHOUT_SAVING_TITLE, answers)))
}

/// Quitting, once the set is saved where that was chosen, else at once.
fn quit(request: &Request) -> Outcome {
    let saves_first = request.answers.first() == Some(&Answer::Word(MSG_SAVE_THEN_QUIT_BUTTON));
    let quitting = if saves_first { ProgramRequest::SaveThenQuit } else { ProgramRequest::Quit };
    Outcome::requesting(quitting)
}
