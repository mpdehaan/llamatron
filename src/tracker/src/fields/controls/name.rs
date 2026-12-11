// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The row that shows the name of what the page edits. ENTER asks for a new name.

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
        Enter::with_legend(legends::LegendWord::RENAME)
    }

    fn enter_outcome(&self, _row: &Field) -> KeyOutcome {
        KeyOutcome::Rename
    }

    fn is_name(&self) -> bool {
        true
    }
}
