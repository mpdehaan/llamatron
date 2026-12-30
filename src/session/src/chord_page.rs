// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! The Chord window's lists: where the cursor is on them, what their rows choose for the chord on a step, and what each
//! key and click does there. Up and Down move along a list and the arrows across go from list to list, the chord
//! following the row on the lists of qualities, inversions and doublings; Tab goes to the next list; Space flips a
//! tension and opens a Borrow scale row; ENTER opens a Borrow scale row and closes the window on any other list. In a
//! Borrow scale row's fly-out the chord plays each scale type the cursor is on, until Left or ESC closes the fly-out and
//! gives the chord back as it was, or ENTER borrows the type. Every change of a list is an undo step of its own.

use llamatron_document::Document;
use llamatron_model::addresses::chord_ref::ChordRef;
use llamatron_model::commands::operation::{Request, Target};
use llamatron_model::file::constants::file_format::TENSIONS;
use llamatron_model::objects::pattern::chord_choice::ChordChoice;
use llamatron_model::objects::pattern::step_rows::{StepWrite, WRITE_STEP};
use llamatron_model::pages::chord_lists::{
    doubling_on, inversion_on, quality_on, row_of_doubling, row_of_inversion, row_of_quality,
    row_of_scale_type, scale_category, ChordList,
};

use crate::input::key::Key;
use crate::navigation::focus::Focus;
use crate::navigation::gesture::GestureOwner;
use crate::navigation::open_pages::PageVisit;
use crate::navigation::page_address::PageAddress;
use crate::set_session::SetSession;

/// Where the cursor is on the lists: its list, its rows on the lists whose rows it chooses nothing by being on, and the
/// inversion and the tensions chosen while the step has a single note, which has none, for the chord it gets next.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChordCursor {
    list: ChordList,
    tension_row: usize,
    /// None where the cursor is on the row of the scale type borrowed.
    scale_row: Option<usize>,
    inversion: Option<i64>,
    tensions: Vec<String>,
}

/// A scale type on a fly-out: the Borrow scale row it is the fly-out of, and its place in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlyoutRow {
    pub scale_row: usize,
    pub type_index: usize,
}

impl FlyoutRow {
    fn scale_types(self) -> &'static [&'static str] {
        scale_category(self.scale_row).map_or(&[], |(_, kinds)| kinds)
    }

    fn scale_type(self) -> Option<&'static str> {
        self.scale_types().get(self.type_index).copied()
    }
}

/// A row that a click is on: one of a list, or one of the open fly-out, by its place in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChordListRow {
    OfList(ChordList, usize),
    OfFlyout(usize),
}

/// The lists as they are now: the chord they choose, the cursor on them, and the fly-out open over them.
#[derive(Clone, Debug, PartialEq)]
pub struct ChordPage {
    pub choice: ChordChoice,
    pub flyout: Option<FlyoutRow>,
    chord: ChordRef,
    cursor: ChordCursor,
}

#[derive(Clone, Copy)]
enum ChordAct {
    Nothing,
    CloseWindow,
    GoToList(ChordList),
    ChooseRow(ChordList, usize),
    FlipTension,
    OpenScaleRow,
    Preview(FlyoutRow),
    CloseFlyout,
    Borrow(FlyoutRow),
}

/// A place moved by some places through a count, stopping at either end.
fn moved(place: usize, count: usize, by: isize) -> usize {
    place.saturating_add_signed(by).min(count.saturating_sub(1))
}

impl ChordPage {
    /// The lists of the chord's page that a visit shows; none on another page, or where the chord is no longer in the
    /// set.
    pub fn new(
        document: &Document,
        visit: &PageVisit,
        flyout: Option<FlyoutRow>,
    ) -> Option<ChordPage> {
        let PageAddress::Chord(chord) = &visit.address else { return None };
        let cursor = visit.chord.clone();
        let mut choice =
            ChordChoice::from_step(document.setlist().pattern(&chord.pattern)?, chord.step);
        if choice.quality.is_none() {
            choice.inversion = choice.inversion.or(cursor.inversion);
            choice.tensions.extend(cursor.tensions.iter().cloned());
        }
        Some(ChordPage { choice, flyout, chord: chord.clone(), cursor })
    }

    pub fn list(&self) -> ChordList {
        self.cursor.list
    }

    /// The row chosen on a list, or the one the cursor is on or was last on, where being on a row chooses nothing.
    pub fn row(&self, list: ChordList) -> usize {
        match list {
            ChordList::Quality => row_of_quality(self.choice.quality.as_deref()),
            ChordList::Inversion => row_of_inversion(self.choice.inversion),
            ChordList::Double => row_of_doubling(self.choice.doubling.as_deref()),
            ChordList::Tension => self.cursor.tension_row,
            ChordList::Scale => {
                let of_type = || row_of_scale_type(self.choice.kind.as_deref());
                self.cursor.scale_row.unwrap_or_else(of_type)
            }
        }
    }

    fn list_beside(&self, by: isize) -> ChordList {
        ChordList::ALL[moved(self.list().index(), ChordList::ALL.len(), by)]
    }

    fn next_list_round(&self) -> ChordList {
        ChordList::ALL[(self.list().index() + 1) % ChordList::ALL.len()]
    }

    /// What a key does on the lists, or on the fly-out open over them, which lets no key past; none where the page has a
    /// use for the key instead, as for Down from a list's last row.
    fn act(&self, key: Key) -> Option<ChordAct> {
        let by = if matches!(key, Key::Up | Key::Left) { -1 } else { 1 };
        if let Some(open) = self.flyout {
            return Some(match key {
                Key::Up | Key::Down => {
                    let type_index = moved(open.type_index, open.scale_types().len(), by);
                    ChordAct::Preview(FlyoutRow { type_index, ..open })
                }
                Key::Left => ChordAct::CloseFlyout,
                Key::Enter => ChordAct::Borrow(open),
                _ => ChordAct::Nothing,
            });
        }
        let list = self.list();
        Some(match (list, key) {
            (_, Key::Up | Key::Down) => {
                let row = moved(self.row(list), list.row_count(), by);
                if row == self.row(list) {
                    return None;
                }
                ChordAct::ChooseRow(list, row)
            }
            (_, Key::Left | Key::Right) => ChordAct::GoToList(self.list_beside(by)),
            (_, Key::Tab) => ChordAct::GoToList(self.next_list_round()),
            (ChordList::Scale, Key::Enter | Key::Space) => ChordAct::OpenScaleRow,
            (ChordList::Tension, Key::Space) => ChordAct::FlipTension,
            (_, Key::Enter) => ChordAct::CloseWindow,
            _ => return None,
        })
    }

    pub fn is_edited_by(&self, key: Key) -> bool {
        matches!(
            self.act(key),
            Some(ChordAct::FlipTension | ChordAct::OpenScaleRow | ChordAct::Borrow(_))
        )
    }

    fn with_row_chosen(&self, list: ChordList, row: usize) -> ChordPage {
        let mut page = self.clone();
        page.cursor.list = list;
        match list {
            ChordList::Quality => page.choice.quality = quality_on(row).map(str::to_string),
            ChordList::Inversion => page.choice.inversion = inversion_on(row),
            ChordList::Double => page.choice.doubling = doubling_on(row).map(str::to_string),
            ChordList::Tension => page.cursor.tension_row = row,
            ChordList::Scale => page.cursor.scale_row = Some(row),
        }
        page
    }

    fn with_tension_flipped(&self) -> ChordPage {
        let mut page = self.clone();
        if let Some((tension, _)) = TENSIONS.get(self.row(ChordList::Tension)) {
            page.choice.toggle_tension(tension);
        }
        page
    }

    /// The lists with a scale type borrowed, or none, the cursor back on the qualities.
    fn with_scale_borrowed(&self, kind: Option<&str>) -> ChordPage {
        let mut page = self.clone();
        page.choice.kind = kind.map(str::to_string);
        page.cursor.list = ChordList::Quality;
        page.cursor.scale_row = None;
        page
    }

    /// The fly-out of the Borrow scale row under the cursor, on the type borrowed where it is one of the row's; none on
    /// the row that borrows none.
    fn flyout_under_cursor(&self) -> Option<FlyoutRow> {
        let scale_row = self.row(ChordList::Scale);
        let (_, kinds) = scale_category(scale_row)?;
        let borrowed = self.choice.kind.as_deref();
        let type_index = kinds.iter().position(|kind| Some(*kind) == borrowed).unwrap_or(0);
        Some(FlyoutRow { scale_row, type_index })
    }
}

impl SetSession {
    /// The Borrow scale fly-out that is open; none where none is.
    pub fn scale_flyout(&self) -> Option<FlyoutRow> {
        match self.gesture_owner()? {
            GestureOwner::ScalePreview { row, .. } => Some(*row),
            _ => None,
        }
    }

    /// The Chord window's lists; none where the window is not open.
    pub fn chord_page(&self) -> Option<ChordPage> {
        ChordPage::new(&self.document, self.navigation.trail().top(), self.scale_flyout())
    }

    /// The Chord window's lists while the cursor is on them.
    fn chord_lists_with_cursor(&self) -> Option<ChordPage> {
        let is_on_lists = self.navigation.trail().top().cursor == Some(Focus::GridCell);
        self.chord_page().filter(|_| is_on_lists)
    }

    /// Whether the cursor goes on to another of the Chord window's lists by Tab.
    pub(crate) fn has_next_chord_list(&self) -> bool {
        self.chord_lists_with_cursor().is_some_and(|page| page.flyout.is_none())
    }

    /// A key on the Chord window's lists; whether they took it.
    pub fn press_on_chord(&mut self, key: Key) -> bool {
        let Some(page) = self.chord_lists_with_cursor() else { return false };
        let act = page.act(key);
        let is_taken = act.is_some();
        if let Some(act) = act {
            self.make_chord_act(&page, act);
        }
        is_taken
    }

    /// A click on a row of the lists puts the cursor there, flips a tension and opens a Borrow scale row; a click on a
    /// row of the fly-out borrows its scale type. While the fly-out is open a click on a list does nothing.
    pub fn click_on_chord(&mut self, row: ChordListRow) {
        let Some(page) = self.chord_page() else { return };
        self.navigation.trail_mut().top_mut().cursor = Some(Focus::GridCell);
        match (row, page.flyout) {
            (ChordListRow::OfFlyout(type_index), Some(open)) => {
                self.make_chord_act(&page, ChordAct::Borrow(FlyoutRow { type_index, ..open }));
            }
            (ChordListRow::OfFlyout(_), None) | (ChordListRow::OfList(..), Some(_)) => {}
            (ChordListRow::OfList(list, row), None) => {
                self.make_chord_act(&page, ChordAct::ChooseRow(list, row));
                let act = match list {
                    ChordList::Tension => ChordAct::FlipTension,
                    ChordList::Scale => ChordAct::OpenScaleRow,
                    ChordList::Quality | ChordList::Inversion | ChordList::Double => return,
                };
                if let Some(page) = self.chord_page() {
                    self.make_chord_act(&page, act);
                }
            }
        }
    }

    fn make_chord_act(&mut self, page: &ChordPage, act: ChordAct) {
        match act {
            ChordAct::Nothing => {}
            ChordAct::CloseWindow => self.navigation.close_page(),
            ChordAct::GoToList(list) => {
                self.navigation.trail_mut().top_mut().chord.list = list;
            }
            ChordAct::ChooseRow(list, row) => self.follow_chord(page.with_row_chosen(list, row)),
            ChordAct::FlipTension => self.follow_chord(page.with_tension_flipped()),
            ChordAct::OpenScaleRow => match page.flyout_under_cursor() {
                Some(row) => self.preview_scale(row),
                None => self.follow_chord(page.with_scale_borrowed(None)),
            },
            ChordAct::Preview(row) => self.preview_scale(row),
            ChordAct::CloseFlyout => self.end_gesture(),
            ChordAct::Borrow(row) => {
                self.end_gesture();
                if let Some(page) = self.chord_page() {
                    self.follow_chord(page.with_scale_borrowed(row.scale_type()));
                }
            }
        }
    }

    /// Let the chord play a scale type of a fly-out, which opens, for as long as the cursor is on the type.
    fn preview_scale(&mut self, row: FlyoutRow) {
        let place = self.navigation.trail().top().place_at(Focus::GridCell);
        self.resume_gesture(GestureOwner::ScalePreview { place, row });
        if let Some(page) = self.chord_page() {
            let choice =
                ChordChoice { kind: row.scale_type().map(str::to_string), ..page.choice.clone() };
            self.write_chord(&page.chord, &choice);
        }
        self.pause_gesture();
    }

    /// Put the cursor where a page of the lists has it, and write what the lists choose to the chord.
    fn follow_chord(&mut self, page: ChordPage) {
        let ChordPage { choice, chord, mut cursor, .. } = page;
        cursor.inversion = choice.inversion;
        cursor.tensions.clone_from(&choice.tensions);
        self.navigation.trail_mut().top_mut().chord = cursor;
        self.write_chord(&chord, &choice);
    }

    /// Write a choice to the chord on its step, where it is another than the step has. The step takes every choice that
    /// the lists offer.
    fn write_chord(&mut self, chord: &ChordRef, choice: &ChordChoice) {
        let is_written = |document: &Document| {
            let pattern = document.setlist().pattern(&chord.pattern)?;
            let now = ChordChoice::from_step(pattern, chord.step);
            Some(now.to_step_rows() == choice.to_step_rows())
        };
        if is_written(&self.document) == Some(false) {
            let (name, step) = (chord.pattern.clone(), chord.step);
            let write = StepWrite { name, step, rows: choice.to_step_rows() };
            self.run(&WRITE_STEP, Request::new(Target::Step(write)));
        }
    }
}
