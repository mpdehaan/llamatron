// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page a setting is edited on of its own, as every front end shows it while it is open: the step its cursor is on
//! along the row it edits, what a key or a press of the pointer does there, and each edit made as one undo step.

use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_model::commands::dialog::{Answer, Dialog};
use llamatron_model::objects::pattern::rows::RowKind;
use llamatron_model::pages::own_editors::{
    EditedSetting, HeldSteps, OwnEditor, StepRowEdit, MINUS,
};
use llamatron_model::pages::pattern_rows::edits::RowAct;
use llamatron_model::pages::undo_grouping::UndoGrouping;

use crate::input::key::Key;
use crate::navigation::grid::{CellClick, Grid, GridMove, GridPlace, PointerPress};
use crate::pattern_page::grids::{row_act, row_click_act};
use crate::set_session::SetSession;

/// Whether an editor's row is a drum's, whose keys put its notes: never, so that its keys are a switch row's or a
/// number row's.
const IS_DRUM: bool = false;
/// The one line of cells of an editor's row, and how many there are.
const ROW_LINE: usize = 0;
const LINE_COUNT: usize = 1;
/// The key that types the sign of a number below zero.
const MINUS_KEY: Key = Key::Character(MINUS);

/// A setting's own editor as it is now: the set, the setting edited, and the step its cursor is on.
#[derive(Clone, Copy)]
pub struct EditorPage<'a> {
    pub document: &'a Document,
    pub edited: &'a EditedSetting,
    pub step: usize,
}

/// What a key or a press does on an editor's step: an edit, with the undo step it belongs to; or the step's number
/// asked in a box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditorAct {
    Edit { edit: StepRowEdit, grouping: UndoGrouping },
    Ask { step: usize, dialog: Dialog },
}

/// An editor's row with its cursor on a step, taking the keys and clicks a pattern's row of its kind takes: a switch
/// row's; a number row's, such as a draw's slots; a number row's never blank, whose `Bksp` puts its cells' length back;
/// or a guitar's bar, a switch row's whose Space and ENTER accent a cell and whose `[` and `]` step its stroke. A locked
/// row asks no number.
struct EditorCells<'a> {
    editor: &'a OwnEditor,
    held: HeldSteps,
    lock: Option<&'static str>,
    step: usize,
}

impl EditorCells<'_> {
    /// The step under the cursor, limited to the row.
    fn cursor(&self) -> usize {
        self.step.min(self.step_count().saturating_sub(1))
    }

    /// What a key's act on the row makes on the cursor's step, with the digits typed so far.
    fn edit_of(&self, act: Option<RowAct>, key: Key, typed: &str) -> Option<EditorAct> {
        let step = self.cursor();
        let plain =
            |edit: StepRowEdit| Some(EditorAct::Edit { edit, grouping: UndoGrouping::Single });
        let stepped = |by: i64| {
            let grouping = self.held.step_grouping();
            Some(EditorAct::Edit { edit: StepRowEdit::Step(step, by), grouping })
        };
        match (&self.held, act) {
            (HeldSteps::Switches(_) | HeldSteps::Bar(_), Some(RowAct::Toggle)) => {
                plain(StepRowEdit::Flip(step))
            }
            (_, Some(RowAct::Ask)) if self.lock.is_none() => {
                let dialog = self.editor.number_dialog(&self.held, step)?;
                Some(EditorAct::Ask { step, dialog })
            }
            (_, Some(RowAct::Less)) => stepped(-1),
            (_, Some(RowAct::More)) => stepped(1),
            (HeldSteps::Numbers(_) | HeldSteps::Slots(_), Some(RowAct::Clear)) => {
                plain(StepRowEdit::Set(step, None))
            }
            (HeldSteps::Amounts(_), Some(RowAct::Clear)) => plain(StepRowEdit::ClearCellLength),
            _ if act == Some(RowAct::Digit) || key == MINUS_KEY => {
                let typing = (typed, key.character()?);
                let (text, number) = self.editor.typed(&self.held, step, typing)?;
                let edit = StepRowEdit::Set(step, number);
                Some(EditorAct::Edit { edit, grouping: UndoGrouping::Digits(text) })
            }
            _ => None,
        }
    }

    /// The kind of a pattern's row whose keys the row takes.
    fn kind(&self) -> RowKind {
        match self.held {
            HeldSteps::Switches(_) | HeldSteps::Bar(_) => RowKind::Toggle,
            HeldSteps::Numbers(_) | HeldSteps::Slots(_) | HeldSteps::Amounts(_) => RowKind::Number,
        }
    }
}

impl Grid for EditorCells<'_> {
    type Cursor = usize;
    type Act = EditorAct;

    fn step_count(&self) -> usize {
        self.held.count()
    }

    fn line_count(&self) -> usize {
        LINE_COUNT
    }

    fn place(&self) -> GridPlace {
        GridPlace { line: ROW_LINE, step: self.cursor() }
    }

    fn cursor_at(&self, place: GridPlace) -> usize {
        place.step
    }

    /// Space and ENTER flip a switch or a cell's accent; ENTER asks a number in a box; `[` and `]` step a number or a
    /// cell's stroke, a digit types a number and `Bksp` blanks it.
    fn act(&self, key: Key, typed: &str) -> Option<EditorAct> {
        self.edit_of(row_act(self.kind(), IS_DRUM, key), key, typed)
    }

    /// A click on a step, wherever the cursor was, does what it does on a pattern's row of the same kind: it flips a
    /// switch or a cell's accent; two clicks ask a number in a box.
    fn click(&self, click: CellClick) -> Option<EditorAct> {
        self.edit_of(row_click_act(self.kind(), IS_DRUM, click), Key::Escape, "")
    }

    /// A press or a drag at a level of a gauge sets the step's number to the level (2572 A).
    fn level_act(&self, level: i64) -> Option<EditorAct> {
        Some(EditorAct::Edit { edit: self.level_edit(level)?, grouping: UndoGrouping::Single })
    }
}

impl EditorCells<'_> {
    /// The cursor's step's number set to a level of its gauge; none on a row of switches.
    fn level_edit(&self, level: i64) -> Option<StepRowEdit> {
        let HeldSteps::Numbers(_) = self.held else { return None };
        Some(StepRowEdit::Set(self.cursor(), Some(level)))
    }
}

/// A press of the pointer on a step of an editor's row: the step the cursor goes to, and what the press does there.
pub struct EditorPress {
    pub step: usize,
    pub act: Option<EditorAct>,
}

impl EditorPage<'_> {
    /// The row the page edits, with the steps the setting has; none where the set has no such setting.
    fn cells(&self) -> Option<EditorCells<'_>> {
        let editor = self.edited.editor()?;
        let held = editor.held(&self.edited.rows, self.document.scope())?;
        Some(EditorCells { editor, held, lock: self.lock(), step: self.step })
    }

    /// The row's steps as the setting stores them; none where the set has no such setting.
    pub fn held(&self) -> Option<HeldSteps> {
        Some(self.cells()?.held)
    }

    /// Why the row cannot be changed, where its rows lock it; none where it can.
    pub fn lock(&self) -> Option<&'static str> {
        self.edited.editor()?.lock(&self.edited.rows, self.document.scope())
    }

    /// The step the cursor is on, limited to the row.
    pub fn cursor(&self) -> usize {
        self.cells().map_or(0, |cells| cells.cursor())
    }

    /// The step the cursor moves to; none where it is at the row's edge that way.
    pub fn moved(&self, way: GridMove) -> Option<usize> {
        self.cells()?.moved(way)
    }

    /// What a key does on the cursor's step, with the digits typed on it so far; none for a key the step takes nothing
    /// from.
    pub fn act(&self, key: Key, typed: &str) -> Option<EditorAct> {
        self.cells()?.act(key, typed)
    }

    /// A press of the pointer on a step, at the level of its gauge where it is on one: the cursor put there, and what
    /// the press does there as the row's grid says. The first of two clicks on a gauge sets its level; the second asks
    /// the number, as on a row with no gauge.
    pub fn press(&self, step: usize, level: Option<i64>, press: PointerPress) -> EditorPress {
        let pressed = EditorPage { step, ..*self };
        let level = level.filter(|_| press != PointerPress::DoubleClick);
        let act = pressed.cells().and_then(|cells| cells.press(press, level));
        EditorPress { step, act }
    }

    /// A drag along a gauge on the cursor's step: its number set to the level the pointer is at.
    pub fn drag_to(&self, level: i64) -> Option<StepRowEdit> {
        self.cells()?.level_edit(level)
    }

    /// The edit that an answer to what the cursor's step asked makes; none where the answer changes nothing, and refused
    /// where it is no number.
    pub fn answered(&self, answer: &Answer) -> Result<Option<StepRowEdit>, Refused> {
        let Some(cells) = self.cells() else { return Ok(None) };
        cells.editor.answered(&cells.held, self.step, answer)
    }

    /// Insert step and Remove step on the cursor's step, where the row's count lets them; none where it does not.
    pub fn step_edit(&self, edit: fn(usize) -> StepRowEdit) -> Option<StepRowEdit> {
        let cells = self.cells()?;
        let made = edit(cells.cursor());
        cells.editor.counts.allows(cells.step_count(), made).then_some(made)
    }
}

impl SetSession {
    /// An edit of a setting's own editor made as one step of the set's history; refused, nothing changed, where the
    /// setting's rows refuse it.
    pub fn edit_own(&mut self, edited: &EditedSetting, edit: StepRowEdit) -> Result<(), Refused> {
        let Some(editor) = edited.editor() else { return Ok(()) };
        self.edit(|scope, _| editor.edit(&edited.rows, scope, edit))
    }
}
