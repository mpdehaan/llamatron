// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A row in a column of names, one of which is chosen: its settings are in the columns beside it.

use llamatron_strings::legends;

use crate::fields::controls::{label_style, Control, DrawOptions, RowDrawing};
use crate::fields::field::{Enter, Field};
use crate::fields::question::{KeyOutcome, Question};
use crate::screen::drawing::{cursor_text, PICKED_MARK};
use crate::screen::text::Text;
use crate::widgets::theme::{style_of, Role};

#[derive(Clone, Debug)]
pub(crate) struct ListItemControl {
    pub(crate) is_chosen: bool,
    /// What the dialog that renames the item is called.
    pub(crate) title: String,
}

impl Control for ListItemControl {
    fn cloned(&self) -> Box<dyn Control> {
        Box::new(self.clone())
    }

    fn lines(&self, row: &Field, _options: &DrawOptions<'_>, drawing: RowDrawing) -> Vec<Text> {
        let has_cursor = drawing.is_selected;
        let mut line = if self.is_chosen && !has_cursor {
            Text::styled(PICKED_MARK, style_of(Role::Cursor))
        } else {
            cursor_text(has_cursor)
        };
        let name_style = if self.is_chosen {
            style_of(Role::Cursor)
        } else {
            label_style(has_cursor)
        };
        line.append(row.value(), name_style);
        vec![line]
    }

    fn enter(&self) -> Option<Enter> {
        Enter::with_legend(legends::What::RENAME)
    }

    fn enter_outcome(&self, row: &Field) -> KeyOutcome {
        KeyOutcome::OpenDialog(Question::Text {
            title: self.title.clone(),
            value: row.value().to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::drawing::SELECTED_MARK;

    fn drawn(is_chosen: bool, is_selected: bool) -> String {
        let name = "Open hat";
        let control = ListItemControl {
            is_chosen,
            title: String::new(),
        };
        let field = Field::of_control(name, name, control);
        let options = DrawOptions {
            cell: 0,
            open: &|_| false,
        };
        let drawing = RowDrawing {
            is_selected,
            label_width: 0,
            width: 0,
        };
        field.control.lines(&field, &options, drawing)[0].text()
    }

    #[test]
    fn a_chosen_name_is_marked_while_the_cursor_is_elsewhere() {
        let (chosen, with_cursor) = (true, true);
        assert!(drawn(chosen, with_cursor).starts_with(SELECTED_MARK));
        assert!(drawn(chosen, !with_cursor).starts_with(PICKED_MARK));
        let other = drawn(!chosen, !with_cursor);
        assert!(!other.starts_with(PICKED_MARK) && !other.starts_with(SELECTED_MARK));
    }
}
