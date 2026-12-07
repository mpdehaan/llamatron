// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row with a button: boxed, or on one line in brackets where a panel has no room for boxes.

use crate::fields::controls::{Control, DrawOptions, RowDrawing};
use crate::fields::field::{Edit, Enter, Field};
use crate::screen::drawing::INDENT;
use crate::screen::text::Text;
use crate::widgets::controls::button::{Button, ButtonRow};
use crate::widgets::map::Map;

/// The line of a boxed button that holds its name, between the box's edges.
const NAME_LINE: usize = 1;

/// How a button is drawn: in a box of three lines, or on one line in brackets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ButtonForm {
    Boxed,
    Bracketed,
}

#[derive(Clone, Debug)]
pub(crate) struct ButtonControl {
    pub(crate) key_name: String,
    pub(crate) enter_what: String,
    pub(crate) form: ButtonForm,
}

impl Control for ButtonControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn lines(&self, row: &Field, _options: &DrawOptions<'_>, drawing: RowDrawing) -> Vec<Text> {
        let button = Button::new(&self.key_name, &row.label);
        let selected = drawing.is_selected.then_some(0);
        let row = ButtonRow::new(vec![button], selected);
        match self.form {
            ButtonForm::Boxed => row.boxed_lines().iter().map(indented).collect(),
            ButtonForm::Bracketed => row
                .stacked(&mut Map::default())
                .iter()
                .map(indented)
                .collect(),
        }
    }

    fn cursor_line(&self) -> usize {
        match self.form {
            ButtonForm::Boxed => NAME_LINE,
            ButtonForm::Bracketed => 0,
        }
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

fn indented(line: &Text) -> Text {
    let mut result = Text::plain(INDENT);
    result.append_text(line);
    result
}
