// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The status line: one dim line above the legend saying what the last key did where that is not obvious, or what the
//! page says while nothing has been said, amber where a key was refused.

use crate::screen::drawing::{fit, SPACE};
use crate::screen::text::Text;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

/// What the status line says, and whether it says a refusal.
pub struct StatusLine<'a> {
    pub said: &'a str,
    pub refusal: bool,
}

impl StatusLine<'_> {
    /// The line with so much room across, its words after a space and cut to the room.
    pub fn line(&self, width: usize) -> Text {
        let role = if self.refusal {
            Role::Refusal
        } else {
            Role::Remark
        };
        let shown = fit(self.said, width.saturating_sub(SPACE.len()));
        Text::styled(&format!("{SPACE}{shown}"), style_of(role))
    }
}

impl Widget for StatusLine<'_> {
    fn measure(&self, width: usize) -> Size {
        Size { width, height: 1 }
    }

    fn draw(&self, width: usize, _map: &mut Map) -> Vec<Text> {
        vec![self.line(width)]
    }
}
