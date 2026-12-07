// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws fields one under another, with their values lined up.

use crate::fields::controls::{field_lines, DrawOptions, RowDrawing};
use crate::fields::field::Field;
use crate::screen::text::{cell_width, Text};

#[derive(Clone, Copy)]
pub struct FieldColumn<'a> {
    pub fields: &'a [Field],
    pub gap: &'a str,
    pub cursor: Option<usize>,
    pub width: usize,
    /// The fewest cells its labels take, so that it lines up with the columns of the same tab.
    pub least_label: usize,
}

pub struct DrawnFields {
    pub lines: Vec<Text>,
    pub cursor_line: Option<usize>,
    pub starts: Vec<usize>,
}

impl FieldColumn<'_> {
    /// The room its labels take with the gap after them: its widest label's, a button's name being no label, or the
    /// least it shares with the columns beside it, so that their values start alike.
    pub fn label_width(&self) -> usize {
        let widest = self
            .fields
            .iter()
            .filter(|field| !field.is_button())
            .map(|field| cell_width(&field.display_label()))
            .max()
            .unwrap_or(0);
        widest.max(self.least_label) + cell_width(self.gap)
    }

    pub fn drawn(&self, options: &DrawOptions<'_>) -> DrawnFields {
        let label_width = self.label_width();
        let mut drawn = DrawnFields {
            lines: Vec::new(),
            cursor_line: None,
            starts: Vec::new(),
        };
        for (index, field) in self.fields.iter().enumerate() {
            if field.gap_above {
                drawn.lines.push(Text::default());
            }
            let has_cursor = self.cursor == Some(index);
            if has_cursor {
                drawn.cursor_line = Some(drawn.lines.len() + field.cursor_line());
            }
            drawn.starts.push(drawn.lines.len());
            let drawing = RowDrawing {
                is_selected: has_cursor,
                label_width,
                width: self.width,
            };
            drawn.lines.extend(field_lines(field, options, drawing));
        }
        drawn
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::drawing::SPACE;

    #[test]
    fn a_columns_values_start_in_line_and_its_cursor_line_is_known() {
        let short_label = "Key";
        let long_label = "Scale type";
        let short_value = "C";
        let long_value = "minor";
        let short = Field::fixed(short_label, short_value);
        let long = Field::fixed(long_label, long_value);
        let fields = [short, long];
        let open = |_: &Field| false;
        let options = DrawOptions {
            cell: 0,
            open: &open,
        };
        let width = 40;
        let column = FieldColumn {
            fields: &fields,
            gap: SPACE,
            cursor: Some(1),
            width,
            least_label: 0,
        };
        let drawn = column.drawn(&options);
        let label_width = column.label_width();
        assert_eq!(label_width, cell_width(long_label) + cell_width(SPACE));
        assert_eq!(drawn.starts, [0, 1]);
        assert_eq!(drawn.cursor_line, Some(1));
        let value_column = |line: &Text, value: &str| {
            let text = line.text();
            text.find(value).map(|start| cell_width(&text[..start]))
        };
        assert_eq!(
            value_column(&drawn.lines[0], short_value),
            value_column(&drawn.lines[1], long_value)
        );
    }
}
