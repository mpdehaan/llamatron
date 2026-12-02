// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A plain row: a label and a value whose keys its page says itself.

use crate::fields::controls::Control;

#[derive(Clone, Debug, Default)]
pub(crate) struct PlainControl {
    /// Whether `[` and `]` step the row, as its page says.
    stepped: bool,
}

impl Control for PlainControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn is_steppable(&self) -> bool {
        self.stepped
    }

    fn set_steppable(&mut self) {
        self.stepped = true;
    }
}
