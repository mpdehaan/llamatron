// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of export the program offers, as facts it gives; Export, the operation that chooses one; and the export
//! written into the folder chosen, asked first where it would write over a file a person may have worked in. Only the
//! program carries both out.

use llamatron_core::editing::refused::Refused;
use llamatron_strings::text::labels::PageName;
use llamatron_strings::{fill, messages, named};

use crate::addresses::scope::ReadScope;
use crate::commands::dialog::{Answer, ChoiceRow, Dialog};
use crate::commands::operation::{Change, Operation, Request, Target};
use crate::commands::outcome::{Outcome, ProgramRequest};

/// A kind of export as the program offers it: its label, and the key the program finds it by in its table of kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportOffer {
    pub label: &'static str,
    pub key: &'static str,
}

/// An export about to be written: its kind, by the key the program finds it by, the folder it goes to, and the file
/// there that a person is asked about before it is written over, none where nothing is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderExport {
    pub key: &'static str,
    pub folder: String,
    pub overwritten: Option<String>,
}

/// Export: the kind chosen among those the program offers, in its order; the program then asked to export it.
pub static EXPORT: Operation =
    Operation::asks_once(PageName::EXPORT, export_choice, Change::Request(export));

/// Export into the folder chosen: asked first where it writes over a file a person is asked about, then written.
pub static EXPORT_TO_FOLDER: Operation =
    Operation::asks_once(PageName::EXPORT, overwrite_question, Change::Request(write_export));

/// The kinds of export offered, each by its label, choosing it giving its key.
fn export_choice(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Target::Exports(offers) = target else { return Ok(None) };
    let rows = offers.iter().map(|offer| ChoiceRow {
        cells: vec![offer.label.to_string()],
        answer: Answer::Word(offer.key),
    });
    Ok(Some(Dialog::choice(PageName::EXPORT, rows.collect())))
}

/// The program asked to export the kind chosen, by its key.
fn export(request: &Request) -> Outcome {
    match request.answers.first() {
        Some(Answer::Word(key)) => Outcome::requesting(ProgramRequest::Export(key)),
        _ => Outcome::default(),
    }
}

/// Whether to write over the file there already, naming it; none where the export asks about none.
fn overwrite_question(_: ReadScope<'_>, target: &Target) -> Result<Option<Dialog>, Refused> {
    let Target::Exporting(FolderExport { overwritten: Some(path), .. }) = target else {
        return Ok(None);
    };
    let line = named(messages::MSG_EXPORT_IS_THERE, &[(fill::PATH, path.as_str().into())]);
    Ok(Some(Dialog::yes_no(messages::MSG_OVERWRITE_EXPORT_TITLE.to_string(), vec![line])))
}

/// The program asked to write the export into its folder.
fn write_export(request: &Request) -> Outcome {
    let Target::Exporting(export) = &request.target else { return Outcome::default() };
    let (key, folder) = (export.key, export.folder.clone());
    Outcome::requesting(ProgramRequest::WriteExport { key, folder })
}
