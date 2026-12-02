// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row of the name of the page's target, which ENTER asks a new name for.

use llamatron_strings::legends;

use crate::fields::controls::Control;
use crate::fields::field::{Enter, Field};
use crate::fields::question::KeyOutcome;

#[derive(Clone, Debug)]
pub(crate) struct NameControl;

impl Control for NameControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn enter(&self) -> Option<Enter> {
        Enter::with_legend(legends::What::RENAME)
    }

    fn enter_outcome(&self, _row: &Field) -> KeyOutcome {
        KeyOutcome::Rename
    }

    fn is_name(&self) -> bool {
        true
    }
}
