// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the sound dialog.

use llamatron_names::fill;
use llamatron_strings::{marks, named, shown};

use crate::dialogs::sound::SoundDialog;
use crate::keybindings::{Binding, SoundDialog as SoundKeys};
use crate::keys::shown::{in_order, KeyItem};
use crate::page_core::app::App;
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::drawing::{fit, marked_row, Style, SPACE};
use crate::screen::text::Text;
use crate::widgets::panels::dialog::{DialogFrame, TitleKind, FLYOUT_SHIFT};
use crate::widgets::panels::legend::Legend;
use crate::widgets::viewport::center_item;

const VISIBLE_SOUNDS: usize = 12;

const UNDER_FLYOUT: [&Binding; 4] = [
    &SoundKeys::CANCEL,
    &SoundKeys::MOVE,
    &SoundKeys::OPEN,
    &SoundKeys::SEARCH,
];

impl Dialog for SoundDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let keys = in_order(self.class(), self.keys(app));
        let shown: Vec<KeyItem> = if self.flyout.is_some() && self.typed.is_none() {
            // The flyout lists its own keys.
            let closed = UNDER_FLYOUT
                .iter()
                .map(|binding| KeyItem::of(&SoundKeys::CLASS, binding))
                .collect();
            in_order(self.class(), closed)
        } else {
            keys
        };
        let lines = |inner: usize| self.lines(inner);
        let dialog = DialogFrame::titled(&self.title, TitleKind::Confirm, &lines, &shown);
        dialog.with_flyout(width, &|inner| self.flyout_lines(app, inner))
    }

    fn shift(&self) -> usize {
        if self.flyout.is_some() && self.typed.is_none() {
            FLYOUT_SHIFT
        } else {
            0
        }
    }
}

impl SoundDialog {
    fn row_text(&self, row: usize) -> String {
        if let Some((label, _)) = self.ungrouped.get(row) {
            return label.clone();
        }
        let (name, sounds) = &self.groups[row - self.ungrouped.len()];
        match sounds.iter().find(|(_, value)| *value == self.current) {
            Some((chosen, _)) => shown::flyout_chosen(name, chosen),
            None => shown::flyout_closed(name),
        }
    }

    fn visible_rows(rows: &[String], at: usize, shown: usize) -> Vec<(usize, String)> {
        let start = center_item(rows.len(), at, shown).start;
        rows.iter()
            .cloned()
            .enumerate()
            .skip(start)
            .take(shown)
            .collect()
    }

    fn row_line(text: &str, selected: bool, width: usize) -> Text {
        let style = if selected { Style::BOLD } else { Style::PLAIN };
        marked_row(selected, text, width, style)
    }

    fn pad_rows(&self, mut lines: Vec<Text>, rows: usize) -> Vec<Text> {
        while lines.len() < rows {
            lines.push(Text::default());
        }
        lines.push(Text::styled(&self.refusal, Style::REFUSAL));
        lines
    }

    fn lines(&self, width: usize) -> Vec<Text> {
        if let Some(typed) = &self.typed {
            let found = self.found();
            let at = self.found_index.min(found.len().saturating_sub(1));
            let rows: Vec<String> = found
                .iter()
                .map(|(group, _, label)| {
                    named(
                        marks::MSG_SOUND_FOUND,
                        &[
                            (fill::SOUND, label.as_str().into()),
                            (fill::GROUP, self.groups[*group].0.as_str().into()),
                        ],
                    )
                })
                .collect();
            let mut lines = Vec::new();
            if !typed.is_empty() {
                let shown = named(
                    marks::MSG_SEARCH_SHOWN,
                    &[(fill::TEXT, typed.as_str().into())],
                );
                lines.push(Text::styled(
                    &fit(&format!("{SPACE}{shown}"), width),
                    Style::DIM,
                ));
            }
            let shown: Vec<Text> = Self::visible_rows(&rows, at, VISIBLE_SOUNDS)
                .iter()
                .take(VISIBLE_SOUNDS - 1)
                .map(|(place, row)| Self::row_line(row, *place == at, width))
                .collect();
            lines.extend(self.pad_rows(shown, VISIBLE_SOUNDS - 1));
            return lines;
        }
        let rows: Vec<String> = (0..self.ungrouped.len() + self.groups.len())
            .map(|row| self.row_text(row))
            .collect();
        let shown = Self::visible_rows(&rows, self.cursor, VISIBLE_SOUNDS)
            .iter()
            .map(|(place, row)| Self::row_line(row, *place == self.cursor, width))
            .collect();
        self.pad_rows(shown, VISIBLE_SOUNDS)
    }

    fn flyout_lines(&self, app: &App, width: usize) -> Option<Vec<Text>> {
        let group = self.flyout.filter(|_| self.typed.is_none())?;
        let (name, sounds) = &self.groups[group];
        let rows: Vec<String> = sounds.iter().map(|(label, _)| label.clone()).collect();
        let shown = Self::visible_rows(&rows, self.flyout_row, VISIBLE_SOUNDS)
            .iter()
            .map(|(place, row)| Self::row_line(row, *place == self.flyout_row, width))
            .collect();
        let mut lines = vec![Text::styled(name, Style::BOLD), Text::default()];
        lines.extend(self.pad_rows(shown, VISIBLE_SOUNDS));
        lines.push(Text::default());
        let keys = in_order(self.class(), self.keys(app));
        let shown_keys: Vec<KeyItem> = keys.into_iter().filter(|item| item.shown).collect();
        lines.extend(Legend { keys: &shown_keys }.lines(width));
        Some(lines)
    }
}
