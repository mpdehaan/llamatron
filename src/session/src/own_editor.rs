// llamatron: a music program
// Copyright (C) 2026  Michael DeHaan
// SPDX-License-Identifier: GPL-3.0-or-later
//! A page a setting is edited on of its own, as every front end holds it while it is open: the step its cursor is on
//! along the row it edits, what a key or a press of the pointer does there, and each edit made as one undo step.

use llamatron_core::editing::refused::Refused;
use llamatron_document::Document;
use llamatron_model::pages::own_editors::{EditedSetting, HeldSteps, OwnEditor, StepRowEdit};

use crate::input::key::Key;
use crate::navigation::grid::{CellClick, Grid, GridMove, GridPlace, PointerPress};
use crate::pattern_page::grids::{row_act, row_click_act};
use crate::pattern_page::rows::edits::{RowAct, RowKind};
use crate::set_session::SetSession;

/// Whether an editor's row is a drum's, whose keys put its notes: never, so that its keys are a switch row's or a
/// number row's.
const IS_DRUM: bool = false;

/// A setting's own editor as it stands: the set, the setting edited, and the step its cursor is on.
#[derive(Clone, Copy)]
pub struct EditorPage<'a> {
    pub document: &'a Document,
    pub edited: &'a EditedSetting,
    pub step: usize,
}

/// What a key does on an editor's step: the edit, and the digits typed on the step so far where it types one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorAct {
    pub edit: StepRowEdit,
    pub typed: Option<String>,
}

/// An editor's row with its cursor on a step, a line of cells taking the keys and clicks a pattern's row of its kind
/// takes: a switch row's; a number row's with Space and ENTER switching a step between blank and none; a number row's
/// never blank, whose `Bksp` puts its cells' length back; or a guitar's bar, a switch row's whose Space and ENTER
/// accent a cell and whose `[` and `]` step its stroke.
struct EditorCells<'a> {
    editor: &'a OwnEditor,
    held: HeldSteps,
    step: usize,
}

impl EditorCells<'_> {
    /// The step under the cursor, held to the row.
    fn cursor(&self) -> usize {
        self.place().step
    }

    /// What a key's act on the row makes on the cursor's step, with the digits typed so far.
    fn edit_of(&self, act: Option<RowAct>, key: Key, typed: &str) -> Option<EditorAct> {
        let step = self.cursor();
        let plain = |edit: StepRowEdit| Some(EditorAct { edit, typed: None });
        match (&self.held, act) {
            (HeldSteps::Switches(_) | HeldSteps::Bar(_), Some(RowAct::Toggle)) => {
                plain(StepRowEdit::Flip(step))
            }
            (HeldSteps::Numbers(_), _) if matches!(key, Key::Space | Key::Enter) => {
                plain(StepRowEdit::Flip(step))
            }
            (_, Some(RowAct::Less)) => plain(StepRowEdit::Step(step, -1)),
            (_, Some(RowAct::More)) => plain(StepRowEdit::Step(step, 1)),
            (HeldSteps::Numbers(_), Some(RowAct::Clear)) => plain(StepRowEdit::Set(step, None)),
            (HeldSteps::Amounts(_), Some(RowAct::Clear)) => plain(StepRowEdit::ClearCellLength),
            (HeldSteps::Numbers(_) | HeldSteps::Amounts(_), Some(RowAct::Digit)) => {
                let digit = key.character()?;
                let (text, number) = self.editor.typed(self.held.number(step)?, typed, digit)?;
                let edit = StepRowEdit::Set(step, Some(number));
                Some(EditorAct { edit, typed: Some(text) })
            }
            _ => None,
        }
    }

    /// The kind of a pattern's row whose keys the editor's row takes.
    fn kind(&self) -> RowKind {
        match self.held {
            HeldSteps::Switches(_) | HeldSteps::Bar(_) => RowKind::Toggle,
            HeldSteps::Numbers(_) | HeldSteps::Amounts(_) => RowKind::Number,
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
        1
    }

    fn place(&self) -> GridPlace {
        GridPlace { line: 0, step: self.step.min(self.step_count().saturating_sub(1)) }
    }

    fn cursor_at(&self, place: GridPlace) -> usize {
        place.step
    }

    /// Space and ENTER flip a switch or a cell's accent, or switch a number between blank and none; `[` and `]` step a
    /// number or a cell's stroke, a digit types a number and `Bksp` blanks it.
    fn act(&self, key: Key, typed: &str) -> Option<EditorAct> {
        self.edit_of(row_act(self.kind(), IS_DRUM, key), key, typed)
    }

    /// A click on the step the cursor stands on flips a switch or a cell's accent, as on a pattern's switch row.
    fn click(&self, click: CellClick) -> Option<EditorAct> {
        self.edit_of(row_click_act(self.kind(), IS_DRUM, click), Key::Escape, "")
    }
}

/// A press of the pointer on a step of an editor's row: the step the cursor goes to, and the edit the press makes there.
pub struct EditorPress {
    pub step: usize,
    pub edit: Option<StepRowEdit>,
}

impl EditorPage<'_> {
    /// The row the page edits, with the steps the setting holds; none where the set holds no such setting.
    fn cells(&self) -> Option<EditorCells<'static>> {
        let editor = self.edited.editor()?;
        let held = editor.held(&self.edited.rows, self.document.scope())?;
        Some(EditorCells { editor, held, step: self.step })
    }

    /// The row's steps as the setting holds them; none where the set holds no such setting.
    pub fn held(&self) -> Option<HeldSteps> {
        Some(self.cells()?.held)
    }

    /// Why the row cannot be changed, where its rows lock it; none where it can.
    pub fn lock(&self) -> Option<&'static str> {
        self.edited.editor()?.lock(&self.edited.rows, self.document.scope())
    }

    /// The step the cursor is on, held to the row.
    pub fn cursor_step(&self) -> usize {
        self.cells().map_or(0, |cells| cells.cursor())
    }

    /// The step the cursor moves to; none where it stands at the row's edge that way.
    pub fn moved(&self, way: GridMove) -> Option<usize> {
        self.cells()?.moved(way)
    }

    /// What a key does on the cursor's step, with the digits typed on it so far; none for a key the step takes nothing
    /// from.
    pub fn act(&self, key: Key, typed: &str) -> Option<EditorAct> {
        self.cells()?.act(key, typed)
    }

    /// A press of the pointer on a step: the cursor put there, and what the press does there. On a gauge's level, a
    /// click sets the step's number to the level (2572 A); elsewhere, what it does depends on whether the cursor
    /// already stood on the step, the secondary button doing what `Bksp` does.
    pub fn press(&self, step: usize, level: Option<i64>, press: PointerPress) -> EditorPress {
        let is_on_cursor = step == self.cursor_step();
        let pressed = EditorPage { step, ..*self };
        let set_at = level.filter(|_| press != PointerPress::SecondaryClick);
        let edit = match set_at {
            Some(level) => pressed.level_edit(level),
            None => pressed
                .cells()
                .and_then(|cells| cells.press(press, is_on_cursor))
                .map(|act| act.edit),
        };
        EditorPress { step, edit }
    }

    /// A drag along a gauge on the cursor's step: its number set to the level the pointer stands at.
    pub fn drag_to(&self, level: i64) -> Option<StepRowEdit> {
        self.level_edit(level)
    }

    /// The cursor's step's number set to a level of its gauge; none on a row of switches.
    fn level_edit(&self, level: i64) -> Option<StepRowEdit> {
        let cells = self.cells()?;
        let HeldSteps::Numbers(_) = cells.held else { return None };
        Some(StepRowEdit::Set(cells.cursor(), Some(level)))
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
        self.document.change_set_in(|scope| editor.edit(&edited.rows, scope, edit))?;
        self.document.record_edit();
        Ok(())
    }
}
