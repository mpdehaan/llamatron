// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The rows of a part of an object a person fills in before it changes the set, such as a player of a new song's band,
//! so that its fields are read, described and changed as every page's are, the change stored on the object alone.

use std::sync::Arc;

use llamatron_core::data::Data;
use llamatron_core::editing::facts::ResolvedRow;
use llamatron_core::editing::refused::Refused;
use llamatron_core::editing::setting::SettingId;

use crate::addresses::addressed::{SettingRows, SharedRows};
use crate::addresses::rows_address::RowsAddress;
use crate::addresses::scope::{EditScope, ReadScope};
use crate::commands::pending_object::SharedPending;

/// A part of a pending object that has settings of its own: its kind, by a word the object gives it, and its place
/// among the parts of the kind, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingPart {
    pub kind: &'static str,
    pub place: usize,
}

/// A field of a pending object: the part it is of, and the part's setting it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingField {
    pub part: PendingPart,
    pub setting: SettingId,
}

/// The rows of a part of a pending object, the object as it stood when its page was described.
#[derive(Clone, Debug)]
pub struct PendingRows {
    pub object: SharedPending,
    pub part: PendingPart,
}

impl PendingRows {
    /// The object as the change so far leaves it, else as it stood when its page was described.
    fn current(&self, changed: Option<&SharedPending>) -> SharedPending {
        changed.unwrap_or(&self.object).clone()
    }

    fn field(&self, setting: SettingId) -> PendingField {
        PendingField { part: self.part, setting }
    }
}

impl SettingRows for PendingRows {
    fn row(&self, scope: ReadScope<'_>, setting: SettingId) -> Option<ResolvedRow> {
        self.current(scope.pending()).row(self.field(setting), scope)
    }

    fn write(
        &self,
        edited: &mut EditScope<'_>,
        setting: SettingId,
        value: Option<Data>,
    ) -> Result<(), Refused> {
        let object = self.current(edited.pending.as_ref());
        let field = self.field(setting);
        let Some(scope) = edited.read_scope() else { return Ok(()) };
        let written = object.changed(|copy| copy.write(field, value.as_ref(), scope))?;
        edited.pending = Some(written);
        Ok(())
    }

    fn shared(&self) -> SharedRows {
        Arc::new(self.clone())
    }

    fn address(&self) -> RowsAddress {
        RowsAddress::Pending(self.part)
    }
}
