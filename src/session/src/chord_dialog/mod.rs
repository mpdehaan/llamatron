// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord dialog, which picks a chord's quality, inversion, tensions and borrowed scale, of a pattern's step or a
//! progression's chord, and on a pattern's step the note that it doubles: its lists, its cursor and the Borrow scale
//! fly-out, shared by every front end.

pub mod home;
pub mod open;
pub mod progression;
pub mod step;

use llamatron_model::file::constants::file_format::TENSIONS;
use llamatron_model::pages::chord_lists::{
    row_of_scale_type, scale_category, scale_row_count, ChordList, NOT_BORROWED_ROW,
};

/// A chord as the dialog picks it; each part unset where none is picked.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChordChoice {
    pub quality: Option<String>,
    pub inversion: Option<i64>,
    pub tensions: Option<Vec<String>>,
    pub kind: Option<String>,
    pub doubling: Option<String>,
}

/// What the dialog offers: its title, the qualities with their names, the inversions, and the doublings where the
/// chord is a step's.
#[derive(Clone, Debug, PartialEq)]
pub struct ChordOffer {
    pub title: String,
    pub qualities: Vec<Option<String>>,
    pub quality_names: Vec<String>,
    pub inversions: Vec<Option<i64>>,
    pub doublings: Option<Vec<Option<String>>>,
}

/// The Chord dialog open: what it offers, the chord it opened on, the lists it shows, the row chosen on each, the
/// tensions picked, the scale type borrowed, the list the cursor is on, the Borrow scale row whose fly-out is open with
/// the fly-out's cursor, the chord last shown on the page under it, and whether the page has followed a change.
#[derive(Clone, Debug, PartialEq)]
pub struct ChordPicker {
    offer: ChordOffer,
    first: ChordChoice,
    doublings: Vec<Option<String>>,
    lists: Vec<ChordList>,
    chosen_rows: [usize; ChordList::ALL.len()],
    picked: Vec<String>,
    kind: Option<String>,
    list: ChordList,
    flyout: Option<usize>,
    flyout_row: usize,
    shown: ChordChoice,
    has_shown_change: bool,
}

fn scale_types_in_row(row: usize) -> &'static [&'static str] {
    scale_category(row).1
}

/// A place moved by some places through a count, stopping at either end.
fn moved(place: usize, count: usize, by: isize) -> usize {
    place.saturating_add_signed(by).min(count.saturating_sub(1))
}

impl ChordPicker {
    /// The dialog on a chord, its cursor on a list.
    pub fn new(offer: ChordOffer, current: ChordChoice, opens_on: ChordList) -> ChordPicker {
        let doublings = offer.doublings.clone().unwrap_or_else(|| vec![None]);
        let lists = ChordList::ALL
            .into_iter()
            .filter(|list| *list != ChordList::Double || offer.doublings.is_some())
            .collect();
        let position_or_first = |found: Option<usize>| found.unwrap_or(0);
        let chosen_rows = [
            position_or_first(offer.qualities.iter().position(|each| *each == current.quality)),
            position_or_first(offer.inversions.iter().position(|each| *each == current.inversion)),
            position_or_first(doublings.iter().position(|each| *each == current.doubling)),
            0,
            row_of_scale_type(current.kind.as_deref()),
        ];
        ChordPicker {
            doublings,
            lists,
            chosen_rows,
            picked: current.tensions.clone().unwrap_or_default(),
            kind: current.kind.clone(),
            list: opens_on,
            flyout: None,
            flyout_row: 0,
            shown: current.clone(),
            has_shown_change: false,
            first: current,
            offer,
        }
    }

    /// The dialog's title.
    pub fn title(&self) -> &str {
        &self.offer.title
    }

    /// The list the cursor is on.
    pub fn list(&self) -> ChordList {
        self.list
    }

    /// The lists shown, in their order.
    pub fn lists(&self) -> &[ChordList] {
        &self.lists
    }

    /// Whether the Borrow scale fly-out is open.
    pub fn has_flyout(&self) -> bool {
        self.flyout.is_some()
    }

    /// The chord the dialog opened on.
    pub fn first(&self) -> &ChordChoice {
        &self.first
    }

    /// Whether the page under the dialog has followed a change of the chord.
    pub fn has_shown_change(&self) -> bool {
        self.has_shown_change
    }

    /// The row chosen on a list.
    pub fn chosen_row(&self, list: ChordList) -> usize {
        self.chosen_rows[list.index()]
    }

    /// What the dialog offers.
    pub fn offer(&self) -> &ChordOffer {
        &self.offer
    }

    /// The doublings offered, none alone where the chord is no step's.
    pub fn doublings(&self) -> &[Option<String>] {
        &self.doublings
    }

    /// The tensions picked.
    pub fn picked(&self) -> &[String] {
        &self.picked
    }

    /// The scale type borrowed, where one is.
    pub fn kind(&self) -> Option<&str> {
        self.kind.as_deref()
    }

    /// The Borrow scale row whose fly-out is open, with the fly-out's row under its cursor; none while it is closed.
    pub fn flyout(&self) -> Option<(usize, usize)> {
        self.flyout.map(|row| (row, self.flyout_row))
    }

    fn current_scale_type(&self) -> Option<String> {
        match self.flyout {
            Some(row) => Some(scale_types_in_row(row)[self.flyout_row].to_string()),
            None => self.kind.clone(),
        }
    }

    /// The chord as picked now.
    pub fn choice(&self) -> ChordChoice {
        let tensions: Vec<String> = TENSIONS
            .iter()
            .map(|(tension, _)| tension.to_string())
            .filter(|tension| self.picked.contains(tension))
            .collect();
        ChordChoice {
            quality: self.offer.qualities[self.chosen_row(ChordList::Quality)].clone(),
            inversion: self.offer.inversions[self.chosen_row(ChordList::Inversion)],
            tensions: (!tensions.is_empty()).then_some(tensions),
            kind: self.current_scale_type(),
            doubling: self.doublings[self.chosen_row(ChordList::Double)].clone(),
        }
    }

    /// Whether the chord picked now is the one the lists showed as the dialog opened.
    pub fn is_on_first(&self) -> bool {
        let opened = ChordPicker::new(self.offer.clone(), self.first.clone(), self.list);
        self.choice() == opened.choice()
    }

    /// The chord picked, where it changed since last asked, for the page under the dialog to follow.
    pub fn shown_change(&mut self) -> Option<ChordChoice> {
        let now = self.choice();
        if now == self.shown {
            return None;
        }
        self.shown = now.clone();
        self.has_shown_change = true;
        Some(now)
    }

    /// How many rows a list has.
    pub fn row_count(&self, list: ChordList) -> usize {
        match list {
            ChordList::Quality => self.offer.qualities.len(),
            ChordList::Inversion => self.offer.inversions.len(),
            ChordList::Double => self.doublings.len(),
            ChordList::Tension => TENSIONS.len(),
            ChordList::Scale => scale_row_count(),
        }
    }

    /// Up and Down: the cursor's list's row moved by some rows, stopping at either end.
    pub fn move_row(&mut self, by: isize) {
        let count = self.row_count(self.list);
        let row = &mut self.chosen_rows[self.list.index()];
        *row = moved(*row, count, by);
    }

    fn list_place(&self) -> usize {
        self.lists.iter().position(|list| *list == self.list).unwrap_or(0)
    }

    /// Left and Right: the cursor moved to the list some lists along, stopping at either end.
    pub fn move_list(&mut self, by: isize) {
        self.list = self.lists[moved(self.list_place(), self.lists.len(), by)];
    }

    /// Tab: the cursor on the next list, the first after the last.
    pub fn next_list(&mut self) {
        self.list = self.lists[(self.list_place() + 1) % self.lists.len()];
    }

    /// A row of a list chosen, as the arrows would reach it.
    pub fn choose_row(&mut self, list: ChordList, row: usize) {
        if self.lists.contains(&list) && row < self.row_count(list) {
            self.list = list;
            self.chosen_rows[list.index()] = row;
        }
    }

    /// Space on Tensions: the tension under the cursor picked, or no longer picked.
    pub fn toggle_tension(&mut self) {
        let tension = TENSIONS[self.chosen_row(ChordList::Tension)].0.to_string();
        match self.picked.iter().position(|each| *each == tension) {
            Some(found) => {
                self.picked.remove(found);
            }
            None => self.picked.push(tension),
        }
    }

    /// ENTER on Borrow scale: on the row that borrows none, no scale borrowed and the cursor back on Quality; on any
    /// other, its fly-out open, on the type borrowed where it is one of the row's.
    pub fn open_scale_row(&mut self) {
        let row = self.chosen_row(ChordList::Scale);
        if row == NOT_BORROWED_ROW {
            self.kind = None;
            self.list = ChordList::Quality;
            return;
        }
        let kinds = scale_types_in_row(row);
        self.flyout = Some(row);
        self.flyout_row = self
            .kind
            .as_deref()
            .and_then(|kind| kinds.iter().position(|each| *each == kind))
            .unwrap_or(0);
    }

    /// The fly-out closed, nothing borrowed from it.
    pub fn close_flyout(&mut self) {
        self.flyout = None;
    }

    /// The fly-out's cursor moved by some rows, stopping at either end.
    pub fn move_in_flyout(&mut self, by: isize) {
        if let Some(row) = self.flyout {
            self.flyout_row = moved(self.flyout_row, scale_types_in_row(row).len(), by);
        }
    }

    /// A row of the fly-out chosen, as its arrows would reach it.
    pub fn choose_flyout_row(&mut self, row: usize) {
        if self.flyout.is_some_and(|open| row < scale_types_in_row(open).len()) {
            self.flyout_row = row;
        }
    }

    /// ENTER in the fly-out: the type under its cursor borrowed, the fly-out closed and the cursor back on Quality.
    pub fn choose_in_flyout(&mut self) {
        let Some(row) = self.flyout else {
            return;
        };
        self.kind = Some(scale_types_in_row(row)[self.flyout_row].to_string());
        self.flyout = None;
        self.list = ChordList::Quality;
    }
}
