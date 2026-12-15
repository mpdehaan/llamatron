// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the Chord dialog in the text UI: the session's drawing, the keyboard where the screen has room for it, and the
//! key legend.

use llamatron_session::chord_dialog::drawing::{SENTENCE_LINES, VISIBLE_ROWS};
use llamatron_session::chord_dialog::ChordPicker;

use crate::dialogs::chord::ChordDialog;
use crate::page_core::page::Keyed;
use crate::prelude::*;
use crate::widgets::panels::dialog::DIALOG_MARGIN;
use crate::widgets::panels::legend::Legend;

const TITLE_LINES: usize = 2;
const KEYBOARD_LINES: usize = 3;
const KEYBOARD_GAP: usize = 1;
const DIALOG_BORDERS: usize = 2;
const UNLIMITED_WIDTH: usize = 1000;

impl ChordDialog {
    fn sentences(&self, app: &App) -> Vec<String> {
        (self.options.describe)(app, &self.picker().choice())
    }

    pub(super) fn legend_lines(&self, width: usize) -> Vec<Text> {
        let lists = self.picker().lists();
        let most = lists
            .iter()
            .map(|list| Legend { keys: &self.list_keys(*list) }.lines(width).len())
            .max()
            .unwrap_or(0);
        Legend { keys: &self.list_keys(self.picker().list()) }.padded_lines(width, most)
    }

    pub(super) fn preferred_width(&self) -> usize {
        self.picker()
            .lists()
            .iter()
            .map(|list| {
                Legend { keys: &self.list_keys(*list) }
                    .lines(UNLIMITED_WIDTH)
                    .first()
                    .map_or(0, Text::cell_len)
            })
            .max()
            .unwrap_or(0)
            + DIALOG_MARGIN
    }

    fn keyboard_fits(&self, app: &App, width: usize) -> bool {
        let without = TITLE_LINES
            + 1
            + VISIBLE_ROWS
            + 1
            + SENTENCE_LINES
            + 1
            + self.legend_lines(width).len()
            + DIALOG_BORDERS;
        app.screen.height >= without + KEYBOARD_GAP + KEYBOARD_LINES
    }

    pub(super) fn lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keyboard = match &self.options.keyboard {
            Some(keyboard) if self.keyboard_fits(app, width) => {
                keyboard(app, &self.picker().choice())
            }
            _ => None,
        };
        self.picker().lines(&self.sentences(app), keyboard, width)
    }

    pub(super) fn flyout_lines(&self, app: &App, width: usize) -> Option<Vec<Text>> {
        let mut lines = self.picker().flyout_lines()?;
        lines.extend(ChordPicker::sentence_lines(&self.sentences(app), width));
        lines.push(Text::default());
        lines.extend(Legend { keys: &self.keys(app) }.lines(width));
        Some(lines)
    }
}
