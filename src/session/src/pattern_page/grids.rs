// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern page's three grids, each declaring its lines and what a key does on its cells: the steps' rows reachable
//! with their sections, each row's kind taking its keys; the roll's pitches, a cell holding a note; and a kit's voices
//! from the top over the lanes of the voice under the cursor, a cell holding a hit or a lane's number.

use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::file::constants::file_format::NOTE_LETTERS;
use llamatron_model::objects::pattern::hit_edits::{
    CLEAR_CHANCE, ERASE_HIT, FLIP_ACCENT, LOWER_HIT, PUT_OR_TAKE_HIT, RAISE_HIT,
};
use llamatron_model::objects::pattern::kit_lanes::{KitLane, LANES};
use llamatron_model::objects::pattern::kit_rows::voice_line;
use llamatron_model::objects::pattern::note_edits::ERASE_NOTE;
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::pages::pattern_cursor::{KitCursorRow, PatternCursor};
use llamatron_model::pages::pattern_rows::RowName;
use llamatron_model::pages::row_sections::RowSection;

use crate::input::key::Key;
use crate::navigation::focus::Focus;
use crate::navigation::grid::{Grid, GridMove, GridPlace};
use crate::pattern_page::questions::StepRowPlace;
use crate::pattern_page::rows::edits::{RowAct, RowCell, RowEdit, RowInput, RowKeys, RowKind};
use crate::pattern_page::{PatternPage, PatternShown, PatternView};

/// What a key does on a cell of a pattern's grid: a row's edit of the cursor's step; a note put of the entry size and
/// heard once, or the note there taken away; an edit of the note or the hit under the cursor; a hit's number stepped,
/// whose velocity the next hit put in starts at; or the number in the lane under the cursor asked.
pub enum CellAct {
    Row(StepRowPlace, Box<RowEdit>),
    PlaceNote,
    Edit(&'static Operation, Target),
    StepHit(&'static Operation, Target),
    AskLaneNumber,
}

/// The steps, a line a row reachable, a section's heading among them.
struct StepCells<'a>(PatternPage<'a>);

/// The piano roll, a line a pitch.
struct RollCells<'a>(PatternPage<'a>);

/// A kit's grid, its voices one column with the lanes under them (1492 A): a line a voice, from the top, then a line
/// a lane of the voice under the cursor.
struct KitCells<'a>(PatternPage<'a>);

/// The act a key makes on a row of a kind, as the tracker's keys of that kind make it.
fn row_act(kind: RowKind, is_drum: bool, key: Key) -> Option<RowAct> {
    let typed = key.character();
    let is_digit = typed.is_some_and(|character| character.is_ascii_digit());
    let is_letter =
        typed.is_some_and(|character| NOTE_LETTERS.contains(character.to_ascii_uppercase()));
    Some(match (kind, key) {
        (_, Key::Character('[')) => RowAct::Less,
        (_, Key::Character(']')) => RowAct::More,
        (_, Key::Backspace) => RowAct::Clear,
        (RowKind::Degree | RowKind::Octave | RowKind::Number, _) if is_digit => RowAct::Digit,
        (RowKind::Degree, _) if is_letter => RowAct::Note,
        (RowKind::Degree, Key::Space | Key::Enter) if is_drum => RowAct::PlaceNote,
        (RowKind::Degree, Key::Space) => RowAct::ToggleNote,
        (RowKind::Toggle | RowKind::KeyswitchSlot, Key::Space | Key::Enter) => RowAct::Toggle,
        (RowKind::Cycle, Key::Space | Key::Enter)
        | (RowKind::Chord | RowKind::Statement, Key::Space) => RowAct::More,
        (RowKind::Chord | RowKind::Statement, Key::Enter) => RowAct::Choose,
        (RowKind::Gate | RowKind::Number, Key::Enter) => RowAct::Ask,
        _ => return None,
    })
}

impl Grid for StepCells<'_> {
    type Cursor = PatternCursor;
    type Act = CellAct;

    fn step_count(&self) -> usize {
        self.0.step_count()
    }

    fn line_count(&self) -> usize {
        self.0.rows().reachable_rows().len()
    }

    fn place(&self) -> GridPlace {
        let line = self.0.view.row().min(self.line_count().saturating_sub(1));
        GridPlace { line, step: self.0.cursor_step() }
    }

    fn cursor_at(&self, place: GridPlace) -> PatternCursor {
        PatternCursor { step: place.step, row: place.line, ..self.0.view.cursor() }
    }

    fn section_line(&self, by: isize) -> Option<usize> {
        let row = self.0.view.row();
        let rows = self.0.rows().reachable_rows();
        let is_heading = |place: &usize| matches!(rows[*place], RowName::Section(_));
        if by < 0 {
            (0..row.min(rows.len())).rev().find(is_heading)
        } else {
            (row + 1..rows.len()).find(is_heading)
        }
    }

    /// What the cursor's row's kind does with the key, on the cursor's step; nothing on a section's heading, which the
    /// page's own command opens or closes.
    fn act(&self, key: Key, typed: &str) -> Option<CellAct> {
        let rows = self.0.rows();
        let (_, RowName::Row(row)) = rows.reachable_row(self.0.view.row()) else {
            return None;
        };
        let act = row_act(RowKind::of(row), rows.is_drum(), key)?;
        let place = RowCell { row, step: self.0.cursor_step() };
        let edit = RowKeys { rows }.edit(place, &RowInput { act, key, typed });
        let at =
            StepRowPlace { name: self.0.name.to_string(), step: place.step, row: row.to_string() };
        Some(CellAct::Row(at, Box::new(edit)))
    }
}

impl RollCells<'_> {
    /// The roll's pitches, from the top.
    fn pitches(&self) -> Vec<i64> {
        Roll::of(self.0.document.scope(), self.0.name).rows()
    }
}

impl Grid for RollCells<'_> {
    type Cursor = PatternCursor;
    type Act = CellAct;

    fn step_count(&self) -> usize {
        self.0.step_count()
    }

    fn line_count(&self) -> usize {
        self.pitches().len()
    }

    fn place(&self) -> GridPlace {
        let roll = Roll::of(self.0.document.scope(), self.0.name);
        let pitches = roll.rows();
        let pitch = roll.cursor_pitch(self.0.view.pitch(), &pitches);
        let line = pitches.iter().position(|each| *each == pitch).unwrap_or(0);
        GridPlace { line, step: self.0.cursor_step() }
    }

    fn cursor_at(&self, place: GridPlace) -> PatternCursor {
        let pitch = self.pitches().get(place.line).copied();
        PatternCursor { step: place.step, pitch, ..self.0.view.cursor() }
    }

    /// Space and ENTER put a note or take it away, `Bksp` takes it away.
    fn act(&self, key: Key, _typed: &str) -> Option<CellAct> {
        match key {
            Key::Space | Key::Enter => Some(CellAct::PlaceNote),
            Key::Backspace => Some(CellAct::Edit(&ERASE_NOTE, Target::Note(self.0.note_place()))),
            _ => None,
        }
    }
}

impl Grid for KitCells<'_> {
    type Cursor = PatternCursor;
    type Act = CellAct;

    fn step_count(&self) -> usize {
        self.0.step_count()
    }

    fn line_count(&self) -> usize {
        self.0.voice_count() + LANES.len()
    }

    fn place(&self) -> GridPlace {
        let count = self.0.voice_count();
        let line = match self.0.view.kit() {
            KitCursorRow::Voice(voice) => voice_line(voice.min(count - 1), count),
            KitCursorRow::Lane { lane, .. } => count + lane.index(),
        };
        GridPlace { line, step: self.0.cursor_step() }
    }

    fn cursor_at(&self, place: GridPlace) -> PatternCursor {
        let count = self.0.voice_count();
        let kit = match place.line.checked_sub(count) {
            None => KitCursorRow::Voice(voice_line(place.line, count)),
            Some(lane) => {
                KitCursorRow::Lane { voice: self.0.view.kit().voice(), lane: LANES[lane] }
            }
        };
        PatternCursor { step: place.step, kit, ..self.0.view.cursor() }
    }

    /// `[` and `]` step the hit's velocity or the lane's number; on a voice Space and ENTER put a hit or take it away
    /// and `Bksp` erases it; on a lane Accent's Space and ENTER flip it, Chance's `Bksp` clears it, and ENTER asks
    /// Velocity's and Chance's number.
    fn act(&self, key: Key, _typed: &str) -> Option<CellAct> {
        let hit = || Target::Hit(self.0.kit_place());
        Some(match (self.0.view.kit().lane(), key) {
            (_, Key::Character('[')) => CellAct::StepHit(&LOWER_HIT, hit()),
            (_, Key::Character(']')) => CellAct::StepHit(&RAISE_HIT, hit()),
            (None, Key::Space | Key::Enter) => CellAct::Edit(&PUT_OR_TAKE_HIT, hit()),
            (None, Key::Backspace) => CellAct::Edit(&ERASE_HIT, hit()),
            (Some(KitLane::Accent), Key::Space | Key::Enter) => CellAct::Edit(&FLIP_ACCENT, hit()),
            (Some(KitLane::Chance), Key::Backspace) => CellAct::Edit(&CLEAR_CHANCE, hit()),
            (Some(KitLane::Velocity | KitLane::Chance), Key::Enter) => CellAct::AskLaneNumber,
            _ => return None,
        })
    }
}

impl PatternPage<'_> {
    /// The view with its cursor moved over the grid the page shows; none where the cursor stands at its edge that way.
    pub fn moved(&self, way: GridMove) -> Option<PatternView> {
        let page = *self;
        let cursor = match self.shown() {
            PatternShown::Steps => StepCells(page).moved(way),
            PatternShown::PianoRoll => RollCells(page).moved(way),
            PatternShown::KitGrid => KitCells(page).moved(way),
        }?;
        let mut view = self.view.clone();
        view.go_to(cursor);
        Some(view)
    }

    /// What a key does on the cell under the cursor of the grid the page shows, with the digits typed on it so far;
    /// none for a key the cell takes nothing from.
    pub fn cell_act(&self, key: Key, typed: &str) -> Option<CellAct> {
        let page = *self;
        match self.shown() {
            PatternShown::Steps => StepCells(page).act(key, typed),
            PatternShown::PianoRoll => RollCells(page).act(key, typed),
            PatternShown::KitGrid => KitCells(page).act(key, typed),
        }
    }

    /// What the cursor is on in the page's grid: the steps' section heading its row is, else a cell of the grid.
    pub fn focus(&self) -> Focus {
        match self.rows().reachable_row(self.view.row()) {
            (_, RowName::Section(word)) if self.shown() == PatternShown::Steps => {
                RowSection::named(word).map_or(Focus::GridCell, Focus::Section)
            }
            _ => Focus::GridCell,
        }
    }

    /// The view as the cursor lands in the grid the page shows: on the piano roll on the pattern's first note, else on
    /// the first step.
    pub fn landed(&self) -> PatternView {
        let first_note = self.pattern().and_then(|pattern| note_steps(pattern).first().copied());
        let step = first_note.filter(|_| self.shown() == PatternShown::PianoRoll);
        let mut view = self.view.clone();
        view.go_to_step(step.unwrap_or_default());
        view.go_to_pitch(None);
        view
    }
}
