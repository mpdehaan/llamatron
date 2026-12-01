// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A line of text as a row's control: ENTER asks for it typed, and Bksp leaves its blank.

use crate::fields::controls::Control;
use crate::fields::field::{Edit, Field};
use crate::fields::question::Made;
use crate::widgets::controls::text_field::TypedText;

impl Control for TypedText {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn entered(&self, row: &Field) -> Made {
        Made::Asks(TypedText::entered(self, &row.label))
    }

    fn cleared(&self) -> Edit {
        TypedText::cleared(self)
    }
}
