// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of a list of names among the settings: one of the list's names, or the + row that ends the list. Each is
//! drawn as a plain setting's line.

use llamatron_strings::legends;

use crate::fields::controls::Control;
use crate::fields::field::Enter;

#[derive(Clone, Debug)]
pub(crate) enum ListedControl {
    /// One of the list's names, by its place in the list.
    Name(usize),
    /// The + row under the names.
    Add,
}

impl Control for ListedControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn enter(&self) -> Option<Enter> {
        match self {
            ListedControl::Name(_) => Enter::with_legend(legends::What::EDIT),
            ListedControl::Add => Enter::with_legend(legends::What::ADD),
        }
    }

    fn list_index(&self) -> Option<usize> {
        match self {
            ListedControl::Name(place) => Some(*place),
            ListedControl::Add => None,
        }
    }

    fn is_last_in_list(&self) -> bool {
        matches!(self, ListedControl::Add)
    }
}
