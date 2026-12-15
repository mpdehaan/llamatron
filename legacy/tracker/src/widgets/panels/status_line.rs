// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the status line.

use llamatron_session::drawing::map::Map;
use llamatron_session::drawing::theme::{style_of, TextRole};
use llamatron_session::drawing::{fit, SPACE};

use crate::prelude::*;
use crate::widgets::Widget;

pub(crate) struct StatusLine<'a> {
    pub(crate) message: &'a str,
    pub(crate) is_refusal: bool,
}

impl StatusLine<'_> {
    pub(crate) fn line(&self, width: usize) -> Text {
        let role = if self.is_refusal { TextRole::ValueError } else { TextRole::Remark };
        let fitted = fit(self.message, width.saturating_sub(SPACE.len()));
        Text::styled(&format!("{SPACE}{fitted}"), style_of(role))
    }
}

impl Widget for StatusLine<'_> {
    fn draw(&self, width: usize, _map: &mut Map) -> Vec<Text> {
        vec![self.line(width)]
    }
}
