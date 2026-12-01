// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! One of a list of choices as a row's control: `[` and `]` step through them and ENTER opens their picker. Its first
//! choice stands for the setting left out of the file.

use llamatron_model::file::data::Data;

use crate::fields::controls::{plainly_written, Control};
use crate::fields::field::{Edit, Field};
use crate::fields::question::Made;
use crate::widgets::controls::choice_field::Choice;

impl Control for Choice {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn adjusted(&self, offset: i64) -> Edit {
        Choice::adjusted(self, offset)
    }

    fn entered(&self, row: &Field) -> Made {
        Made::Asks(Choice::entered(self, &row.label))
    }

    fn written(&self, edit: &Edit) -> Option<Option<Data>> {
        let Edit::Choice(chosen) = edit else {
            return plainly_written(edit);
        };
        let is_first = self.choices.first() == Some(chosen);
        Some((!is_first).then(|| Data::text(chosen)))
    }

    fn choices(&self) -> Vec<String> {
        self.choices.clone()
    }

    fn names(&self) -> Vec<String> {
        self.names.clone().unwrap_or_default()
    }

    fn set_names(&mut self, names: Vec<String>) {
        self.names = Some(names);
    }
}
