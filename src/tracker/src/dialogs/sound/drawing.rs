// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How the Sound dialog is drawn: its rows in a window around the cursor, the flyout of a group's sounds over it,
//! and its legend.

use llamatron_names::fill;
use llamatron_strings::{marks, named};

use crate::dialogs::sound::SoundDialog;
use crate::keybindings::{Binding, SoundDialog as SoundKeys};
use crate::ui::app::App;
use crate::ui::drawing::{fit, marked_row, Style, SPACE};
use crate::ui::keys::{in_order, KeyItem};
use crate::ui::page::{Dialog, Keyed, Named};
use crate::ui::text::Text;
use crate::widgets::panels::dialog::{Asks, DialogFrame, FLYOUT_SHIFT};
use crate::widgets::panels::legend::Legend;
use crate::widgets::viewport::Window;

/// How many rows the sound dialog shows at once, the list scrolling to keep the cursor's in view, so that the dialog fits an
/// 80 by 24 console.
const SHOWN_SOUNDS: usize = 12;

/// The keys the dialog under an open flyout keeps showing: those it offers on the group the flyout opened from.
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
            // The flyout lists the keys; the dialog under it keeps the keys it had while closed.
            let closed = UNDER_FLYOUT
                .iter()
                .map(|binding| KeyItem::of(&SoundKeys::CLASS, binding))
                .collect();
            in_order(self.class(), closed)
        } else {
            keys
        };
        // The flyout's box is as tall as the dialog's, whatever it holds.
        let lines = |inner: usize| self.lines(inner);
        let dialog = DialogFrame::titled(&self.title, Asks::ToConfirm, &lines, &shown);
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
    /// A row's text: a top row's label, or a group drawn as a button, with the current sound after a mark where it holds it.
    fn row_text(&self, row: usize) -> String {
        if let Some((label, _)) = self.top.get(row) {
            return label.clone();
        }
        let (name, sounds) = &self.groups[row - self.top.len()];
        match sounds.iter().find(|(_, held)| *held == self.current) {
            Some((chosen, _)) => named(
                marks::MSG_FLYOUT_CHOSEN,
                &[
                    (fill::NAME, name.as_str().into()),
                    (fill::CHOSEN, chosen.as_str().into()),
                ],
            ),
            None => named(
                marks::MSG_FLYOUT_CLOSED,
                &[(fill::NAME, name.as_str().into())],
            ),
        }
    }

    /// The rows that show, as (place, row), so many of them, scrolled to keep the cursor's in view.
    fn windowed(rows: &[String], at: usize, shown: usize) -> Vec<(usize, String)> {
        let start = Window::centered_on(rows.len(), at, shown).start;
        rows.iter()
            .cloned()
            .enumerate()
            .skip(start)
            .take(shown)
            .collect()
    }

    /// A row as drawn: after the cursor's mark, cut to the width, the cursor's in bold.
    fn row_line(text: &str, selected: bool, width: usize) -> Text {
        let style = if selected { Style::BOLD } else { Style::PLAIN };
        marked_row(selected, text, width, style)
    }

    /// Lines made up to so many rows with blank ones, and under them the line that says why a sound did not play.
    fn padded(&self, mut lines: Vec<Text>, rows: usize) -> Vec<Text> {
        while lines.len() < rows {
            lines.push(Text::default());
        }
        lines.push(Text::styled(&self.said, Style::REFUSAL));
        lines
    }

    /// The dialog's own lines: what the search found, or the rows of the top choices and the groups.
    fn lines(&self, width: usize) -> Vec<Text> {
        if let Some(typed) = &self.typed {
            let found = self.found();
            let at = self.found_place.min(found.len().saturating_sub(1));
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
            let shown: Vec<Text> = Self::windowed(&rows, at, SHOWN_SOUNDS)
                .iter()
                .take(SHOWN_SOUNDS - 1)
                .map(|(place, row)| Self::row_line(row, *place == at, width))
                .collect();
            lines.extend(self.padded(shown, SHOWN_SOUNDS - 1));
            return lines;
        }
        let rows: Vec<String> = (0..self.top.len() + self.groups.len())
            .map(|row| self.row_text(row))
            .collect();
        let shown = Self::windowed(&rows, self.cursor, SHOWN_SOUNDS)
            .iter()
            .map(|(place, row)| Self::row_line(row, *place == self.cursor, width))
            .collect();
        self.padded(shown, SHOWN_SOUNDS)
    }

    /// The open flyout's lines, or None: its group as the heading, a sound a row with the cursor's marked, and its keys.
    fn flyout_lines(&self, app: &App, width: usize) -> Option<Vec<Text>> {
        let group = self.flyout.filter(|_| self.typed.is_none())?;
        let (name, sounds) = &self.groups[group];
        let rows: Vec<String> = sounds.iter().map(|(label, _)| label.clone()).collect();
        let shown = Self::windowed(&rows, self.flyout_place, SHOWN_SOUNDS)
            .iter()
            .map(|(place, row)| Self::row_line(row, *place == self.flyout_place, width))
            .collect();
        let mut lines = vec![Text::styled(name, Style::BOLD), Text::default()];
        lines.extend(self.padded(shown, SHOWN_SOUNDS));
        lines.push(Text::default());
        let keys = in_order(self.class(), self.keys(app));
        let shown_keys: Vec<KeyItem> = keys.into_iter().filter(|item| item.shown).collect();
        lines.extend(Legend { keys: &shown_keys }.lines(width));
        Some(lines)
    }
}
