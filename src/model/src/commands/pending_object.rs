// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! An object a person fills in before it changes the set, such as a MIDI file's import: its settings shown as a dialog,
//! stored on the object alone while the set stays as it is, and the change of the set it makes once answered; and the
//! operation that answers one.

use std::fmt::Debug;
use std::ops::Deref;
use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::plain::PlainValue;
use llamatron_core::editing::refused::Refused;
use llamatron_strings::text::window::ActionTitle;

use crate::addresses::addressed::{SettingRows as _, SharedRows};
use crate::addresses::pending_rows::{PendingField, PendingPart, PendingRows};
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::operation::{Change, Operation, Target};
use crate::commands::outcome::Outcome;
use crate::pages::page_tab::{PageRow, PageTab};
use crate::pages::tab_builder::{TabBuilder, WantedTabs};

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

/// OK and Cancel, the answers of a dialog that titles them no other way.
impl Default for AnswerTitles {
    fn default() -> AnswerTitles {
        AnswerTitles { accept: ActionTitle::OK, refuse: ActionTitle::CANCEL }
    }
}

/// The rows of each part of a pending object, which its tabs place.
pub type PartRows<'a> = &'a dyn Fn(PendingPart) -> SharedRows;

/// What an object stores of its own in a field, by the field's row: its value, and whether it sets one.
fn own_value(row: Option<&ResolvedRow>) -> (&PlainValue, bool) {
    row.map_or((&PlainValue::Nothing, false), |row| (&row.own, row.is_set))
}

/// An object a person fills in before it changes the set: its title and tabs, the rows of its parts and the values
/// stored through them, and what answering it does to the set. It goes with the session to the thread that serves it.
pub trait PendingObject: Debug + Send + Sync + 'static {
    /// The title of its dialog.
    fn title(&self) -> &'static str;

    /// Adds its tabs, the first of which its dialog shows, each row read and changed through the rows given for a part
    /// of the object.
    fn add_tabs(&self, tabs: &mut TabBuilder, rows_of: PartRows<'_>, scope: ReadScope<'_>);

    /// The facts of a field's row; None where the object has no such part or setting.
    fn row(&self, field: PendingField, scope: ReadScope<'_>) -> Option<ResolvedRow>;

    /// A value stored in a field, for the set the object will change; refused, and nothing changed, where the row or
    /// the part refuses it.
    fn write(
        &mut self,
        field: PendingField,
        value: Option<&Data>,
        scope: ReadScope<'_>,
    ) -> Result<(), Refused>;

    /// The set changed as the object says, with the outcome to show; refused, and nothing changed, where the set
    /// refuses it.
    fn answer(&self, edited: &mut EditScope<'_>) -> Result<Outcome, Refused>;

    /// A copy of the object.
    fn clone_box(&self) -> Box<dyn PendingObject>;

    /// The lines its dialog shows above its settings and below them, as its settings now stand.
    fn remarks(&self) -> DialogRemarks {
        DialogRemarks::default()
    }

    /// The titles of its dialog's two answer buttons.
    fn answer_titles(&self) -> AnswerTitles {
        AnswerTitles::default()
    }
}

/// A pending object shared by the dialog that shows it and the rows its fields are changed through. Each change makes a
/// changed copy, so that two are equal only where nothing changed between them.
#[derive(Clone, Debug)]
pub struct SharedPending(Arc<dyn PendingObject>);

impl PartialEq for SharedPending {
    fn eq(&self, other: &SharedPending) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for SharedPending {}

impl Deref for SharedPending {
    type Target = dyn PendingObject;

    fn deref(&self) -> &Self::Target {
        self.0.as_ref()
    }
}

impl SharedPending {
    pub fn new(object: impl PendingObject) -> SharedPending {
        SharedPending(Arc::new(object))
    }

    /// The object with a change made on a copy of it; a refusal, and no copy, where the change is refused.
    pub fn changed(
        &self,
        change: impl FnOnce(&mut dyn PendingObject) -> Result<(), Refused>,
    ) -> Result<SharedPending, Refused> {
        let mut copy = self.0.clone_box();
        change(copy.as_mut())?;
        Ok(SharedPending(Arc::from(copy)))
    }

    /// The tabs wanted of the object's, each of their rows reading and changing the object as it is now.
    pub fn tabs(&self, wanted: WantedTabs, scope: ReadScope<'_>) -> Vec<PageTab> {
        let rows_of = |part| PendingRows { object: self.clone(), part }.shared();
        let mut tabs = TabBuilder::new(wanted);
        self.add_tabs(&mut tabs, &rows_of, scope);
        tabs.into_tabs()
    }

    /// The first field, as the object's tabs place them, whose value differs in another copy of the object; none where
    /// the two have the same values.
    pub fn first_changed_field(
        &self,
        other: &SharedPending,
        scope: ReadScope<'_>,
    ) -> Option<PendingField> {
        if self == other {
            return None;
        }
        let mut fields = [self, other].into_iter().flat_map(|object| object.placed_fields(scope));
        fields.find(|field| self.differs_in(other, *field, scope))
    }

    /// Whether the value of a field differs in another copy of the object.
    fn differs_in(&self, other: &SharedPending, field: PendingField, scope: ReadScope<'_>) -> bool {
        let (row, others) = (self.row(field, scope), other.row(field, scope));
        own_value(row.as_ref()) != own_value(others.as_ref())
    }

    /// Every field of the object's tabs, in order.
    fn placed_fields(&self, scope: ReadScope<'_>) -> Vec<PendingField> {
        let tabs = self.tabs(WantedTabs::Every, scope);
        let rows = tabs.iter().flat_map(PageTab::placed_rows);
        rows.filter_map(field_of_row).collect()
    }
}

/// The field of a row of a tab; none for a row of no setting of the object's.
fn field_of_row(row: &PageRow) -> Option<PendingField> {
    let PageRow::Setting { rows, setting } = row else { return None };
    match rows.address() {
        RowsAddress::Pending(part) => Some(PendingField { part, setting: *setting }),
        _ => None,
    }
}

/// Answer the object pending: the set changed as it says, and the object pending no more.
pub static ANSWER_PENDING: Operation = Operation::immediate(
    ActionTitle::APPLY,
    Change::Edit(|edited, request, _| match &request.target {
        Target::Pending(object) => {
            let outcome = object.answer(edited)?;
            edited.pending = None;
            Ok(outcome)
        }
        _ => Ok(Outcome::default()),
    }),
);
