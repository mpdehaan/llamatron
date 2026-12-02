// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A button as a row's control: boxed, the key it stands for before its name; ENTER presses it.

use crate::fields::controls::{Control, DrawOptions, RowDrawing};
use crate::fields::field::{Edit, Enter, Field};
use crate::screen::drawing::INDENT;
use crate::screen::text::Text;
use crate::widgets::controls::button::{Button, ButtonRow};

/// The line of a boxed button its name stands on, under its top edge.
const NAME_LINE: usize = 1;

#[derive(Clone, Debug)]
pub(crate) struct ButtonControl {
    /// The name of the key the button stands for, nothing for a button with no key.
    pub(crate) key_name: String,
    /// What the legend says ENTER does on it.
    pub(crate) enter_what: String,
}

impl Control for ButtonControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn lines(&self, row: &Field, _looks: &DrawOptions<'_>, place: RowDrawing) -> Vec<Text> {
        let button = Button::new(&self.key_name, &row.label);
        let selected = place.is_selected.then_some(0);
        let boxed = ButtonRow::new(vec![button], selected);
        boxed.boxed_lines().iter().map(indented).collect()
    }

    fn cursor_line(&self) -> usize {
        NAME_LINE
    }

    fn is_button(&self) -> bool {
        true
    }

    fn as_button(&self, row: &Field) -> Option<Button> {
        Some(Button::new(&self.key_name, &row.label))
    }

    fn enter(&self) -> Option<Enter> {
        Enter::with_legend(&self.enter_what)
    }

    fn press_edit(&self) -> Option<Edit> {
        Some(Edit::Enter)
    }
}

/// A line moved in from the page's edge.
fn indented(line: &Text) -> Text {
    let mut result = Text::plain(INDENT);
    result.append_text(line);
    result
}
