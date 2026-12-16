// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kinds of export the program offers, as facts it gives, and Export, the operation that chooses one, which only
//! the program carries out.

use llamatron_core::editing::refused::Refused;
use llamatron_strings::text::labels::PageName;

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

/// Export: the kind chosen among those the program offers, in its order; the program then asked to export it.
pub static EXPORT: Operation =
    Operation::asks_once(PageName::EXPORT, export_choice, Change::Request(export));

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
