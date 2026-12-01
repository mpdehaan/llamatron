// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A button's row: the button boxed, the key it stands for before its name.

use crate::fields::drawing::{FieldPlace, Looks, RowLook};
use crate::fields::field::Field;
use crate::ui::drawing::INDENT;
use crate::ui::text::Text;
use crate::widgets::controls::button::{Button, ButtonRow};

/// The line of a boxed button its name stands on, under its top edge.
const NAME_LINE: usize = 1;

#[derive(Debug)]
pub(crate) struct ButtonLook;

impl RowLook for ButtonLook {
    fn lines(&self, row: &Field, _looks: &Looks<'_>, place: FieldPlace) -> Vec<Text> {
        let button = Button::new(&row.key_name, &row.label);
        let selected = place.here.then_some(0);
        let boxed = ButtonRow::new(vec![button], selected);
        boxed.boxed_lines().iter().map(indented).collect()
    }

    fn cursor_line(&self) -> usize {
        NAME_LINE
    }
}

/// A line moved in from the page's edge.
fn indented(line: &Text) -> Text {
    let mut result = Text::plain(INDENT);
    result.append_text(line);
    result
}
