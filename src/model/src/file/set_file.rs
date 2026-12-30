// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The set's file as the program knows it, and the operations on files that only the program can do: Save, the writing
//! of a file chosen, Open, New and Quit, each asking first where the set or its file needs it.

use std::path::Path;

use llamatron_core::editing::refused::Refused;
use llamatron_strings::text::files;
use llamatron_strings::text::labels::{PageName, MSG_NEW_SET_BUTTON};
use llamatron_strings::text::window::ActionTitle;
use llamatron_strings::{fill, messages, named};

use crate::addresses::scope::ReadScope;
use crate::commands::bars::{CANCEL_FIRST_BUTTONS, UNSAVED_SET_BUTTONS};
use crate::commands::command::Command;
use crate::commands::dialog::{Answer, Dialog, FileQuestion};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{AfterSaving, Outcome, ProgramRequest, Status};
use crate::commands::pending_object::AnswerTitles;
use crate::file::file_job::ListedFiles;

/// The set's file as the program knows it: its path, none before it is first saved; whether the set has changes not
/// saved; whether the file is protected; whether it contains the set as it is now; and whether it was changed elsewhere
/// since it was opened or saved here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetFile {
    pub path: Option<String>,
    pub is_dirty: bool,
    pub is_protected: bool,
    pub holds_set: bool,
    pub is_changed_elsewhere: bool,
}

/// Write what a job writes at the path chosen: asked first where it replaces something that is there, then written.
pub static WRITE_FILE: Operation =
    Operation::asks_once(PageName::SAVE, replacing_question, Change::Request(write_file));

/// Save the set in its own file: asked first, of a file changed elsewhere, whether to write over it; then the set marked
/// saved where its file already contains it, as the status says, or else written to its file. Where a set with no file,
/// or with a protected one, goes is asked.
pub static SAVE: Operation =
    Operation::asks_once(PageName::SAVE, save_question, Change::Request(save));

/// Open: asked first where the set has unsaved changes, then the set file opened.
pub static OPEN: Operation =
    Operation::asks_once(PageName::OPEN, unsaved_question, Change::Request(open));

/// New: asked first, where the set has unsaved changes, whether to save them; then a new set started.
pub static NEW_SET: Operation =
    Operation::asks_once(MSG_NEW_SET_BUTTON, new_set_question, Change::Request(new_set));

/// Quit: asked first, where the set has unsaved changes, whether to save them; then the program quits.
pub static QUIT: Operation =
    Operation::asks_once(PageName::QUIT, quit_question, Change::Request(quit));

/// The words a person who leaves a set with unsaved changes is asked by: the question's title, the command it is asked
/// for, and the titles of the answers that save the set first and that discard its changes.
struct LeavingWords {
    title: &'static str,
    command: Command,
    save: &'static str,
    discard: &'static str,
}

/// Quit's words.
const QUIT_WORDS: LeavingWords = LeavingWords {
    title: files::MSG_QUIT_TITLE,
    command: Command::Quit,
    save: files::MSG_SAVE_THEN_QUIT_BUTTON,
    discard: files::MSG_QUIT_WITHOUT_SAVING_BUTTON,
};

/// New's words.
const NEW_SET_WORDS: LeavingWords = LeavingWords {
    title: files::MSG_NEW_SET_TITLE,
    command: Command::NewSet,
    save: files::MSG_SAVE_THEN_NEW_SET_BUTTON,
    discard: files::MSG_NEW_SET_WITHOUT_SAVING_BUTTON,
};

/// The set's file a request acts on.
fn set_file(target: &Target) -> Option<&SetFile> {
    match target {
        Target::File(file) | Target::Opening { file, .. } => Some(file),
        _ => None,
    }
}

/// The name of the file or folder at a path; the path where it has no name.
fn name_at(path: &str) -> String {
    let name = Path::new(path).file_name();
    name.map_or_else(|| path.to_string(), |name| name.to_string_lossy().to_string())
}

/// Save's question, as the file is now: whether to write over one changed elsewhere; none where it saves without asking.
fn save_question(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Some(file) = set_file(target) else { return Ok(None) };
    let Some(path) = &file.path else { return Ok(None) };
    if file.is_protected || !file.is_changed_elsewhere || file.holds_set {
        return Ok(None);
    }
    let line = files::MSG_FILE_CHANGED_ELSEWHERE;
    let question = replacing_file(path, Command::Save);
    let title = files::MSG_FILE_CHANGED_ELSEWHERE_TITLE;
    Ok(Some(Dialog::about_file(title, line, question, CANCEL_FIRST_BUTTONS)))
}

/// What a question whether to replace the file or folder at a path shows, for a command: Replace, or Cancel.
fn replacing_file(path: &str, command: Command) -> FileQuestion {
    let titles = AnswerTitles { accept: files::MSG_REPLACE_BUTTON, refuse: ActionTitle::CANCEL };
    FileQuestion { icon: command.icon(), name: name_at(path), titles, discard: None }
}

/// Save, as the file is now: where a set with no file or a copy of a protected one goes asked; a file containing the set
/// marked saved, the status saying so; else the set written to its file.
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

/// Whether to replace the file, or the files in the folder, that is there already; none where nothing is.
fn replacing_question(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Target::Writing(file) = target else { return Ok(None) };
    if !file.exists {
        return Ok(None);
    }
    let line = match file.job.listed {
        ListedFiles::OfKind(_) => files::MSG_FILE_EXISTS,
        ListedFiles::None => files::MSG_STEMS_EXIST,
    };
    let question = replacing_file(&file.path, file.job.command);
    Ok(Some(Dialog::about_file(file.job.title, line, question, CANCEL_FIRST_BUTTONS)))
}

/// The program asked to write at the path chosen.
fn write_file(request: &Request) -> Outcome {
    let Target::Writing(file) = &request.target else { return Outcome::default() };
    Outcome::requesting(ProgramRequest::WriteTo(file.path.clone()))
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

/// Whether to save a set with unsaved changes before it is left, naming its file; none where it has none.
fn leaving_question(target: &Target, words: &LeavingWords) -> Option<Dialog> {
    let file = set_file(target).filter(|file| file.is_dirty)?;
    let name = file.path.as_deref().map_or_else(|| files::MSG_THIS_SET.to_string(), name_at);
    let titles = AnswerTitles { accept: words.save, refuse: ActionTitle::CANCEL };
    let icon = words.command.icon();
    let question = FileQuestion { icon, name, titles, discard: Some(words.discard) };
    let line = files::MSG_SET_HAS_CHANGES;
    Some(Dialog::about_file(words.title, line, question, UNSAVED_SET_BUTTONS))
}

/// New's question.
fn new_set_question(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    Ok(leaving_question(target, &NEW_SET_WORDS))
}

/// Quit's question.
fn quit_question(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    Ok(leaving_question(target, &QUIT_WORDS))
}

/// A new set started, once the set is saved where that was answered, else at once.
fn new_set(request: &Request) -> Outcome {
    Outcome::requesting(match request.answers.first() {
        Some(Answer::Yes) => ProgramRequest::SaveThen(AfterSaving::NewSet),
        _ => ProgramRequest::NewSet,
    })
}

/// Quitting, once the set is saved where that was answered, else at once.
fn quit(request: &Request) -> Outcome {
    Outcome::requesting(match request.answers.first() {
        Some(Answer::Yes) => ProgramRequest::SaveThen(AfterSaving::Quit),
        _ => ProgramRequest::Quit,
    })
}
