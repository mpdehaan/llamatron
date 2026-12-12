// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the legend, the list of keys at the bottom of a page or dialog.

use llamatron_strings::legends;

use crate::keys::shown::KeyItem;
use crate::prelude::*;
use crate::screen::drawing::SPACE;
use crate::screen::text::cell_width;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, TextRole};
use crate::widgets::Widget;

pub(crate) struct Legend<'a> {
    pub(crate) keys: &'a [KeyItem],
}

impl Legend<'_> {
    pub(crate) fn lines(&self, width: usize) -> Vec<Text> {
        let mut lines = Vec::new();
        let mut line = Text::plain(SPACE);
        for item in self.keys {
            let label =
                named(legends::MSG_LEGEND_LABEL, &[(fill::LABEL, item.label.as_str().into())]);
            let what = named(legends::MSG_LEGEND_WHAT, &[(fill::WHAT, item.what.as_str().into())]);
            let size = cell_width(&label) + cell_width(&what);
            if line.cell_len() + size > width && line.cell_len() > SPACE.len() {
                lines.push(line);
                line = Text::plain(SPACE);
            }
            line.append(&label, style_of(TextRole::Key));
            line.append(&what, style_of(TextRole::Plain));
        }
        lines.push(line);
        lines
    }

    /// The legend's lines, blank lines after them up to a height kept for it.
    pub(crate) fn padded_lines(&self, width: usize, height: usize) -> Vec<Text> {
        let mut lines = self.lines(width);
        lines.resize(lines.len().max(height), Text::default());
        lines
    }
}

impl Widget for Legend<'_> {
    fn measure(&self, width: usize) -> Size {
        Size { width, height: self.lines(width).len() }
    }

    fn draw(&self, width: usize, _map: &mut Map) -> Vec<Text> {
        self.lines(width)
    }
}
