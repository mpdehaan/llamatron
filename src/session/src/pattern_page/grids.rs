// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern page's three grids, each declaring its lines and what a key does on its cells: the steps' rows reachable
//! with their sections, each row's kind taking its keys; the roll's pitches, a cell holding a note; and a kit's voices
//! from the top over the lanes of the voice a hit was last put on, a cell holding a hit or a lane's number.

use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::objects::pattern::hit_edits::{
    CLEAR_CHANCE, ERASE_HIT, FLIP_ACCENT, LOWER_HIT, PUT_HIT, RAISE_HIT,
};
use llamatron_model::objects::pattern::kit_lanes::{KitLane, LANES};
use llamatron_model::objects::pattern::kit_rows::voice_line;
use llamatron_model::objects::pattern::note_edits::{ERASE_NOTE, LENGTHEN_NOTE, SHORTEN_NOTE};
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::rows::RowKind;
use llamatron_model::pages::pattern_cursor::{KitCursorRow, PatternCursor};
use llamatron_model::pages::pattern_rows::edits::{RowAct, RowCell, RowEdit, RowInput};
use llamatron_model::pages::pattern_rows::{PatternRows, RowName};
use llamatron_model::pages::row_sections::RowSection;

use crate::input::key::Key;
use crate::navigation::focus::Focus;
use crate::navigation::grid::{CellClick, Grid, GridMove, GridPlace, PointerPress};
use crate::pattern_page::questions::StepRowPlace;
use crate::pattern_page::{PatternPage, PatternShown, PatternView};

/// What a key or a click does on a cell of a pattern's grid: a row's edit of the cursor's step; a note put of the entry
/// size and heard once, or the note there taken away; the Chord dialog on the note under the cursor; an edit of the
/// note or the hit under the cursor; the note's length stepped; a hit put on a kit's voice, whose hits the lanes then
/// show, or the hit there taken away; a hit's number stepped, whose velocity a hit at the Default velocity is stepped
/// from next; or the number in the lane under the cursor asked.
pub enum CellAct {
    Row(StepRowPlace, Box<RowEdit>),
    PlaceNote,
    PickChord,
    Edit(&'static Operation, Target),
    StepNoteLength(&'static Operation, Target),
    PutOrTakeHit(Target),
    StepHit(&'static Operation, Target),
    AskLaneNumber,
}

/// A press of the pointer on a cell of a pattern's grid: the view with the cursor on the cell pressed, and what the
/// press does there.
pub struct CellPress {
    pub view: PatternView,
    pub act: Option<CellAct>,
}

/// One of a pattern page's grids, its cursor the page's.
type PatternGrid<'a> = Box<dyn Grid<Cursor = PatternCursor, Act = CellAct> + 'a>;

/// The steps, a line a row reachable, a section's heading among them.
struct StepCells<'a>(PatternPage<'a>);

/// The piano roll, a line a pitch.
struct RollCells<'a>(PatternPage<'a>);

/// A kit's grid, its voices one column with the lanes under them (1492 A): a line a voice, from the top, then a line
/// a lane of the voice the lanes show (PatternView::lanes_voice).
struct KitCells<'a>(PatternPage<'a>);

/// The act a key makes on a row of a kind, the same on every row of that kind.
pub(crate) fn row_act(kind: RowKind, is_drum: bool, key: Key) -> Option<RowAct> {
    let typed = key.character();
    let is_digit = typed.is_some_and(|character| character.is_ascii_digit());
    Some(match (kind, key) {
        (_, Key::Character('[')) => RowAct::Less,
        (_, Key::Character(']')) => RowAct::More,
        (_, Key::Backspace) => RowAct::Clear,
        (RowKind::Degree | RowKind::Octave | RowKind::Number | RowKind::NumberedCycle, _)
            if is_digit =>
        {
            RowAct::Digit
        }
        (RowKind::Degree, _) if key.is_note_letter() => RowAct::Note,
        (RowKind::Degree, Key::Space | Key::Enter) if is_drum => RowAct::PlaceNote,
        (RowKind::Degree | RowKind::Octave, Key::Enter) => RowAct::Ask,
        (RowKind::Degree, Key::Space) => RowAct::ToggleNote,
        (RowKind::Toggle | RowKind::KeyswitchSlot, Key::Space | Key::Enter) => RowAct::Toggle,
        (RowKind::Cycle | RowKind::NumberedCycle, Key::Space | Key::Enter)
        | (RowKind::Chord(_) | RowKind::Statement, Key::Space) => RowAct::More,
        (RowKind::Chord(_) | RowKind::Statement, Key::Enter) => RowAct::Choose,
        (RowKind::Gate | RowKind::Number, Key::Enter) => RowAct::Ask,
        _ => return None,
    })
}

/// The act a click makes on a row of a kind, the click having put the cursor on the cell, wherever the cursor stood
/// before: one click flips a toggle as Space does (3374 A) and opens a row of choices' picker under the cell (3373 B);
/// any other single click only moves the cursor. Two clicks do what ENTER does (2480, 2553), and nothing more where the
/// first click acted, so that a toggle flips once and a picker opened stays open.
pub(crate) fn row_click_act(kind: RowKind, is_drum: bool, click: CellClick) -> Option<RowAct> {
    let first = match kind {
        RowKind::Cycle | RowKind::NumberedCycle => Some(RowAct::Choose),
        RowKind::Toggle | RowKind::KeyswitchSlot => row_act(kind, is_drum, Key::Space),
        _ => None,
    };
    match click {
        CellClick::Single => first,
        CellClick::Double if first.is_some() => None,
        CellClick::Double => row_act(kind, is_drum, Key::Enter),
    }
}

impl StepCells<'_> {
    /// A row's edit of the cursor's step, by the act its kind makes and the character a key types; none on a section's
    /// heading, which the page's own command opens or closes.
    fn row_edit(
        &self,
        act_of: impl FnOnce(RowKind, bool) -> Option<RowAct>,
        character: Option<char>,
        typed: &str,
    ) -> Option<CellAct> {
        self.on_row(|rows, place| {
            let act = act_of(RowKind::of(place.row), rows.is_drum())?;
            Some(rows.edit(place, &RowInput { act, character, typed }))
        })
    }

    /// The edit of the cursor's step an edit makes from the rows and the cursor's cell; none on a section's heading,
    /// or where the edit makes none.
    fn on_row(
        &self,
        edit_of: impl FnOnce(&PatternRows<'_>, RowCell<'_>) -> Option<RowEdit>,
    ) -> Option<CellAct> {
        let rows = self.0.rows();
        let (_, RowName::Row(row)) = rows.reachable_row(self.0.view.row()) else {
            return None;
        };
        let place = RowCell { row, step: self.0.cursor_step() };
        let edit = edit_of(&rows, place)?;
        let at =
            StepRowPlace { name: self.0.name.to_string(), step: place.step, row: row.to_string() };
        Some(CellAct::Row(at, Box::new(edit)))
    }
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

    /// The heading of the section before or after the cursor's row; the first row before the first heading, and the
    /// last row after the last.
    fn section_line(&self, by: isize) -> Option<usize> {
        let row = self.0.view.row();
        let rows = self.0.rows().reachable_rows();
        let is_heading = |place: &usize| matches!(rows[*place], RowName::Section(_));
        if by < 0 {
            (0..row.min(rows.len())).rev().find(is_heading).or(Some(0))
        } else {
            (row + 1..rows.len()).find(is_heading).or(rows.len().checked_sub(1))
        }
    }

    /// What the cursor's row's kind does with the key, on the cursor's step.
    fn act(&self, key: Key, typed: &str) -> Option<CellAct> {
        self.row_edit(|kind, is_drum| row_act(kind, is_drum, key), key.character(), typed)
    }

    /// What the clicked row's kind does with the click, on the step clicked.
    fn click(&self, click: CellClick) -> Option<CellAct> {
        self.row_edit(|kind, is_drum| row_click_act(kind, is_drum, click), None, "")
    }

    /// A press or a drag at a level of the Degree gauge puts the step's note at that degree, as its digit typed does
    /// (2571 A).
    fn level_act(&self, level: i64) -> Option<CellAct> {
        self.on_row(|rows, place| rows.gauge_degree(place, level))
    }
}

impl<'a> RollCells<'a> {
    /// The pattern as the piano roll shows it.
    fn roll(&self) -> Roll<'a> {
        self.0.roll()
    }

    /// The roll's pitches, from the top.
    fn pitches(&self) -> Vec<i64> {
        self.roll().rows(self.0.view.fixed_rows())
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
        let pitches = self.pitches();
        let pitch = self.roll().cursor_pitch(self.0.view.pitch(), &pitches);
        let line = pitches.iter().position(|each| *each == pitch).unwrap_or(0);
        GridPlace { line, step: self.0.cursor_step() }
    }

    fn cursor_at(&self, place: GridPlace) -> PatternCursor {
        let pitch = self.pitches().get(place.line).copied();
        PatternCursor { step: place.step, pitch, ..self.0.view.cursor() }
    }

    /// The row an octave above the cursor's or below it, or the last row that way where less than an octave is left.
    fn section_line(&self, by: isize) -> Option<usize> {
        let roll = self.roll();
        let pitches = self.pitches();
        let pitch = roll.cursor_pitch(self.0.view.pitch(), &pitches);
        let octave = roll.context.per_octave;
        if by < 0 {
            pitches.iter().rposition(|row| *row >= pitch + octave).or(Some(0))
        } else {
            let below = pitches.iter().position(|row| *row <= pitch - octave);
            below.or(pitches.len().checked_sub(1))
        }
    }

    /// Space and ENTER put a note or take it away, `Bksp` takes it away; `[` shortens the note and `]` lengthens it,
    /// where the pattern's notes have lengths.
    fn act(&self, key: Key, _typed: &str) -> Option<CellAct> {
        let note = || Target::Note(self.0.note_place());
        let step_length = |operation| {
            self.roll().plays_lengths().then(|| CellAct::StepNoteLength(operation, note()))
        };
        match key {
            Key::Space | Key::Enter => Some(CellAct::PlaceNote),
            Key::Backspace => Some(CellAct::Edit(&ERASE_NOTE, note())),
            Key::Character('[') => step_length(&SHORTEN_NOTE),
            Key::Character(']') => step_length(&LENGTHEN_NOTE),
            _ => None,
        }
    }

    /// A click on an empty cell puts a note as Space does, and two clicks on a note open its Chord dialog where the
    /// pattern plays chords; one click on a note only moves the cursor, where a drag of the note may begin.
    fn click(&self, click: CellClick) -> Option<CellAct> {
        let has_note = self.0.note_place().note_under_cursor.is_some();
        match (click, has_note) {
            (_, false) => self.act(Key::Space, ""),
            (CellClick::Double, true) => self.roll().has_chords().then_some(CellAct::PickChord),
            (CellClick::Single, true) => None,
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
                KitCursorRow::Lane { voice: self.0.view.lanes_voice(), lane: LANES[lane] }
            }
        };
        PatternCursor { step: place.step, kit, ..self.0.view.cursor() }
    }

    /// The first line of the voices or of the lanes, before the cursor's line or after it; the last lane after both.
    fn section_line(&self, by: isize) -> Option<usize> {
        let line = self.place().line;
        let starts = [0, self.0.voice_count()];
        if by < 0 {
            starts.into_iter().rfind(|start| *start < line).or(Some(0))
        } else {
            let last = self.line_count().checked_sub(1);
            starts.into_iter().find(|start| *start > line).or(last)
        }
    }

    /// `[` and `]` step the hit's velocity or the lane's number; on a voice Space and ENTER put a hit or take it away
    /// and `Bksp` erases it; on a lane Accent's Space and ENTER flip it, Velocity's and Chance's Space put a hit on a
    /// step with none, Chance's `Bksp` clears it, and ENTER asks Velocity's and Chance's number.
    fn act(&self, key: Key, _typed: &str) -> Option<CellAct> {
        let hit = || Target::Hit(self.0.kit_place());
        let is_empty = self.0.hit().is_none();
        Some(match (self.0.view.kit().lane(), key) {
            (_, Key::Character('[')) => CellAct::StepHit(&LOWER_HIT, hit()),
            (_, Key::Character(']')) => CellAct::StepHit(&RAISE_HIT, hit()),
            (None, Key::Space | Key::Enter) => CellAct::PutOrTakeHit(hit()),
            (None, Key::Backspace) => CellAct::Edit(&ERASE_HIT, hit()),
            (Some(KitLane::Accent), Key::Space | Key::Enter) => CellAct::Edit(&FLIP_ACCENT, hit()),
            (Some(KitLane::Velocity | KitLane::Chance), Key::Space) if is_empty => {
                CellAct::Edit(&PUT_HIT, hit())
            }
            (Some(KitLane::Chance), Key::Backspace) => CellAct::Edit(&CLEAR_CHANCE, hit()),
            (Some(KitLane::Velocity | KitLane::Chance), Key::Enter) => CellAct::AskLaneNumber,
            _ => return None,
        })
    }

    /// A click on a cell does what Space does there, on a voice putting a hit (1545 A); two clicks do what ENTER does,
    /// asking a lane's number, and nothing more where Space and ENTER do the same, so that a hit put stays (2553).
    fn click(&self, click: CellClick) -> Option<CellAct> {
        let first = self.act(Key::Space, "");
        match (click, first) {
            (CellClick::Single, first) => first,
            (CellClick::Double, Some(_)) => None,
            (CellClick::Double, None) => self.act(Key::Enter, ""),
        }
    }
}

impl<'a> PatternPage<'a> {
    /// The pattern as the piano roll shows it, over what is behind its notes.
    pub fn roll(&self) -> Roll<'a> {
        Roll::of(self.document.scope(), self.name).over(self.view.behind().backdrop())
    }

    /// The grid the page shows.
    fn grid(self) -> PatternGrid<'a> {
        match self.shown() {
            PatternShown::Steps => Box::new(StepCells(self)),
            PatternShown::PianoRoll => Box::new(RollCells(self)),
            PatternShown::KitGrid => Box::new(KitCells(self)),
        }
    }

    /// The view with its cursor moved over the grid the page shows; none where the cursor stands at its edge that way.
    pub fn moved(&self, way: GridMove) -> Option<PatternView> {
        let cursor = self.grid().moved(way)?;
        let mut view = self.view.clone();
        view.go_to(cursor);
        Some(view)
    }

    /// The view with the rows of the drawing the page shows scrolled so that one, counted from the first, is the highest
    /// on screen, the last where there are fewer, the cursor staying; none on the steps, which scroll with their page.
    pub fn scrolled_to(&self, row: usize) -> Option<PatternView> {
        let mut view = self.view.clone();
        match self.shown() {
            PatternShown::PianoRoll => {
                let pitches = RollCells(*self).pitches();
                view.show_from_pitch(*pitches.get(row).or(pitches.last())?);
            }
            PatternShown::KitGrid => {
                view.show_from_voice_line(row.min(self.voice_count().saturating_sub(1)));
            }
            PatternShown::Steps => return None,
        }
        Some(view)
    }

    /// What a key does on the cell under the cursor of the grid the page shows, with the digits typed on it so far;
    /// none for a key the cell takes nothing from.
    pub fn cell_act(&self, key: Key, typed: &str) -> Option<CellAct> {
        self.grid().act(key, typed)
    }

    /// A press of the pointer on a cell of the grid the page shows, at the cursor's place a front end found under the
    /// pointer, with the level of the gauge it stands at where it found one: the cursor put there, and what the press
    /// does there, wherever the cursor stood before (3374 A). A click on the piano roll, from which a drag may go on,
    /// fixes its rows as they stand before the click does anything.
    pub fn press(&self, at: PatternCursor, press: PointerPress, level: Option<i64>) -> CellPress {
        let mut view = self.view.clone();
        view.go_to(at);
        if press == PointerPress::Click && self.shown() == PatternShown::PianoRoll {
            view.fix_rows(RollCells(*self).roll().rows(None));
        }
        let act = PatternPage { view: &view, ..*self }.grid().press(press, level);
        CellPress { view, act }
    }

    /// A drag along a gauge on the cursor's cell: what setting the level the pointer stands at does there; none where
    /// the cell has no gauge.
    pub fn drag_to(&self, level: i64) -> Option<CellAct> {
        self.grid().level_act(level)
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

    /// The pitch of the note the piano roll shows on the pattern's first step; none on another drawing, or where the
    /// first step holds no note.
    pub fn first_step_pitch(&self) -> Option<i64> {
        if self.shown() != PatternShown::PianoRoll {
            return None;
        }
        Roll::of(self.document.scope(), self.name).pitch_of(0)
    }

    /// The view with the cursor on the pattern's first step (3549 A): on the piano roll on the note there, where there
    /// is one, else on the pitch it stood on; on any other drawing on the line it stood on.
    pub fn first_step(&self) -> PatternView {
        let mut view = self.view.clone();
        view.show_cursor();
        view.go_to_step(0);
        if let Some(pitch) = self.first_step_pitch() {
            view.go_to_pitch(Some(pitch));
        }
        view
    }
}
