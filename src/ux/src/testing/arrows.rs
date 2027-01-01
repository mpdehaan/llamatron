// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! How a test of an arrow presses it with the tests' reader: once, saying where the cursor then is.

use llamatron_drawing::drawn::{DotArea, Role};
use llamatron_session::input::key::Key;
use llamatron_session::navigation::focus::Focus;
use llamatron_session::navigation::KeyRegion;

use super::pattern_cells::UiNamedCell;
use super::roll::UiPatternGridShown;
use super::{box_areas, key_stroke, subwindow_tabs, UiDescriptionReader};
use crate::window::input::{UiKeyStroke, UiUserInput};

/// A thing that an arrow goes to: by the words it shows, or, where it shows none or shares them with another, by the
/// place that one of the reader's finders gives; a cell of a pattern's drawing by its row's name and its step.
#[derive(Debug)]
pub enum UiArrowGoal {
    Words(String),
    Place(Focus),
    Cell(String, usize),
}

impl From<UiNamedCell<'_>> for UiArrowGoal {
    fn from((row, step): UiNamedCell<'_>) -> UiArrowGoal {
        UiArrowGoal::Cell(row.to_string(), step)
    }
}

impl From<&str> for UiArrowGoal {
    fn from(words: &str) -> UiArrowGoal {
        UiArrowGoal::Words(words.to_string())
    }
}

impl From<Focus> for UiArrowGoal {
    fn from(place: Focus) -> UiArrowGoal {
        UiArrowGoal::Place(place)
    }
}

impl From<Key> for UiKeyStroke {
    fn from(key: Key) -> UiKeyStroke {
        key_stroke(key)
    }
}

/// In a drawing the place is the same wherever the cursor is, and only the outline says where it is.
#[derive(Debug, PartialEq)]
struct UiShownCursor {
    region: KeyRegion,
    words: Option<String>,
    place: Option<Focus>,
    cell: Option<(String, usize)>,
    outline: Vec<DotArea>,
}

impl UiDescriptionReader {
    #[track_caller]
    pub fn arrow_to(&mut self, key: Key, thing: impl Into<UiArrowGoal>) {
        let goal = thing.into();
        self.press(key);
        let cursor = self.shown_cursor();
        let is_there = match &goal {
            UiArrowGoal::Words(words) => cursor.words.as_ref() == Some(words),
            UiArrowGoal::Place(place) => cursor.place.as_ref() == Some(place),
            UiArrowGoal::Cell(row, step) => {
                cursor.cell.as_ref().is_some_and(|(on, at)| on == row && at == step)
            }
        };
        assert!(is_there, "{key:?} goes to {cursor:?}, not to {goal:?}");
    }

    /// It takes a stroke, since an arrow held down stops at edges that a fresh press goes over.
    #[track_caller]
    pub fn arrow_at_edge(&mut self, key: impl Into<UiKeyStroke>) {
        let stroke = key.into();
        let before = self.shown_cursor();
        self.send(UiUserInput::Key(stroke.clone()));
        assert_eq!(self.shown_cursor(), before, "{stroke:?} stops at the edge");
    }

    fn shown_cursor(&self) -> UiShownCursor {
        let region = self.keys_region();
        let place = match region {
            KeyRegion::Page => self.cursor(),
            KeyRegion::List => self.sidebar_cursor(),
            _ => None,
        };
        let words = if self.is_subwindow_open() {
            self.words_under_dialog_cursor()
        } else {
            self.words_under_cursor(region)
        };
        let cell = self.drawing().and_then(|drawing| UiPatternGridShown::new(drawing)?.cursor());
        let outline = self.drawing().map(|drawing| box_areas(drawing, Role::Cursor));
        UiShownCursor { region, words, place, cell, outline: outline.unwrap_or_default() }
    }

    fn words_under_cursor(&self, region: KeyRegion) -> Option<String> {
        match region {
            KeyRegion::Page => self.cursor_name(),
            KeyRegion::List => self.sidebar_cursor_name(),
            KeyRegion::Filter => self.sidebar().map(|sidebar| sidebar.filter_placeholder.clone()),
            KeyRegion::ContextBar => self.context_bar_words_under_cursor(),
            KeyRegion::TopBar | KeyRegion::Foot | KeyRegion::PageButtons => {
                self.button_under_cursor().map(str::to_string)
            }
        }
    }

    /// The bar's cursor counts its llama first, then its places and then the buttons at its right end.
    fn context_bar_words_under_cursor(&self) -> Option<String> {
        let bar = self.context_bar()?;
        let llama = bar.llama.iter().map(|llama| &llama.title);
        let stacked = self.stacked_buttons().map(|button| &button.title);
        let mut titles = llama.chain(bar.places.iter().map(|cell| &cell.kind)).chain(stacked);
        titles.nth(bar.cursor?).cloned()
    }

    fn words_under_dialog_cursor(&self) -> Option<String> {
        let button = self.dialog_button_under_cursor().map(str::to_string);
        let tab = || self.subwindow().and_then(|open| subwindow_tabs(open).1);
        let in_patterns = || self.words_under_patterns_cursor().map(str::to_string);
        button.or_else(|| self.list_cursor()).or_else(in_patterns).or_else(tab)
    }
}
