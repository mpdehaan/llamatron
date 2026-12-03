// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord dialog: one chord's quality, inversion, tensions and borrowed scale as
//! lists side by side, with the notes doubled an octave away between the inversion and the tensions where a pattern's step
//! is chosen, and what the chord comes to said under them as the choice moves, its name in the scale it is drawn from and
//! its exact notes. Up and Down move in a list, Left, Right and Tab go from list to list, Space turns the tension under the
//! cursor on or off, ENTER answers and ESC cancels, changing nothing. The scale list holds categories of scale types: Space
//! or ENTER on a category opens its flyout, drawn over the dialog a little down and to the right, where Up and Down move,
//! ENTER picks one and closes it, and ESC or Left closes it with nothing changed; after a pick the cursor goes on to the
//! qualities, so that the next ENTER takes the chord.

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

/// The dialog's lists, root, quality, tensions, inversion and bass; its title's lines; and the lines its lists' headings
/// and gaps take around the shown rows.
const LISTS: usize = 5;
const TITLE_LINES: usize = 2;
const LINES_AROUND_LISTS: usize = 4;

/// The lists, left to right.
pub const QUALITY_LIST: usize = 0;
pub const INVERSION_LIST: usize = 1;
pub const DOUBLE_LIST: usize = 2;
pub const TENSION_LIST: usize = 3;
pub const SCALE_LIST: usize = 4;
/// How wide each list is drawn, by the list, and the gap between two.
const LIST_WIDTHS: [usize; 5] = [23, 8, 8, 8, 21];
const LIST_GAP: usize = 1;
/// The room for the sentences under the lists, so that the dialog keeps its height as the choice moves.
const SENTENCE_LINES: usize = 3;
/// The keyboard under the sentences: its lines, the blank line over it, and the box's top and bottom edges.
const KEYBOARD_LINES: usize = 3;
const KEYBOARD_GAP: usize = 1;
const DIALOG_BORDERS: usize = 2;
/// A width no legend reaches, for measuring one laid out on a single line.
const WIDEST: usize = 1000;
/// The fewest cells worth showing of a category's name beside the scale type borrowed.
const SHORTEST_CATEGORY_NAME: usize = 4;
/// The row of the scale list that borrows no scale, above the categories.
const NOT_BORROWED_ROW: usize = 0;
/// How many rows of a list show at once: enough for every category and for the longest flyout.
const SHOWN: usize = 10;

/// What the Chord dialog answers with: a chord symbol or None for a single note, an inversion or None for root position,
/// the tensions lowest first or None, a scale type borrowed or None, and what a pattern's step doubles or None.
#[derive(Clone, Debug, PartialEq)]
pub struct ChordChoice {
    pub quality: Option<String>,
    pub inversion: Option<i64>,
    pub tensions: Option<Vec<String>>,
    pub kind: Option<String>,
    pub doubling: Option<String>,
}

/// What the dialog says of a choice, and what draws a keyboard of it where the scale is known for certain.
pub type SaidOf = dyn Fn(&App, &ChordChoice) -> Vec<String>;
pub type KeyboardOf = dyn Fn(&App, &ChordChoice) -> Option<Vec<Text>>;
/// What takes a choice: the answer, or each choice as it moves.
pub type ChoiceTaken = dyn Fn(&mut App, &ChordChoice);

/// What the dialog offers, and what it does with the choice.
pub struct ChordDialogOptions {
    pub title: String,
    pub qualities: Vec<Option<String>>,
    pub quality_names: Vec<String>,
    pub inversions: Vec<Option<i64>>,
    /// The values of a pattern's step's Double row, None first, or no list at all.
    pub doublings: Option<Vec<Option<String>>>,
    pub current: ChordChoice,
    pub opens_on: usize,
    pub said: Box<SaidOf>,
    pub keyboard: Option<Box<KeyboardOf>>,
    /// What shows the chord on the page underneath as the choice moves, and puts back the one it opened on on a cancel.
    pub moved: Option<Box<ChoiceTaken>>,
    pub then: Box<ChoiceTaken>,
}

/// Answers with a ChordChoice, or nothing when canceled.
pub struct ChordDialog {
    options: ChordDialogOptions,
    doublings: Vec<Option<String>>,
    parts: Vec<usize>,
    picked: Vec<String>,
    kind: Option<String>,
    part: usize,
    places: [usize; LISTS],
    /// The category whose flyout is open, by its row, and the cursor's place in it.
    flyout: Option<usize>,
    flyout_place: usize,
    /// The choice the page underneath was last shown, and whether a move has been shown yet.
    shown: ChordChoice,
    moved_once: bool,
}

/// The scale list's row a scale type is found under: the first category holding it, or the row that borrows none.
fn row_of_kind(kind: Option<&str>) -> usize {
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
        let mut parts = vec![QUALITY_LIST, INVERSION_LIST];
        if options.doublings.is_some() {
            parts.push(DOUBLE_LIST);
        }
        parts.extend([TENSION_LIST, SCALE_LIST]);
        let current = options.current.clone();
        let place_of = |found: Option<usize>| found.unwrap_or(0);
        let places = [
            place_of(
                options
                    .qualities
                    .iter()
                    .position(|quality| *quality == current.quality),
            ),
            place_of(
                options
                    .inversions
                    .iter()
                    .position(|inversion| *inversion == current.inversion),
            ),
            place_of(
                doublings
                    .iter()
                    .position(|doubling| *doubling == current.doubling),
            ),
            0,
            row_of_kind(current.kind.as_deref()),
        ];
        let part = options.opens_on;
        ChordDialog {
            doublings,
            parts,
            picked: current.tensions.clone().unwrap_or_default(),
            kind: current.kind.clone(),
            part,
            places,
            flyout: None,
            flyout_place: 0,
            shown: current,
            moved_once: false,
            options,
        }
    }

    fn kinds_of_row(row: usize) -> &'static [&'static str] {
        SCALE_CATEGORIES[row - 1].1
    }

    /// The scale type the sentences speak of: the one under the flyout's cursor while a flyout is open, and otherwise the
    /// one borrowed.
    fn shown_kind(&self) -> Option<String> {
        match self.flyout {
            Some(row) => Some(Self::kinds_of_row(row)[self.flyout_place].to_string()),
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
            quality: self.options.qualities[self.places[QUALITY_LIST]].clone(),
            inversion: self.options.inversions[self.places[INVERSION_LIST]],
            tensions: (!tensions.is_empty()).then_some(tensions),
            kind: self.shown_kind(),
            doubling: self.doublings[self.places[DOUBLE_LIST]].clone(),
        }
    }

    /// How many rows a list has.
    fn count(&self, part: usize) -> usize {
        match part {
            QUALITY_LIST => self.options.qualities.len(),
            INVERSION_LIST => self.options.inversions.len(),
            DOUBLE_LIST => self.doublings.len(),
            TENSION_LIST => TENSIONS.len(),
            _ => SCALE_CATEGORIES.len() + 1,
        }
    }

    /// An arrow: Left and Right to the list beside, Up and Down within the list.
    fn move_cursor(&mut self, direction: Direction) {
        if direction.is_vertical() {
            let count = self.count(self.part);
            self.places[self.part] = stepped_place(self.places[self.part], count, direction.step());
            return;
        }
        let place = self
            .parts
            .iter()
            .position(|part| *part == self.part)
            .unwrap_or(0);
        self.part = self.parts[stepped_place(place, self.parts.len(), direction.step())];
    }

    /// ESC: the dialog closed, the page underneath showing the chord it had again, a choice put back being no undo step.
    fn cancel(&self, app: &mut App) {
        app.go_back();
        if !self.moved_once {
            return;
        }
        if let Some(moved) = &self.options.moved {
            app.document.continue_edit();
            moved(app, &self.options.current);
        }
    }

    /// ENTER: the dialog closed and the chord chosen handed to the page underneath, one undo step with the moves before.
    fn choose(&mut self, app: &mut App) {
        app.go_back();
        if self.moved_once {
            app.document.continue_edit();
        }
        let choice = self.choice();
        (self.options.then)(app, &choice);
    }

    /// Tab: the next list, the last going round to the first.
    fn next_list(&mut self) {
        let place = self
            .parts
            .iter()
            .position(|part| *part == self.part)
            .unwrap_or(0);
        self.part = self.parts[(place + 1) % self.parts.len()];
    }

    /// The tension under the cursor picked where it was not, and dropped where it was.
    fn flip_tension(&mut self) {
        let tension = TENSIONS[self.places[TENSION_LIST]].0.to_string();
        match self.picked.iter().position(|each| *each == tension) {
            Some(found) => {
                self.picked.remove(found);
            }
            None => self.picked.push(tension),
        }
    }

    /// ENTER on a row of scales to borrow from: the row that borrows nothing clears the borrowing, any other opens its
    /// flyout on the scale type chosen.
    fn open_scale_row(&mut self) {
        let row = self.places[SCALE_LIST];
        if row == NOT_BORROWED_ROW {
            self.kind = None;
            self.part = QUALITY_LIST;
            return;
        }
        let kinds = Self::kinds_of_row(row);
        self.flyout = Some(row);
        self.flyout_place = self
            .kind
            .as_deref()
            .and_then(|kind| kinds.iter().position(|each| *each == kind))
            .unwrap_or(0);
    }

    /// Tell the page underneath when the choice has moved, each move after the first continuing the same undo step.
    fn show_if_moved(&mut self, app: &mut App) {
        let now = self.choice();
        if now == self.shown {
            return;
        }
        if let Some(moved) = &self.options.moved {
            if self.moved_once {
                app.document.continue_edit();
            }
            moved(app, &now);
            self.moved_once = true;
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
        self.list_keys(self.part)
    }

    fn press(&mut self, app: &mut App, item: &KeyItem, key: &str) {
        if let Some(act) = self.key_table().action_for(item) {
            act(self, app, &KeyPress { item, key });
        }
    }
}

impl Dialog for ChordDialog {
    fn box_lines(&self, app: &App, width: usize) -> Vec<Text> {
        // The dialog's own legend stands under its lists, so it is one of its lines rather than its keys.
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
