// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A whole number as a row's control: `[` and `]` step it by its strides, and ENTER asks for it typed, in a prompt
//! titled by the row's own title where it has one.

use crate::fields::controls::Control;
use crate::fields::field::{Edit, Field};
use crate::fields::question::Made;
use crate::widgets::controls::number_field::{Number, Strides};

impl Control for Number {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn adjusted(&self, offset: i64) -> Edit {
        Number::adjusted(self, offset)
    }

    fn entered(&self, row: &Field) -> Made {
        let title = row.title.as_deref().unwrap_or(&row.label);
        Made::Asks(Number::entered(self, title))
    }

    fn set_strides(&mut self, strides: Strides) {
        self.strides = strides;
    }
}
