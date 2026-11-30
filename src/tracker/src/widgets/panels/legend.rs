// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The legend: the keys that do something where the cursor is, each its label in reverse video and what it does, as
//! many to a line as fit; a page's legend stands under a dim rule, a dialog's under its lines.

use llamatron_names::fill;
use llamatron_strings::legends;

use crate::ui::drawing::SPACE;
use crate::ui::keys::KeyItem;
use crate::ui::text::{cell_width, Text};
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

/// A legend of keys.
pub struct Legend<'a> {
    pub keys: &'a [KeyItem],
}

impl Legend<'_> {
    /// The legend's lines with so much room across: a key moves to the next line where it would pass the room.
    pub fn lines(&self, width: usize) -> Vec<Text> {
        let mut lines = Vec::new();
        let mut line = Text::plain(SPACE);
        for item in self.keys {
            let label = llamatron_strings::named(
                legends::MSG_LEGEND_LABEL,
                &[(fill::LABEL, item.label.as_str().into())],
            );
            let what = llamatron_strings::named(
                legends::MSG_LEGEND_WHAT,
                &[(fill::WHAT, item.what.as_str().into())],
            );
            let size = cell_width(&label) + cell_width(&what);
            if line.cell_len() + size > width && line.cell_len() > SPACE.len() {
                lines.push(line);
                line = Text::plain(SPACE);
            }
            line.append(&label, style_of(Role::Key));
            line.append(&what, style_of(Role::Plain));
        }
        lines.push(line);
        lines
    }
}

impl Widget for Legend<'_> {
    fn measure(&self, width: usize) -> Size {
        Size {
            width,
            height: self.lines(width).len(),
        }
    }

    fn draw(&self, width: usize, _map: &mut Map) -> Vec<Text> {
        self.lines(width)
    }
}
