// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The kind of dialog that holds an object's settings, shown as a settings page's column with remarks above and below
//! them, and changes the set once answered; each such dialog declares only its object, its remarks and its answer.

use std::fmt::Debug;

use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;
use llamatron_core::editing::settings::Settings;

use crate::addresses::scope::EditScope;
use crate::commands::outcome::Outcome;
use crate::fields::field_edits::SettingEdit;
use crate::objects::setlist::Setlist;

/// Whether a remark is one of the dialog's main lines, or a detail drawn dim, as the text UI drew what a dialog only
/// mentions beside its main lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemarkWeight {
    Main,
    Detail,
}

/// One remark of a settings dialog: its text and its weight.
#[derive(Clone, Debug, PartialEq)]
pub struct Remark {
    pub text: String,
    pub weight: RemarkWeight,
}

impl Remark {
    pub fn new(text: String, weight: RemarkWeight) -> Remark {
        Remark { text, weight }
    }
}

/// The lines a settings dialog shows above its settings and below them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DialogRemarks {
    pub above: Vec<Remark>,
    pub below: Vec<Remark>,
}

/// The titles of a dialog's two answer buttons: the one that does what the dialog is for, then the one that refuses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AnswerTitles {
    pub accept: &'static str,
    pub refuse: &'static str,
}

/// An object a dialog edits: its title, its settings' rows and their edits, the remarks they lead to, its answer
/// buttons' titles, and what answering it does to the set. It goes with the session to the thread that serves it.
pub trait DialogObject: Debug + Send {
    /// The dialog's title.
    fn title(&self) -> &str;

    /// The titles of its two answer buttons.
    fn answer_titles(&self) -> AnswerTitles;

    /// Its settings' rows, in its layout's order, each with its setting.
    fn rows(&self) -> Vec<(SettingId, ResolvedRow)>;

    /// Its settings as they stand.
    fn settings(&self) -> &Settings;

    /// A person's edit of one of its settings stored, as a page's field stores it, on the set it will change; refused,
    /// and nothing changed, where the edit or the value is.
    fn edit(&mut self, edit: SettingEdit<'_>, setlist: &Setlist) -> Result<(), Refused>;

    /// The lines above its settings and below them, as its settings now stand.
    fn remarks(&self) -> DialogRemarks;

    /// The set changed as the dialog's settings say, with the outcome to show; refused, and nothing changed, where the
    /// set refuses it.
    fn answer(&self, edited: &mut EditScope<'_>) -> Result<Outcome, Refused>;

    /// A copy of the object.
    fn clone_box(&self) -> Box<dyn DialogObject>;
}

impl Clone for Box<dyn DialogObject> {
    fn clone(&self) -> Box<dyn DialogObject> {
        self.clone_box()
    }
}
