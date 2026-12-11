// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row in a list of names on a settings page.

use llamatron_strings::legends;

use crate::fields::controls::Control;
use crate::fields::field::Enter;

#[derive(Clone, Debug)]
pub(crate) enum ListedControl {
    Name(usize),
    Add,
}

impl Control for ListedControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn enter(&self) -> Option<Enter> {
        match self {
            ListedControl::Name(_) => Enter::with_legend(legends::LegendWord::EDIT),
            ListedControl::Add => Enter::with_legend(legends::LegendWord::ADD),
        }
    }

    fn list_index(&self) -> Option<usize> {
        match self {
            ListedControl::Name(index) => Some(*index),
            ListedControl::Add => None,
        }
    }

    fn is_last_in_list(&self) -> bool {
        matches!(self, ListedControl::Add)
    }
}
