// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row of a grid of steps with one choice for all of the steps: its label, and from the first step on screen the
//! value chosen, with the mark of a combo box after it.

use llamatron_strings::{fill, marks, named};

use crate::pattern_grid::{LabelKind, StepColumns};
use crate::text::{cell_width, Text};
use crate::{fit, Styles, SPACE};

pub struct WholeRowChoice {
    pub label: String,
    pub value: String,
    pub is_selected: bool,
}

fn marked(value: &str) -> String {
    named(marks::MSG_CHOICE_SHOWN, &[(fill::VALUE, value.into())])
}

impl WholeRowChoice {
    /// The value is cut where the steps on screen are narrower than it and its mark.
    fn choice_text(&self, columns: &StepColumns<'_>) -> String {
        let left = columns.cell_column(columns.span.first).unwrap_or(0);
        let room = columns.right_column().saturating_sub(left + cell_width(&marked("")));
        if cell_width(&self.value) > room {
            marked(&fit(&self.value, room))
        } else {
            marked(&self.value)
        }
    }

    pub fn choice_width(&self, columns: &StepColumns<'_>) -> usize {
        cell_width(&self.choice_text(columns))
    }

    pub fn line(&self, columns: &StepColumns<'_>) -> Text {
        let mut line = Text::plain(SPACE);
        LabelKind::Plain.append_label(&mut line, &self.label, columns.widths.label);
        line.append(SPACE, Styles::PLAIN);
        line.append(&self.choice_text(columns), Styles::PLAIN);
        line
    }
}
