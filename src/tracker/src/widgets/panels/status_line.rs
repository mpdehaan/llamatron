// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the status line.

use crate::screen::drawing::{fit, SPACE};
use crate::screen::text::Text;
use crate::widgets::geometry::Size;
use crate::widgets::map::Map;
use crate::widgets::theme::{style_of, Role};
use crate::widgets::Widget;

pub struct StatusLine<'a> {
    pub message: &'a str,
    pub is_refusal: bool,
}

impl StatusLine<'_> {
    pub fn line(&self, width: usize) -> Text {
        let role = if self.is_refusal {
            Role::Refusal
        } else {
            Role::Remark
        };
        let fitted = fit(self.message, width.saturating_sub(SPACE.len()));
        Text::styled(&format!("{SPACE}{fitted}"), style_of(role))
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
