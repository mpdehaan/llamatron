// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A pattern page's three grids, each declaring its lines and what a key does on its cells: the roll's pitches, whose
//! cells contain notes; the rows of the box open under the roll, each row's kind taking its keys; and a kit's voices from
//! the top over the lanes of the voice a hit was last put on, whose cells contain hits and the lanes' numbers.

use llamatron_core::data::Data;
use llamatron_math::constants::characters::DECIMAL_RADIX;
use llamatron_model::commands::operation::{Operation, Target};
use llamatron_model::fields::field_edits::FieldEdit;
use llamatron_model::file::constants::file_format::PatternRowWords;
use llamatron_model::objects::pattern::hit_edits::{
    KitPlace, CLEAR_CHANCE, ERASE_HIT, FLIP_ACCENT, PUT_HIT, RESET_VELOCITY,
};
use llamatron_model::objects::pattern::kit_lanes::{KitLane, LANES};
use llamatron_model::objects::pattern::note_edits::{
    NotePlace, ERASE_NOTE, LENGTHEN_NOTE, SHORTEN_NOTE,
};
use llamatron_model::objects::pattern::notes::note_steps;
use llamatron_model::objects::pattern::roll::Roll;
use llamatron_model::objects::pattern::rows::{copies_song_value, RowKind};
use llamatron_model::pages::pattern_cursor::{KitCursorRow, PatternCursor};
use llamatron_model::pages::pattern_rows::box_lines::{BoxLine, ClipSetting};
use llamatron_model::pages::pattern_rows::edits::{RowAct, RowCell, RowEdit, RowInput};
use llamatron_model::pages::row_sections::RowSection;

use crate::input::key::Key;
use crate::navigation::grid::{CellClick, Grid, GridMove, GridPlace, PointerPress};
use crate::pattern_page::questions::StepRowPlace;
use crate::pattern_page::{CellPlace, CursorGrid, PatternPage, PatternView};

/// What a key or a click does on a cell of a pattern's grid: a row's edit of the cursor's step; a note put of the entry
/// size and heard once, or the note there taken away; an edit of the note or the hit under the cursor; the note's length
/// stepped; a hit put on a kit's voice, whose hits the lanes then show, or the hit there taken away; a hit's number in a
/// lane stepped, up as a positive number; or the number in the lane under the cursor asked.
pub enum CellAct {
    Row(StepRowPlace, Box<RowEdit>),
    EditClip(ClipSetting, FieldEdit<'static>),
    ChooseForClip(ClipSetting),
    PlaceNote,
    Edit(&'static Operation, Target),
    StepNoteLength(&'static Operation, Target),
    PutOrTakeHit(Target),
    StepHit(KitPlace, i64),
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

/// The box of a section's settings open under the notes, a line a row.
struct BoxCells<'a> {
    page: PatternPage<'a>,
    section: RowSection,
}

/// The piano roll, a line a pitch.
struct RollCells<'a>(PatternPage<'a>);

/// A kit's grid, its voices one column with the lanes under them (1492 A): a line a voice, from the top, then a line
/// a lane of the voice the lanes show (PatternView::lanes_voice).
struct KitCells<'a>(PatternPage<'a>);

/// The act a key makes on a row of a kind, the same on every row of that kind.
pub(crate) fn row_act(kind: RowKind, key: Key) -> Option<RowAct> {
    Some(match (kind, key) {
        (_, Key::Character('[')) => RowAct::Less,
        (_, Key::Character(']')) => RowAct::More,
        (_, Key::Backspace) => RowAct::Clear,
        (RowKind::Number | RowKind::NumberedCycle, _) if key.is_digit() => RowAct::Digit,
        (RowKind::Toggle | RowKind::KeyswitchSlot, Key::Space | Key::Enter) => RowAct::Toggle,
        (RowKind::Cycle | RowKind::NumberedCycle, Key::Space | Key::Enter) => RowAct::More,
        (RowKind::Number, Key::Enter) => RowAct::Ask,
        _ => return None,
    })
}

/// The act a click makes on a row of a kind, the click having put the cursor on the cell, wherever the cursor was
/// before: one click flips a toggle as Space does (3374 A) and opens a row of choices' picker under the cell (3373 B);
/// any other single click only moves the cursor. Two clicks do what ENTER does (2480, 2553), and nothing more where the
/// first click acted, so that a toggle flips once and a picker opened stays open.
pub(crate) fn row_click_act(kind: RowKind, click: CellClick) -> Option<RowAct> {
    let first = match kind {
        RowKind::Cycle | RowKind::NumberedCycle => Some(RowAct::Choose),
        RowKind::Toggle | RowKind::KeyswitchSlot => row_act(kind, Key::Space),
        RowKind::Number => None,
    };
    match click {
        CellClick::Single => first,
        CellClick::Double if first.is_some() => None,
        CellClick::Double => row_act(kind, Key::Enter),
    }
}

fn clip_act(of_clip: ClipSetting, key: Key) -> Option<CellAct> {
    Some(match key {
        Key::Space | Key::Enter => CellAct::ChooseForClip(of_clip),
        Key::Character('[') => CellAct::EditClip(of_clip, FieldEdit::Step(-1)),
        Key::Character(']') => CellAct::EditClip(of_clip, FieldEdit::Step(1)),
        Key::Backspace => CellAct::EditClip(of_clip, FieldEdit::Clear),
        _ => return None,
    })
}

impl BoxCells<'_> {
    fn cursor_line(&self) -> Option<BoxLine> {
        self.page.rows().box_line_at(self.section, self.page.view.row())
    }

    fn row_edit(&self, row: &str, input: &RowInput<'_>) -> CellAct {
        let cell = RowCell { row, step: self.page.cursor_step() };
        let edit = self.page.rows().edit(cell, input);
        let name = self.page.name.to_string();
        let at = StepRowPlace { name, step: cell.step, row: row.to_string() };
        CellAct::Row(at, Box::new(edit))
    }
}

impl Grid for BoxCells<'_> {
    type Cursor = PatternCursor;
    type Act = CellAct;

    fn step_count(&self) -> usize {
        self.page.step_count()
    }

    fn line_count(&self) -> usize {
        self.page.rows().box_lines(self.section).len()
    }

    fn place(&self) -> GridPlace {
        let line = self.page.view.row().min(self.line_count().saturating_sub(1));
        GridPlace { line, step: self.page.cursor_step() }
    }

    fn cursor_at(&self, place: GridPlace) -> PatternCursor {
        PatternCursor { step: place.step, row: place.line, ..self.page.view.cursor() }
    }

    fn act(&self, key: Key, typed: &str) -> Option<CellAct> {
        match self.cursor_line()? {
            BoxLine::Steps(row) => {
                let act = row_act(RowKind::of(row), key)?;
                Some(self.row_edit(row, &RowInput { act, character: key.character(), typed }))
            }
            BoxLine::Clip(of_clip) => clip_act(of_clip, key),
        }
    }

    fn click(&self, click: CellClick) -> Option<CellAct> {
        match (self.cursor_line()?, click) {
            (BoxLine::Steps(row), click) => {
                let act = row_click_act(RowKind::of(row), click)?;
                Some(self.row_edit(row, &RowInput { act, character: None, typed: "" }))
            }
            (BoxLine::Clip(of_clip), CellClick::Single) => Some(CellAct::ChooseForClip(of_clip)),
            (BoxLine::Clip(_), CellClick::Double) => None,
        }
    }
}

impl<'a> RollCells<'a> {
    /// The pattern as the piano roll shows it.
    fn roll(&self) -> Roll<'a> {
        self.0.roll()
    }

    /// The roll's pitches, from the top.
    fn pitches(&self) -> Vec<i64> {
        self.roll().rows()
    }

    /// A digit but 0 sets how many times the note under the cursor repeats, on the step it starts on, which stores it.
    fn ratchet_act(&self, typed: char) -> Option<CellAct> {
        let count = typed.to_digit(DECIMAL_RADIX).filter(|digit| *digit > 0)?;
        let NotePlace { name, note_under_cursor, .. } = self.0.note_place();
        let (step, row) = (note_under_cursor?, PatternRowWords::RATCHET);
        let place = StepRowPlace { name, step, row: row.to_string() };
        let edit = RowEdit::write(row, Some(Data::whole(i64::from(count))));
        Some(CellAct::Row(place, Box::new(edit)))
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
            Key::Character(typed) => self.ratchet_act(typed),
            _ => None,
        }
    }

    /// A click on an empty cell puts a note as Space does; one on a note only moves the cursor, where a drag of the note
    /// may begin, and so does the second of two clicks, the first of which put the note.
    fn click(&self, _click: CellClick) -> Option<CellAct> {
        if self.0.note_under_cursor().is_some() {
            None
        } else {
            self.act(Key::Space, "")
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
        self.0.row_numbers().len() + LANES.len()
    }

    fn place(&self) -> GridPlace {
        let rows = self.0.row_numbers();
        let line = match self.0.view.kit() {
            KitCursorRow::Voice(voice) => {
                rows.iter().position(|row| *row <= voice as i64).unwrap_or(0)
            }
            KitCursorRow::Lane { lane, .. } => rows.len() + lane.index(),
        };
        GridPlace { line, step: self.0.cursor_step() }
    }

    fn cursor_at(&self, place: GridPlace) -> PatternCursor {
        let rows = self.0.row_numbers();
        let cell = match place.line.checked_sub(rows.len()) {
            None => self.0.grid_cell(rows[place.line], place.step),
            Some(lane) => self.0.box_cell(lane, place.step),
        };
        cell.cursor
    }

    /// The first line of the voices or of the lanes, before the cursor's line or after it; the last lane after both.
    fn section_line(&self, by: isize) -> Option<usize> {
        let line = self.place().line;
        let starts = [0, self.0.row_numbers().len()];
        if by < 0 {
            starts.into_iter().rfind(|start| *start < line).or(Some(0))
        } else {
            let last = self.line_count().checked_sub(1);
            starts.into_iter().find(|start| *start > line).or(last)
        }
    }

    /// `[` and `]` step the hit's velocity or the lane's number; on a voice Space and ENTER put a hit or take it away
    /// and `Bksp` erases it; on a lane Accent's Space and ENTER flip it, Velocity's and Probability's Space put a hit on
    /// a step with none, Velocity's `Bksp` gives the hit a new hit's and Probability's clears it, and ENTER asks
    /// Velocity's and Probability's number.
    fn act(&self, key: Key, _typed: &str) -> Option<CellAct> {
        let hit = || Target::Hit(self.0.kit_place());
        let is_empty = self.0.hit().is_none();
        Some(match (self.0.view.kit().lane(), key) {
            (_, Key::Character('[')) => CellAct::StepHit(self.0.kit_place(), -1),
            (_, Key::Character(']')) => CellAct::StepHit(self.0.kit_place(), 1),
            (None, Key::Space | Key::Enter) => CellAct::PutOrTakeHit(hit()),
            (None, Key::Backspace) => CellAct::Edit(&ERASE_HIT, hit()),
            (Some(KitLane::Accent), Key::Space | Key::Enter) => CellAct::Edit(&FLIP_ACCENT, hit()),
            (Some(KitLane::Velocity | KitLane::Chance), Key::Space) if is_empty => {
                CellAct::Edit(&PUT_HIT, hit())
            }
            (Some(KitLane::Velocity), Key::Backspace) => CellAct::Edit(&RESET_VELOCITY, hit()),
            (Some(KitLane::Chance), Key::Backspace) => CellAct::Edit(&CLEAR_CHANCE, hit()),
            (Some(KitLane::Velocity | KitLane::Chance), Key::Enter) => CellAct::AskLaneNumber,
            _ => return None,
        })
    }

    /// A click on an empty cell of a voice puts a hit; one on a hit only moves the cursor, where a drag of the hit may
    /// begin, and so does the second of two clicks. A click on a lane does what Space does there, and two clicks do
    /// nothing more where the first click acted, and ask the number of a lane.
    fn click(&self, click: CellClick) -> Option<CellAct> {
        if !self.0.is_in_box() {
            let is_empty = self.0.note_under_cursor().is_none();
            return if is_empty { self.act(Key::Space, "") } else { None };
        }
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
        let roll = Roll::of(self.document.scope(), self.name).over(self.view.behind().backdrop());
        roll.with_fixed_rows(self.view.fixed_rows())
    }

    /// The numbers of the rows of the page's grid of notes, from the highest: pitches, or a kit's voices.
    fn row_numbers(&self) -> Vec<i64> {
        if self.is_kit() {
            self.kit_grid().rows()
        } else {
            self.roll().rows()
        }
    }

    /// What the page's grid of notes is fixed to while a note is dragged: its rows' pitches, or a kit's voices' sounds.
    fn rows_to_fix(&self) -> Vec<i64> {
        if self.is_kit() {
            self.kit_grid().sounds()
        } else {
            self.roll().rows()
        }
    }

    /// The cell of the grid of notes on a row, by its number, and a step.
    pub fn grid_cell(&self, row: i64, step: usize) -> CellPlace {
        let cursor = PatternCursor { step, ..self.view.cursor() };
        let cursor = if self.is_kit() {
            PatternCursor { kit: KitCursorRow::Voice(row as usize), ..cursor }
        } else {
            PatternCursor { pitch: Some(row), ..cursor }
        };
        CellPlace { cursor, is_in_box: false }
    }

    /// The cell of the box under the grid of notes on a row, by its place among the box's, and a step.
    pub fn box_cell(&self, row: usize, step: usize) -> CellPlace {
        let cursor = PatternCursor { step, ..self.view.cursor() };
        let cursor = if self.is_kit() {
            let kit = KitCursorRow::Lane { voice: self.view.lanes_voice(), lane: LANES[row] };
            PatternCursor { kit, ..cursor }
        } else {
            PatternCursor { row, ..cursor }
        };
        CellPlace { cursor, is_in_box: true }
    }

    /// Whether the cursor is in the box under the grid of notes.
    pub fn is_in_box(&self) -> bool {
        match self.cursor_grid() {
            CursorGrid::Roll => false,
            CursorGrid::Box(_) => true,
            CursorGrid::Kit => self.view.kit().lane().is_some(),
        }
    }

    /// The step the note under the cursor starts on; none where no note is there.
    pub fn note_under_cursor(&self) -> Option<usize> {
        if self.is_kit() {
            self.hit().map(|_| self.cursor_step())
        } else {
            self.note_place().note_under_cursor
        }
    }

    /// The grid the cursor is in.
    fn grid(self) -> PatternGrid<'a> {
        match self.cursor_grid() {
            CursorGrid::Roll => Box::new(RollCells(self)),
            CursorGrid::Box(section) => Box::new(BoxCells { page: self, section }),
            CursorGrid::Kit => Box::new(KitCells(self)),
        }
    }

    /// The view with its cursor moved over the grid it is in, or from the lowest row of the roll into the box open under
    /// it and back; none where the cursor is at the edge that way.
    pub fn moved(&self, way: GridMove) -> Option<PatternView> {
        let mut view = self.view.clone();
        match (self.grid().moved(way), self.cursor_grid(), way) {
            (Some(cursor), ..) => view.go_to(cursor),
            (None, CursorGrid::Roll, GridMove::Down) if self.open_box().is_some() => {
                view.go_to_box();
            }
            (None, CursorGrid::Box(_), GridMove::Up) => {
                view.go_to_roll();
                view.show_cursor();
            }
            _ => return None,
        }
        Some(view)
    }

    /// The view with the cursor on the lowest row of the page's grids, where Up from the buttons under them goes: in the
    /// box open under the roll, else in the roll.
    pub fn at_lowest_row(&self) -> PatternView {
        let mut view = self.view.clone();
        match self.open_box() {
            Some(_) => view.go_to_box(),
            None => view.go_to_roll(),
        }
        let cursor = {
            let grid = PatternPage { view: &view, ..*self }.grid();
            let line = grid.line_count().saturating_sub(1);
            grid.cursor_at(GridPlace { line, step: self.cursor_step() })
        };
        view.go_to(cursor);
        view
    }

    /// The view with the rows of the grid of notes scrolled so that one, counted from the first, is the highest on
    /// screen, the last where there are fewer, the cursor staying.
    pub fn scrolled_to(&self, row: usize) -> Option<PatternView> {
        let mut view = self.view.clone();
        let rows = self.row_numbers();
        view.show_from_row(*rows.get(row).or(rows.last())?);
        Some(view)
    }

    /// The view with the cursor on the cell a note was dragged to, a kit's lanes showing the hits of its voice there.
    pub fn dragged_to(&self, row: i64, step: usize) -> PatternView {
        let mut view = self.view.clone();
        view.go_to_cell(self.grid_cell(row, step));
        if self.is_kit() {
            view.note_put_voice();
        }
        view
    }

    /// What a key does on the cell under the cursor, with the digits typed on it so far; none for a key the cell takes
    /// nothing from.
    pub fn cell_act(&self, key: Key, typed: &str) -> Option<CellAct> {
        self.grid().act(key, typed)
    }

    /// Whether `Bksp` on the cell under the cursor gives it the value of the song that a new note copies.
    pub fn clear_gives_default(&self) -> bool {
        match self.cell_act(Key::Backspace, "") {
            Some(CellAct::Row(place, _)) => copies_song_value(&place.row),
            Some(CellAct::Edit(operation, _)) => std::ptr::eq(operation, &RESET_VELOCITY),
            _ => false,
        }
    }

    /// A press of the pointer on a cell of the page that a front end found under the pointer: the cursor put there, and
    /// what the press does there, wherever the cursor was before (3374 A). A click on the grid of notes, from which a
    /// drag may go on, fixes its rows as they are before the click does anything.
    pub fn press(&self, at: CellPlace, press: PointerPress) -> CellPress {
        let mut view = self.view.clone();
        view.go_to_cell(at);
        if press == PointerPress::Click && !at.is_in_box {
            view.free_rows();
            let rows = PatternPage { view: &view, ..*self }.rows_to_fix();
            view.fix_rows(rows);
        }
        let act = PatternPage { view: &view, ..*self }.grid().press(press, None);
        CellPress { view, act }
    }

    /// The view as the cursor lands in the page's drawing: on the piano roll on the pattern's first note, on a kit's grid
    /// on the first step.
    pub fn landed(&self) -> PatternView {
        let first_note = self.pattern().and_then(|pattern| note_steps(pattern).first().copied());
        let step = first_note.filter(|_| !self.is_kit());
        let mut view = self.view.clone();
        view.go_to_roll();
        view.go_to_step(step.unwrap_or_default());
        view.go_to_pitch(None);
        view
    }

    /// The pitch of the note the piano roll shows on the pattern's first step; none on a kit's grid, or where the first
    /// step has no note.
    pub fn first_step_pitch(&self) -> Option<i64> {
        if self.is_kit() {
            return None;
        }
        Roll::of(self.document.scope(), self.name).pitch_of(0)
    }

    /// The view with the cursor on the pattern's first step (3549 A): on the piano roll on the note there, where there
    /// is one, else on the pitch it was on; on a kit's grid or in a box on the line it was on.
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
