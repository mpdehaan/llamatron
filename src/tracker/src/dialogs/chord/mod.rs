// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord dialog, which picks a chord's quality, inversion, tensions and borrowed scale, and on a pattern the note
//! that it doubles.

pub(crate) mod drawing;
pub(crate) mod keys;

use llamatron_names::file_format::TENSIONS;

use crate::dialogs::chord::keys::FLYOUT;
use crate::keybindings::{ChordDialog as Keys, KeyClass};
use crate::keys::shown::KeyItem;
use crate::keys::stepping::{stepped_place, Direction};
use crate::page_core::app::App;
use crate::page_core::key_table::KeyPress;
use crate::page_core::page::{Dialog, Keyed, Named};
use crate::screen::text::Text;
use crate::tables::choices::scales::SCALE_CATEGORIES;
use crate::widgets::panels::dialog::{DialogFrame, Heading, TitleKind, FLYOUT_SHIFT};

const LISTS: usize = 5;
const TITLE_LINES: usize = 2;
const LINES_AROUND_LISTS: usize = 4;

pub const QUALITY_LIST: usize = 0;
pub const INVERSION_LIST: usize = 1;
pub const DOUBLE_LIST: usize = 2;
pub const TENSION_LIST: usize = 3;
pub const SCALE_LIST: usize = 4;
const LIST_WIDTHS: [usize; 5] = [23, 8, 8, 8, 21];
const LIST_GAP: usize = 1;
/// Fixed, so that the dialog keeps its height as the choice changes.
const SENTENCE_LINES: usize = 3;
const KEYBOARD_LINES: usize = 3;
const KEYBOARD_GAP: usize = 1;
const DIALOG_BORDERS: usize = 2;
const UNLIMITED_WIDTH: usize = 1000;
const MIN_CATEGORY_WIDTH: usize = 4;
const NOT_BORROWED_ROW: usize = 0;
const VISIBLE_ROWS: usize = 10;

#[derive(Clone, Debug, PartialEq)]
pub struct ChordChoice {
    pub quality: Option<String>,
    pub inversion: Option<i64>,
    pub tensions: Option<Vec<String>>,
    pub kind: Option<String>,
    pub doubling: Option<String>,
}

pub type DescribeChoice = dyn Fn(&App, &ChordChoice) -> Vec<String>;
pub type DrawKeyboard = dyn Fn(&App, &ChordChoice) -> Option<Vec<Text>>;
pub type ChoiceCallback = dyn Fn(&mut App, &ChordChoice);

pub struct ChordDialogOptions {
    pub title: String,
    pub qualities: Vec<Option<String>>,
    pub quality_names: Vec<String>,
    pub inversions: Vec<Option<i64>>,
    pub doublings: Option<Vec<Option<String>>>,
    pub current: ChordChoice,
    pub initial_list: usize,
    pub describe: Box<DescribeChoice>,
    pub keyboard: Option<Box<DrawKeyboard>>,
    pub on_change: Option<Box<ChoiceCallback>>,
    pub on_choose: Box<ChoiceCallback>,
}

/// With `on_change`, the page under the dialog follows the choice, and all the changes are one undo step.
pub struct ChordDialog {
    options: ChordDialogOptions,
    doublings: Vec<Option<String>>,
    lists: Vec<usize>,
    picked: Vec<String>,
    kind: Option<String>,
    list: usize,
    chosen_rows: [usize; LISTS],
    flyout: Option<usize>,
    flyout_row: usize,
    shown: ChordChoice,
    has_shown_change: bool,
}

fn row_of_scale_type(kind: Option<&str>) -> usize {
    let Some(kind) = kind else {
        return NOT_BORROWED_ROW;
    };
    SCALE_CATEGORIES
        .iter()
        .position(|(_, kinds)| kinds.contains(&kind))
        .map_or(NOT_BORROWED_ROW, |row| row + 1)
}

impl ChordDialog {
    pub fn new(options: ChordDialogOptions) -> ChordDialog {
        let doublings = options.doublings.clone().unwrap_or_else(|| vec![None]);
        let mut lists = vec![QUALITY_LIST, INVERSION_LIST];
        if options.doublings.is_some() {
            lists.push(DOUBLE_LIST);
        }
        lists.extend([TENSION_LIST, SCALE_LIST]);
        let current = options.current.clone();
        let index_or_first = |found: Option<usize>| found.unwrap_or(0);
        let chosen_rows = [
            index_or_first(
                options
                    .qualities
                    .iter()
                    .position(|quality| *quality == current.quality),
            ),
            index_or_first(
                options
                    .inversions
                    .iter()
                    .position(|inversion| *inversion == current.inversion),
            ),
            index_or_first(
                doublings
                    .iter()
                    .position(|doubling| *doubling == current.doubling),
            ),
            0,
            row_of_scale_type(current.kind.as_deref()),
        ];
        let list = options.initial_list;
        ChordDialog {
            doublings,
            lists,
            picked: current.tensions.clone().unwrap_or_default(),
            kind: current.kind.clone(),
            list,
            chosen_rows,
            flyout: None,
            flyout_row: 0,
            shown: current,
            has_shown_change: false,
            options,
        }
    }

    fn scale_types_in_row(row: usize) -> &'static [&'static str] {
        SCALE_CATEGORIES[row - 1].1
    }

    fn current_scale_type(&self) -> Option<String> {
        match self.flyout {
            Some(row) => Some(Self::scale_types_in_row(row)[self.flyout_row].to_string()),
            None => self.kind.clone(),
        }
    }

    pub fn choice(&self) -> ChordChoice {
        let tensions: Vec<String> = TENSIONS
            .iter()
            .map(|(tension, _)| tension.to_string())
            .filter(|tension| self.picked.contains(tension))
            .collect();
        ChordChoice {
            quality: self.options.qualities[self.chosen_rows[QUALITY_LIST]].clone(),
            inversion: self.options.inversions[self.chosen_rows[INVERSION_LIST]],
            tensions: (!tensions.is_empty()).then_some(tensions),
            kind: self.current_scale_type(),
            doubling: self.doublings[self.chosen_rows[DOUBLE_LIST]].clone(),
        }
    }

    fn count(&self, list: usize) -> usize {
        match list {
            QUALITY_LIST => self.options.qualities.len(),
            INVERSION_LIST => self.options.inversions.len(),
            DOUBLE_LIST => self.doublings.len(),
            TENSION_LIST => TENSIONS.len(),
            _ => SCALE_CATEGORIES.len() + 1,
        }
    }

    fn move_cursor(&mut self, direction: Direction) {
        if direction.is_vertical() {
            let count = self.count(self.list);
            self.chosen_rows[self.list] =
                stepped_place(self.chosen_rows[self.list], count, direction.step());
            return;
        }
        let index = self
            .lists
            .iter()
            .position(|list| *list == self.list)
            .unwrap_or(0);
        self.list = self.lists[stepped_place(index, self.lists.len(), direction.step())];
    }

    fn cancel(&self, app: &mut App) {
        app.go_back();
        if !self.has_shown_change {
            return;
        }
        if let Some(on_change) = &self.options.on_change {
            app.document.continue_edit();
            on_change(app, &self.options.current);
        }
    }

    fn choose(&mut self, app: &mut App) {
        app.go_back();
        if self.has_shown_change {
            app.document.continue_edit();
        }
        let choice = self.choice();
        (self.options.on_choose)(app, &choice);
    }

    fn next_list(&mut self) {
        let index = self
            .lists
            .iter()
            .position(|list| *list == self.list)
            .unwrap_or(0);
        self.list = self.lists[(index + 1) % self.lists.len()];
    }

    fn toggle_tension(&mut self) {
        let tension = TENSIONS[self.chosen_rows[TENSION_LIST]].0.to_string();
        match self.picked.iter().position(|each| *each == tension) {
            Some(found) => {
                self.picked.remove(found);
            }
            None => self.picked.push(tension),
        }
    }

    fn open_scale_row(&mut self) {
        let row = self.chosen_rows[SCALE_LIST];
        if row == NOT_BORROWED_ROW {
            self.kind = None;
            self.list = QUALITY_LIST;
            return;
        }
        let kinds = Self::scale_types_in_row(row);
        self.flyout = Some(row);
        self.flyout_row = self
            .kind
            .as_deref()
            .and_then(|kind| kinds.iter().position(|each| *each == kind))
            .unwrap_or(0);
    }

    fn show_if_moved(&mut self, app: &mut App) {
        let now = self.choice();
        if now == self.shown {
            return;
        }
        if let Some(on_change) = &self.options.on_change {
            if self.has_shown_change {
                app.document.continue_edit();
            }
            on_change(app, &now);
            self.has_shown_change = true;
        }
        self.shown = now;
    }
}

impl Named for ChordDialog {
    fn name(&self) -> &'static str {
        "ChordDialog"
    }

    fn class(&self) -> &'static KeyClass {
        &Keys::CLASS
    }
}

impl Keyed for ChordDialog {
    fn keys(&self, app: &App) -> Vec<KeyItem> {
        if self.flyout.is_some() {
            return FLYOUT.keys(self, app);
        }
        self.list_keys(self.list)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = self.key_table().action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }
}

impl Dialog for ChordDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        let lines = |inner: usize| {
            let mut held = self.lines(app, inner);
            held.push(Text::default());
            held.extend(self.legend_lines(inner));
            held
        };
        let dialog = DialogFrame {
            heading: Heading::Title {
                text: &self.options.title,
                asks: TitleKind::Confirm,
            },
            lines: &lines,
            keys: &[],
            preferred_width: self.preferred_width(),
        };
        dialog.with_flyout(width, &|inner| self.flyout_lines(app, inner))
    }

    fn shift(&self) -> usize {
        if self.flyout.is_some() {
            FLYOUT_SHIFT
        } else {
            0
        }
    }
}
