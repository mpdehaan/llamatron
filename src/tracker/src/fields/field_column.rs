// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A field column: fields one under another, their labels as wide as the widest of them and a gap, so that their
//! values start in line, the cursor's line known for the page to keep in sight.

use crate::fields::controls::{field_lines, DrawOptions, RowDrawing};
use crate::fields::field::Field;
use crate::screen::text::{cell_width, Text};

/// Fields one under another: the fields, the gap after the widest label, the field the cursor is on, if any, and the
/// room across.
#[derive(Clone, Copy)]
pub struct FieldColumn<'a> {
    pub fields: &'a [Field],
    pub gap: &'a str,
    pub cursor: Option<usize>,
    pub width: usize,
}

/// A column as drawn: its lines, the line holding the cursor, and the line each field starts on.
pub struct DrawnFields {
    pub lines: Vec<Text>,
    pub selected: Option<usize>,
    pub starts: Vec<usize>,
}

impl FieldColumn<'_> {
    /// How wide the column's labels are: the widest as drawn, then the gap.
    pub fn label_width(&self, looks: &DrawOptions<'_>) -> usize {
        let widest = self
            .fields
            .iter()
            .map(|field| cell_width(&field.display_label((looks.open)(field))))
            .max()
            .unwrap_or(0);
        widest + cell_width(self.gap)
    }

    /// The column drawn, each field in its place.
    pub fn drawn(&self, looks: &DrawOptions<'_>) -> DrawnFields {
        let label_width = self.label_width(looks);
        let mut drawn = DrawnFields {
            lines: Vec::new(),
            selected: None,
            starts: Vec::new(),
        };
        for (place, field) in self.fields.iter().enumerate() {
            let here = self.cursor == Some(place);
            if here {
                drawn.selected = Some(drawn.lines.len() + field.cursor_line());
            }
            drawn.starts.push(drawn.lines.len());
            let at = RowDrawing {
                is_selected: here,
                label_width,
                width: self.width,
            };
            drawn.lines.extend(field_lines(field, looks, at));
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
        let short = Field::custom(short_label, short_value);
        let long = Field::custom(long_label, long_value);
        let fields = [short, long];
        let open = |_: &Field| false;
        let looks = DrawOptions {
            cell: 0,
            open: &open,
        };
        let width = 40;
        let column = FieldColumn {
            fields: &fields,
            gap: SPACE,
            cursor: Some(1),
            width,
        };
        let drawn = column.drawn(&looks);
        let label_width = column.label_width(&looks);
        assert_eq!(label_width, cell_width(long_label) + cell_width(SPACE));
        assert_eq!(drawn.starts, [0, 1]);
        assert_eq!(drawn.selected, Some(1));
        let value_column = |line: &Text, value: &str| {
            let text = line.text();
            text.find(value).map(|at| cell_width(&text[..at]))
        };
        assert_eq!(
            value_column(&drawn.lines[0], short_value),
            value_column(&drawn.lines[1], long_value)
        );
    }
}
