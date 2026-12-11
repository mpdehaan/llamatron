// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row in a list of names on a settings page.

use llamatron_strings::legends;

use crate::fields::controls::FieldControl;
use crate::fields::field::EnterAction;

#[derive(Clone, Debug)]
pub(crate) enum NameRowControl {
    Name(usize),
    Add,
}

impl FieldControl for NameRowControl {
    fn cloned(&self) -> Box<dyn FieldControl> {
        Box::new(self.clone())
    }

    fn enter(&self) -> Option<EnterAction> {
        match self {
            NameRowControl::Name(_) => EnterAction::with_legend(legends::LegendWord::EDIT),
            NameRowControl::Add => EnterAction::with_legend(legends::LegendWord::ADD),
        }
    }

    fn list_index(&self) -> Option<usize> {
        match self {
            NameRowControl::Name(index) => Some(*index),
            NameRowControl::Add => None,
        }
    }

    fn is_last_in_list(&self) -> bool {
        matches!(self, NameRowControl::Add)
    }
}
